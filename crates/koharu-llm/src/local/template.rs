//! A GGUF's chat template, rendered with minijinja as llama.cpp renders it
//! with its own Jinja engine.

use std::borrow::Cow;

use anyhow::{Context, Result};
use koharu_llama::{model::LlamaModel, token::LlamaToken};
use minijinja::{
    Environment, Error, ErrorKind, context, filters,
    syntax::SyntaxConfig,
    value::{Kwargs, Serde, Value as Jinja},
};
use serde_json::{Value, json};

const NAME: &str = "chat";

#[derive(Debug)]
pub(super) struct Template {
    environment: Environment<'static>,
    bos: String,
    eos: String,
    /// Whether tokenizing the prompt adds the BOS token itself.
    adds_bos: bool,
    /// Whether it reads a message's content only as a list of typed parts.
    typed: bool,
}

/// What a prompt is rendered from.
#[derive(Default)]
pub(super) struct Rendering<'a> {
    pub(super) messages: &'a [Value],
    pub(super) tools: &'a [Value],
    pub(super) thinking: bool,
    /// What the template gets as `reasoning_effort`, which only some read.
    pub(super) effort: Option<&'a str>,
    /// What the template gets as `target_lang`, which only some read.
    pub(super) target: Option<&'a str>,
    /// For a template that writes an image as a message of its own: what marks
    /// one in the messages, and what it writes for one, which the mark replaces
    /// in the prompt.
    pub(super) image: Option<(&'a str, &'a str)>,
}

impl Template {
    /// The model's chat template, or `source` in its place.
    pub(super) fn new(model: &LlamaModel, source: Option<&str>) -> Result<Self> {
        let source = match source {
            Some(source) => source.to_owned(),
            None => model
                .chat_template(None)
                .context("the GGUF has no chat template")?
                .to_string()
                .context("the GGUF's chat template isn't UTF-8")?,
        };
        let vocab = model.vocab();
        // A token the vocabulary doesn't have is -1, which llama.cpp aborts on
        // when it's asked for its text.
        let text = |token: LlamaToken| match token.0 {
            ..0 => Ok(String::new()),
            _ => String::from_utf8(vocab.token_to_piece(token, true, None)),
        };
        Self::compile(
            source,
            text(vocab.bos()).context("the BOS token isn't UTF-8")?,
            text(vocab.eos()).context("the EOS token isn't UTF-8")?,
            vocab.should_add_bos(),
        )
    }

    /// `source` compiled, and whether it's `typed`, found as llama.cpp finds
    /// it, by rendering a message each way (`caps_get`,
    /// common/jinja/caps.cpp at b13171): a text given as a string can be
    /// missing from the prompt with no error.
    fn compile(source: String, bos: String, eos: String, adds_bos: bool) -> Result<Self> {
        const TEXT: &str = "CONTENT";
        let mut template = Self {
            environment: environment(source)?,
            bos,
            eos,
            adds_bos,
            typed: false,
        };
        let message = json!({"role": "user", "content": TEXT});
        let shows = |message: Value| {
            template
                .render(&Rendering {
                    messages: &[message],
                    ..Rendering::default()
                })
                .is_ok_and(|prompt| prompt.contains(TEXT))
        };
        template.typed = match shows(message.clone()) {
            true => false,
            false => shows(parts(&message, None)),
        };
        Ok(template)
    }

    /// The prompt, ready for the model's answer.
    pub(super) fn render(&self, rendering: &Rendering) -> Result<String> {
        let mark = rendering.image.map(|(mark, _)| mark);
        let messages = match self.typed || mark.is_some() {
            true => {
                let typed = rendering.messages.iter();
                Cow::Owned(typed.map(|message| parts(message, mark)).collect())
            }
            false => Cow::Borrowed(rendering.messages),
        };
        let mut prompt = self
            .environment
            .get_template(NAME)?
            .render(context! {
                messages => Jinja::from(Serde(&*messages)),
                tools => Jinja::from(Serde(rendering.tools)),
                bos_token => self.bos.as_str(),
                eos_token => self.eos.as_str(),
                add_generation_prompt => true,
                enable_thinking => rendering.thinking,
                reasoning_effort => rendering.effort.map_or(Jinja::UNDEFINED, Jinja::from),
                target_lang => rendering.target.map_or(Jinja::UNDEFINED, Jinja::from),
            })
            .context("couldn't render the GGUF's chat template")?;
        if let Some((mark, written)) = rendering.image {
            prompt = prompt.replace(written, mark);
        }
        // Tokenizing adds the BOS token, so a template's own is dropped, as
        // llama.cpp's common_chat_templates_apply drops it.
        Ok(match prompt.strip_prefix(self.bos.as_str()) {
            Some(rest) if self.adds_bos && !self.bos.is_empty() => rest.to_owned(),
            _ => prompt,
        })
    }
}

#[cfg(test)]
impl Template {
    pub(super) fn from_source(source: &str) -> Self {
        Self::compile(
            source.to_owned(),
            "<bos>".to_owned(),
            "<eos>".to_owned(),
            true,
        )
        .expect("a test's template compiles")
    }
}

/// `message` with a content that's a string as typed parts: one text, as
/// llama.cpp gives it to a template that reads only those
/// (`messages_inp_normalizer`, common/chat.cpp at b13171), or the texts around
/// each `mark` and an image in its place.
fn parts(message: &Value, mark: Option<&str>) -> Value {
    let mut message = message.clone();
    if let Some(content) = message["content"].as_str() {
        let texts = match mark {
            Some(mark) => content.split(mark).collect(),
            None => vec![content],
        };
        let parts = texts.iter().enumerate().flat_map(|(index, text)| {
            let image = (index > 0).then(|| json!({"type": "image"}));
            let text = (!text.is_empty()).then(|| json!({"type": "text", "text": text}));
            image.into_iter().chain(text)
        });
        message["content"] = parts.collect();
    }
    message
}

fn environment(source: String) -> Result<Environment<'static>> {
    // Transformers' tags, which llama.cpp's Jinja parser ignores and minijinja
    // refuses, as a block that always renders, so each strips the whitespace it
    // did; another spelling fails to compile below.
    let source = source
        .replace("{%- generation", "{%- if true")
        .replace("{%- endgeneration", "{%- endif");
    let mut environment = Environment::new();
    // llama.cpp's lexer strips blocks for chat templates (common/jinja/lexer.cpp),
    // as Transformers does.
    environment.set_syntax(
        SyntaxConfig::builder()
            .trim_blocks(true)
            .lstrip_blocks(true)
            .build()
            .context("couldn't configure minijinja's syntax")?,
    );
    minijinja_contrib::add_to_environment(&mut environment);
    environment.set_unknown_method_callback(minijinja_contrib::pycompat::unknown_method_callback);
    environment.add_filter("tojson", tojson);
    environment.add_function(
        "raise_exception",
        |message: String| -> Result<String, Error> {
            Err(Error::new(ErrorKind::InvalidOperation, message))
        },
    );
    environment
        .add_template_owned(NAME, source)
        .context("couldn't compile the GGUF's chat template")?;
    Ok(environment)
}

/// minijinja's `tojson`, which refuses the arguments of Python's `json.dumps`
/// that Transformers' takes: Inkling 2's template asks for compact JSON with
/// them, its keys sorted or as they are.
fn tojson(value: &Jinja, indent: Option<Jinja>, arguments: Kwargs) -> Result<Jinja, Error> {
    let refuse = |why: String| Error::new(ErrorKind::InvalidOperation, why);
    let sorted: Option<bool> = arguments.get("sort_keys")?;
    let separators: Option<Vec<String>> = arguments.get("separators")?;
    let json = match (sorted, separators) {
        (None, None) => return filters::tojson(value, indent, arguments),
        (Some(true), Some(each)) if each == [",", ":"] => {
            serde_json_canonicalizer::to_string(value)
        }
        (None, Some(each)) if each == [",", ":"] => serde_json::to_string(value),
        _ => return Err(refuse("tojson takes only compact separators".to_owned())),
    };
    json.map(Jinja::from_safe_string)
        .map_err(|error| refuse(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transformers_generation_tags_render_their_contents() {
        for source in [
            "{%- for message in messages -%}{%- generation -%}{{ message.content }}{%- endgeneration -%}{%- endfor -%}",
            "{%- for message in messages -%}{%- generation %}{{ message.content }}{%- endgeneration %}{%- endfor -%}",
        ] {
            let prompt = Template::from_source(source)
                .render(&Rendering {
                    messages: &[json!({"role": "assistant", "content": "kept"})],
                    ..Rendering::default()
                })
                .unwrap();
            assert_eq!(prompt, "kept");
        }
    }

    /// Qwen 3.8's template raises on an effort it doesn't know and defaults
    /// an undefined one, so an unset effort must stay undefined.
    #[test]
    fn an_unset_effort_is_undefined() {
        let template = Template::from_source("{{ reasoning_effort | default('xhigh') }}");
        let rendering = |effort| Rendering {
            thinking: true,
            effort,
            ..Rendering::default()
        };
        assert_eq!(template.render(&rendering(None)).unwrap(), "xhigh");
        assert_eq!(template.render(&rendering(Some("low"))).unwrap(), "low");
    }

    /// The arguments Inkling 2's template gives `tojson`.
    #[test]
    fn tojson_writes_compact_json() {
        let template = Template::from_source(
            "{{ tools | tojson(sort_keys=true, separators=(',', ':')) }}{{ tools | tojson(separators=(',', ':')) }}",
        );
        let prompt = template
            .render(&Rendering {
                tools: &[json!({"b": "<a>", "a": [1, true]})],
                ..Rendering::default()
            })
            .unwrap();
        assert!(prompt.starts_with(r#"[{"a":[1,true],"b":"<a>"}][{"#));
    }

    /// llama.cpp strips blocks in chat templates.
    #[test]
    fn blocks_strip_as_llama_cpp_strips_them() {
        let template = Template::from_source("  {% if true %}\nHi\n{% endif %}");
        let prompt = template
            .render(&Rendering::default())
            .expect("the template renders");
        assert_eq!(prompt, "Hi\n");
    }

    /// PaddleOCR-VL 1.8's template reads only typed parts, and without an
    /// error writes nothing of a string, the marker of its image included.
    #[test]
    fn a_template_of_typed_parts_gets_them() {
        let template = Template::from_source(
            "{%- for message in messages -%}{%- for part in message.content -%}{%- if part.type == 'text' -%}{{ part.text }}{%- endif -%}{%- endfor -%}{%- endfor -%}",
        );
        let prompt = template
            .render(&Rendering {
                messages: &[json!({"role": "user", "content": "<image>OCR:"})],
                ..Rendering::default()
            })
            .unwrap();
        assert_eq!(prompt, "<image>OCR:");
    }

    #[test]
    fn a_templates_own_bos_is_dropped() {
        let template = Template::from_source("{{ bos_token }}Hi");
        let prompt = template.render(&Rendering::default()).unwrap();
        assert_eq!(prompt, "Hi");
    }
}
