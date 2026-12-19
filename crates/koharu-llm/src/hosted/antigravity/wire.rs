//! The wire: a request as a session's options, its system prompt, and its one
//! prompt.
#![expect(clippy::result_large_err, reason = "rig's encode error is rig's")]

use std::{collections::BTreeMap, sync::Arc};

use agent_client_protocol::v1::schema::{ContentBlock, ImageContent};
use rig_core::{
    catalog::ModelFacts,
    completion::{
        Accepts, AssistantContent, CompletionRequest, Message, ReplayTarget,
        message::{Api, DocumentSourceKind, Image, MimeType, UserContent},
        options::{Mapping, OptionFields, OptionMap, RawAt, Reasoning, request_params},
    },
    error::EncodeError,
    operation::Completion,
    structured_output::prompted_augmentation,
    wire::{Descriptor, Mode, Wire},
};
use serde_json::{Map, json};

use super::PROVIDER_NAME;
use crate::reply::{Document, Part, Reply};

/// The longest prompt sent, in bytes. The program cuts one off at about 191
/// KiB, its newest message first, and says nothing; rig's bridge stops here
/// too.
pub(super) const PROMPT: usize = 160_000;

#[derive(Clone, Debug)]
pub(super) struct Acp {
    pub(super) id: String,
    pub(super) facts: ModelFacts,
}

/// One request.
pub(super) struct Ask {
    /// The session's options by id: the model first, which sets the thinking
    /// levels there are.
    pub(super) options: BTreeMap<String, String>,
    /// The session's system prompt.
    pub(super) system: String,
    pub(super) prompt: Vec<ContentBlock>,
}

impl Wire for Acp {
    type Op = Completion;
    type Payload = Ask;
    type Frame = Part;
    type Event = Part;
    type Decoder = Reply;
    type Reassembler = Document;

    fn describe(&self) -> Descriptor<'_> {
        Descriptor::new(PROVIDER_NAME)
            .model(self.id.as_str())
            .replay(self)
            .facts(&self.facts)
    }

    fn encode(&self, request: CompletionRequest, _mode: Mode) -> Result<Ask, EncodeError> {
        if !request.tools.is_empty() {
            return Err(EncodeError::request("Antigravity's models take no tools"));
        }
        let model = Map::from_iter([("model".to_owned(), json!(self.id))]);
        let options = request_params(self, &request, |_| Ok(model), RawAt::Top, &[])?;
        Ok(Ask {
            options: options.deserialize().map_err(EncodeError::request)?,
            system: system(&request),
            prompt: prompt(&request.chat_history)?,
        })
    }

    fn decoder(&self) -> Reply {
        Reply::default()
    }
}

/// The request's system prompt, and its schema, which the program has no
/// setting for.
fn system(request: &CompletionRequest) -> String {
    let instructions = request
        .chat_history
        .iter()
        .filter_map(|message| match &**message {
            Message::System { content } => Some(content.clone()),
            _ => None,
        });
    let schema = request
        .output_schema
        .iter()
        .map(|output| prompted_augmentation(&output.schema.as_value().to_string()));
    instructions.chain(schema).collect::<Vec<_>>().join("\n\n")
}

/// The conversation as one prompt: its images, and its last message after a
/// transcript of the earlier ones, as a session starts empty.
fn prompt(conversation: &[Arc<Message>]) -> Result<Vec<ContentBlock>, EncodeError> {
    let mut images = Vec::new();
    let mut turns = Vec::new();
    for message in conversation {
        match &**message {
            Message::System { .. } => {}
            Message::User { content } => turns.push(("user", user(content, &mut images)?)),
            Message::Assistant(turn) => {
                turns.push(("assistant", AssistantContent::concat_text(&turn.content)));
            }
        }
    }
    let (_, last) = turns
        .pop()
        .ok_or_else(|| EncodeError::request("the request has no message"))?;
    let earlier: String = turns
        .iter()
        .map(|(role, text)| format!("<{role}>\n{text}\n</{role}>\n"))
        .collect();
    let text = match earlier.as_str() {
        "" => last,
        _ => format!("<conversation>\n{earlier}</conversation>\n\n{last}"),
    };
    if text.len() > PROMPT {
        // In words rig reads as a full context.
        return Err(EncodeError::request(format!(
            "the prompt is too long for Antigravity: {} bytes, where it reads {PROMPT}",
            text.len()
        )));
    }
    images.push(text.into());
    Ok(images)
}

/// A user message's text, with its images added to `images`.
fn user(content: &[UserContent], images: &mut Vec<ContentBlock>) -> Result<String, EncodeError> {
    let mut text = String::new();
    for part in content {
        match part {
            UserContent::Text(part) => text.push_str(&part.text),
            UserContent::Image(Image {
                data: DocumentSourceKind::Base64(data),
                media_type: Some(kind),
                ..
            }) => images.push(ContentBlock::Image(ImageContent::new(
                data.clone(),
                kind.to_mime_type(),
            ))),
            _ => {
                return Err(EncodeError::request(
                    "Antigravity's models read only text and an image's bytes",
                ));
            }
        }
    }
    Ok(text)
}

impl ReplayTarget for Acp {
    fn api(&self) -> Api {
        Api::from_static("antigravity.acp")
    }

    fn provider(&self) -> &str {
        PROVIDER_NAME
    }

    fn model(&self) -> &str {
        &self.id
    }

    fn accepts(&self, _model: &str) -> Accepts {
        Accepts {
            user_images: true,
            assistant_images: false,
            tool_result_images: false,
            tools: false,
            foreign_reasoning: false,
        }
    }

    fn map_options(&self, _request: &CompletionRequest, fields: OptionFields<'_>) -> OptionMap {
        const NONE: &str = "Antigravity has no such setting";
        let OptionFields {
            reasoning,
            cache,
            cache_mode,
            service_tier,
            verbosity,
            parallel_tool_calls,
            top_p,
            seed,
            stop,
            cache_key,
        } = fields;
        OptionMap {
            // Each model has levels of its own, and the program names the
            // one it refuses.
            reasoning: Mapping::of(reasoning, |reasoning| match reasoning {
                Reasoning::Off => Mapping::Send(json!({"thought_level": "none"})),
                Reasoning::Effort(effort) => Mapping::Send(json!({"thought_level": effort})),
                _ => Mapping::unsupported("Antigravity takes a thinking level, not a budget"),
            }),
            cache: Mapping::of(cache, |_| Mapping::unsupported(NONE)),
            cache_mode: Mapping::no_cache_mode(cache_mode),
            service_tier: Mapping::of(service_tier, |_| Mapping::unsupported(NONE)),
            verbosity: Mapping::of(verbosity, |_| Mapping::unsupported(NONE)),
            parallel_tool_calls: Mapping::of(parallel_tool_calls, |_| Mapping::unsupported(NONE)),
            top_p: Mapping::of(top_p, |_| Mapping::unsupported(NONE)),
            seed: Mapping::of(seed, |_| Mapping::unsupported(NONE)),
            stop: Mapping::of_stop(stop, |_| Mapping::unsupported(NONE)),
            cache_key: Mapping::unrouted(cache_key),
        }
    }
}
