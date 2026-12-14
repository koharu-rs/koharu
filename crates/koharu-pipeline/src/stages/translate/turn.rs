//! A page's turn of the conversation.

use std::io;

use anyhow::{Context as _, Result, anyhow, bail, ensure};
use koharu_llm::{
    KOHARU, PromptError,
    rig::{
        completion::{
            GenerationOptions, Message, Reasoning, Usage,
            message::{DocumentSourceKind, Image, ImageMediaType, UserContent},
        },
        driver::DynModel,
        operation::Completion,
        structured_output::json_in_text,
    },
};
use rig_memory::estimate_message_tokens;
use serde::Serialize as _;
use serde_json::{Map, Value, json};

use super::{Conversation, Exchange};
use crate::stages::Failed;

pub(super) struct Turn<'a> {
    system: String,
    /// The target, as [`super::target_lang`] writes it.
    target: String,
    page: String,
    keys: Vec<String>,
    texts: &'a [String],
    /// The page, which the model sees with its texts.
    image: Option<&'a str>,
    reasoning: Option<Reasoning>,
}

impl<'a> Turn<'a> {
    pub(super) fn new(
        system: String,
        target: String,
        texts: &'a [String],
        image: Option<&'a str>,
        reasoning: Option<Reasoning>,
    ) -> Self {
        let keys = keys(texts.len());
        Self {
            system,
            target,
            page: numbered(&keys, texts),
            keys,
            texts,
            image,
            reasoning,
        }
    }

    /// The page's translations, asked after as many exchanges of `history` as
    /// `conversation` finds room for.
    pub(super) async fn take(
        self,
        conversation: &mut Conversation,
        history: &[Exchange],
        model: &DynModel<Completion>,
    ) -> Result<Vec<String>> {
        let message = self.message(model);
        // What every request sends beside the history, as rig estimates it.
        let system = Message::System {
            content: self.system.clone(),
        };
        let asked = estimate_message_tokens(&system) + estimate_message_tokens(&message);
        let window = conversation.window(history, asked, model);
        let (mut translations, mut usage, mut sent) = self.ask(model, &message, window).await?;
        // A small model can answer a page with its answer to the page
        // before, word for word, as Index-Translate 2B did on one of 16
        // Blue Archive pages; without that answer to copy, it reads the page.
        if self.echoes(&translations, history.last()) {
            tracing::info!("the answer echoed the page before's; asking again without the history");
            (translations, usage, sent) = self.ask(model, &message, &[]).await?;
        }
        conversation.record(window, sent, asked, &usage);
        Ok(translations)
    }

    /// `message` asked after `history`, and again with each remedy for why it
    /// got no answer: its translations, the usage the provider counted for the
    /// request that got them, and the history that request sent.
    async fn ask<'h>(
        &self,
        model: &DynModel<Completion>,
        message: &Message,
        history: &'h [Exchange],
    ) -> Result<(Vec<String>, Usage, &'h [Exchange])> {
        let mut options = GenerationOptions::default();
        if let Some(reasoning) = self.reasoning {
            options = options.reasoning(reasoning);
        }
        let builder = koharu_llm::answers(model, schema(&self.keys)?)
            .preamble(&self.system)
            .options(options);
        // Koharu's own models get the target as their chat template's
        // `target_lang`, which PLaMo 3 Translate's reads; a hosted model would
        // refuse the parameter.
        let agent = match model.spec().map(|spec| spec.provider.vendor()) {
            Some(KOHARU) => builder.additional_params(json!({"target_lang": self.target})),
            _ => builder,
        }
        .build();
        let request = |exchanges: &[Exchange]| {
            let history = exchanges.iter().flat_map(|it| it.messages.iter().cloned());
            agent.prompt(message.clone()).history(history)
        };
        let mut sent = history;
        let mut answer = request(sent).await;
        let remedies = match &answer {
            Ok(_) => &[],
            Err(error) => remedies(error, model, sent),
        };
        for remedy in remedies {
            tracing::info!(?remedy, "asking the page again");
            answer = match remedy {
                Remedy::Alone => {
                    sent = &[];
                    request(sent).await
                }
                Remedy::Halved => {
                    sent = &sent[sent.len().div_ceil(2)..];
                    request(sent).await
                }
                Remedy::Warmer(temperature) => request(sent).temperature(*temperature).await,
            };
            if answer.is_ok() {
                break;
            }
        }
        let response = answer.map_err(failure)?;
        let translations = answers(&response.output(), &self.keys).map_err(Failed)?;
        // The first call's covers the system prompt, the history, and the
        // page; one asked again also read the first answer.
        let usage = response
            .completion_calls
            .first()
            .map_or_else(Usage::default, |call| call.usage);
        Ok((translations, usage, sent))
    }

    /// The page's texts, after the page itself when the model sees it, which
    /// one that reads no images doesn't.
    fn message(&self, model: &DynModel<Completion>) -> Message {
        let mut content = Vec::new();
        match self.image {
            Some(image) if model.spec().is_some_and(|spec| spec.input.image) => {
                content.push(UserContent::Image(Image {
                    data: DocumentSourceKind::Base64(image.to_owned()),
                    media_type: Some(ImageMediaType::JPEG),
                    detail: None,
                    native: None,
                }));
            }
            Some(_) => {
                tracing::warn!("the translation model reads no images; leaving the page's out")
            }
            None => {}
        }
        content.push(UserContent::text(self.page.clone()));
        Message::from(content)
    }

    /// Whether `translations` repeat the `last` page's, in order, for at least
    /// two texts and half of them, though the texts differ.
    fn echoes(&self, translations: &[String], last: Option<&Exchange>) -> bool {
        let Some(last) = last else {
            return false;
        };
        let same = translations
            .iter()
            .zip(&last.translations)
            .filter(|(new, old)| new == old)
            .count();
        last.texts.as_slice() != self.texts && same >= 2 && 2 * same >= translations.len()
    }
}

/// Why a page got no answer it can take, which is the page's alone: a request
/// that failed otherwise would fail for the next page too.
enum Refusal {
    /// The provider blocked the page, or its answer, for its content.
    Blocked,
    /// The page doesn't fit the model's window.
    TooLong,
    /// The answer was cut off.
    CutOff,
    /// The answer doesn't fit the page.
    Misfit,
}

impl Refusal {
    fn of(error: &PromptError) -> Option<Self> {
        match error {
            PromptError::Report(report) if report.refusal => Some(Self::Blocked),
            PromptError::Report(report) if report.is_context_overflow() => Some(Self::TooLong),
            // rig words an answer that was cut off as a cancelled run.
            PromptError::Cancelled { .. } => Some(Self::CutOff),
            PromptError::OutputSchemaMismatch { .. } => Some(Self::Misfit),
            _ => None,
        }
    }
}

/// How a page that got no answer is asked again.
#[derive(Debug)]
enum Remedy {
    /// Without the history.
    Alone,
    /// With the newer half of the history.
    Halved,
    /// At a temperature above the model's own.
    Warmer(f64),
}

/// How a page `error` left without an answer is asked again, in turn.
fn remedies(
    error: &PromptError,
    model: &DynModel<Completion>,
    history: &[Exchange],
) -> &'static [Remedy] {
    let spec = model.spec();
    match Refusal::of(error) {
        // A local model decodes greedily, and would answer the same way, such
        // as one that kept repeating itself. OpenAI's Whisper falls back so
        // (`decode_with_fallback`, whisper/transcribe.py at 86098128).
        Some(Refusal::CutOff) if spec.is_some_and(|it| it.provider.vendor() == KOHARU) => {
            &[Remedy::Warmer(0.4), Remedy::Warmer(0.8)]
        }
        _ if history.is_empty() => &[],
        // The history may be what's blocked.
        Some(Refusal::Blocked) => &[Remedy::Alone],
        Some(Refusal::TooLong) => &[Remedy::Halved],
        // A model that doesn't say its window cuts an answer off at its end.
        Some(Refusal::CutOff) if spec.is_none_or(|it| it.input_limit().is_none()) => {
            &[Remedy::Halved]
        }
        _ => &[],
    }
}

/// `error`, as its page's alone when the page was refused.
fn failure(error: PromptError) -> anyhow::Error {
    let refused = Refusal::of(&error).is_some();
    let error = match error {
        PromptError::Cancelled { reason, .. } => anyhow!(reason),
        error => error.into(),
    };
    match refused {
        true => Failed(error).into(),
        false => error,
    }
}

/// A key for each of `count` texts, numbered from 1 and padded to one width,
/// so they sort in reading order wherever an object's keys are sorted. The
/// width has a digit to spare, so every key opens with a 0: JavaScript puts
/// a key that reads as a whole number, such as `10`, at the front of an
/// object, and LM Studio, which parses the schema so, would ask for the
/// answer's texts in that order.
pub(super) fn keys(count: usize) -> Vec<String> {
    let width = count.to_string().len() + 1;
    (1..=count)
        .map(|number| format!("{number:0width$}"))
        .collect()
}

/// The page as a JSON object of `keys` to `texts`, a text a line.
pub(super) fn numbered(keys: &[String], texts: &[String]) -> String {
    format!("{:#}", object(keys, texts))
}

/// The answer of `translations` to `keys` as a local model writes one: on one
/// line, with the separators koharu-llm's grammar holds it to (`grammar` in
/// `local/wire.rs`), so the history never shows the model an answer laid out
/// as it can't write one.
pub(super) fn answer(keys: &[String], translations: &[String]) -> String {
    let mut bytes = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(&mut bytes, Separators);
    object(keys, translations)
        .serialize(&mut serializer)
        .expect("a JSON value writes to memory");
    String::from_utf8(bytes).expect("serde_json writes UTF-8")
}

/// serde_json's compact form with the grammar's separators.
struct Separators;

impl serde_json::ser::Formatter for Separators {
    fn begin_array_value<W: ?Sized + io::Write>(
        &mut self,
        out: &mut W,
        first: bool,
    ) -> io::Result<()> {
        self.begin_object_key(out, first)
    }

    fn begin_object_key<W: ?Sized + io::Write>(
        &mut self,
        out: &mut W,
        first: bool,
    ) -> io::Result<()> {
        match first {
            true => Ok(()),
            false => out.write_all(b", "),
        }
    }

    fn begin_object_value<W: ?Sized + io::Write>(&mut self, out: &mut W) -> io::Result<()> {
        out.write_all(b": ")
    }
}

/// A JSON object of `keys` to `texts`.
fn object(keys: &[String], texts: &[String]) -> Value {
    Value::Object(
        keys.iter()
            .cloned()
            .zip(texts.iter().cloned().map(Value::String))
            .collect(),
    )
}

/// An object with a string for each of `keys`. Every property is required,
/// so rig's rewrite toward strict mode leaves it as it is.
fn schema(keys: &[String]) -> Result<schemars::Schema> {
    let properties: Map<String, Value> = keys
        .iter()
        .map(|key| (key.clone(), json!({"type": "string"})))
        .collect();
    schemars::Schema::try_from(json!({
        "type": "object",
        "properties": properties,
        "required": keys,
        "additionalProperties": false,
    }))
    .context("the answer's schema isn't valid")
}

/// The translation for each of `keys` in `answer`, which must hold exactly
/// those keys, each a text that isn't blank. A model asked in its prompt can
/// write prose or a code fence around it.
fn answers(answer: &str, keys: &[String]) -> Result<Vec<String>> {
    let mut answer: Map<String, Value> =
        json_in_text(answer).context("the answer isn't a JSON object")?;
    let translations = keys
        .iter()
        .map(|key| match answer.remove(key) {
            Some(Value::String(text)) if !text.trim().is_empty() => Ok(text.trim().to_owned()),
            Some(Value::String(_)) => bail!("the answer leaves text {key} blank"),
            Some(_) => bail!("the answer for text {key} isn't text"),
            None => bail!("the answer leaves text {key} out"),
        })
        .collect::<Result<Vec<_>>>()?;
    ensure!(answer.is_empty(), "the answer has texts the page doesn't");
    Ok(translations)
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use koharu_llm::rig::completion::FinishReason;
    use rig_core::{
        catalog::ModelSpec,
        providers::registry::ProviderId,
        test_utils::{MockCompletionModel, MockTurn},
    };

    use super::*;

    #[tokio::test]
    async fn a_local_answer_cut_off_is_asked_for_again_sampled() -> Result<()> {
        let mock = MockCompletionModel::from_turns([
            MockTurn::text(r#"{"01": "Aaaaaa"#).with_finish_reason(FinishReason::Length),
            MockTurn::text(r#"{"01": "Argh!"}"#),
        ])
        .priced_as(ModelSpec::new(ProviderId::declare(KOHARU)?, "mock"));
        let texts = ["ぎゃああ".to_owned()];
        let answer = Turn::new("Translate.".to_owned(), "en".to_owned(), &texts, None, None)
            .take(&mut Conversation::default(), &[], &mock.clone().erase())
            .await?;
        assert_eq!(answer, ["Argh!"]);
        let requests = mock.requests();
        let temperatures: Vec<_> = requests.iter().map(|asked| asked.temperature).collect();
        assert_eq!(temperatures, [None, Some(0.4)]);
        Ok(())
    }

    #[test]
    fn keys_sort_in_reading_order_and_none_is_a_whole_number() {
        let mut sorted = keys(12);
        sorted.sort();
        assert_eq!(sorted, keys(12));
        assert_eq!(keys(12)[0], "001");
        assert!(keys(12).iter().all(|key| key.starts_with('0')));
    }

    #[test]
    fn an_answer_must_hold_every_text_and_no_other() {
        let keys = keys(2);
        assert_eq!(
            answers(r#"{"01": " One ", "02": "Two"}"#, &keys).expect("an answer"),
            ["One", "Two"]
        );
        assert!(answers(r#"{"01": "One"}"#, &keys).is_err());
        assert!(answers(r#"{"01": "One", "02": " "}"#, &keys).is_err());
        assert!(answers(r#"{"01": "One", "02": "Two", "03": "Three"}"#, &keys).is_err());
        assert!(answers("One, Two", &keys).is_err());
        let fenced = indoc! {r#"
            ```json
            {"01": "One", "02": "Two"}
            ```"#
        };
        assert_eq!(answers(fenced, &keys).expect("an answer"), ["One", "Two"]);
    }
}
