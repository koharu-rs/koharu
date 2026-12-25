//! A reply on its way to rig from a model that doesn't answer over HTTP, such
//! as Koharu's own: its parts as rig's blocks.

use rig_core::{
    completion::{FinishReason, Usage},
    error::ProviderError,
    message::{CallId, LocalCallId, ToolName},
    operation::{Block, Completion, Finish},
    wire::{
        Decoder, Flow, Out, WireEvent,
        document::{Reassemble, Serves},
    },
};
use serde_json::{Value, json};

/// One piece of a reply.
#[derive(Clone, Debug)]
pub(crate) enum Part {
    Text(String),
    Reasoning(String),
    Call {
        name: String,
        arguments: String,
        /// Whether the call closed before the reply ended.
        finished: bool,
    },
    /// The reply ended: at an end-of-generation token, or at its token limit
    /// or the end of its sequence's context.
    End {
        length: bool,
        usage: Usage,
    },
}

/// The decoder: a reply's parts as rig's blocks, then the end.
#[derive(Default)]
pub(crate) struct Reply {
    called: bool,
    /// The call the reply ended in the middle of.
    open: Option<usize>,
}

impl Decoder<Completion, Part> for Reply {
    type Event = Part;

    fn classify(&self, frame: Part) -> WireEvent<Part> {
        WireEvent::Known(frame)
    }

    fn decode(&mut self, part: Part, mut out: Out<'_, Completion>) -> Result<Flow, ProviderError> {
        match part {
            Part::Text(text) => {
                out.run(Block::Text, &text)?;
                Ok(Flow::More)
            }
            Part::Reasoning(text) => {
                out.run(Block::Reasoning { redacted: false }, &text)?;
                Ok(Flow::More)
            }
            Part::Call {
                name,
                arguments,
                finished,
            } => {
                out.end_run()?;
                let block = Block::Call {
                    // These models write no ids.
                    id: CallId::Local(LocalCallId::new()),
                    name: ToolName::new(&name).map_err(|error| {
                        ProviderError::Provider(format!("the model named a bad tool: {error}"))
                    })?,
                };
                let index = out.fresh_index();
                // rig reads arguments that aren't JSON as a malformed call and
                // answers it, so they don't end the reply.
                out.open(index, block, Value::Null)?;
                out.push(index, &arguments)?;
                if finished {
                    out.finish(index)?;
                } else {
                    self.open = Some(index);
                }
                self.called = true;
                Ok(Flow::More)
            }
            Part::End { length, usage } => {
                out.end_run()?;
                // A call the token limit cut stays open, so rig doesn't run it.
                // One the model left unclosed itself is as it meant it.
                if let Some(index) = self.open.take()
                    && !length
                {
                    out.finish(index)?;
                }
                Ok(out.end(Finish {
                    usage,
                    reason: Some(if length {
                        FinishReason::Length
                    } else if self.called {
                        FinishReason::ToolCalls
                    } else {
                        FinishReason::Stop
                    }),
                    ..Finish::default()
                }))
            }
        }
    }
}

/// The reply as one document: what it said, and how it ended.
#[derive(Default)]
pub(crate) struct Document {
    text: String,
    reasoning: String,
    calls: Vec<Value>,
    end: Option<Value>,
}

impl Serves<Completion> for Document {}

impl Reassemble<Part> for Document {
    fn absorb(&mut self, part: &Part) {
        match part {
            Part::Text(text) => self.text.push_str(text),
            Part::Reasoning(text) => self.reasoning.push_str(text),
            Part::Call {
                name, arguments, ..
            } => {
                self.calls
                    .push(json!({"name": name, "arguments": arguments}));
            }
            Part::End { length, usage } => {
                self.end = Some(json!({
                    "length": length,
                    "prompt_tokens": usage.input_tokens,
                    "output_tokens": usage.output_tokens,
                }));
            }
        }
    }

    fn finish(self) -> Value {
        json!({
            "text": self.text,
            "reasoning": self.reasoning,
            "calls": self.calls,
            "end": self.end,
        })
    }
}
