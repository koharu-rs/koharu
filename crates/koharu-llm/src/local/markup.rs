//! Each model family's native tool-call and reasoning markup, as the catalog's
//! chat templates write it, and the parser that reads it from a reply as the
//! reply streams.

mod function_tags;
mod gemma4;
mod parser;

use std::sync::Arc;

use rig_core::completion::ToolDefinition;

use function_tags::{ATEM, FUNCTION, Tags};
pub(crate) use parser::{Item, Parser};

/// What a model's replies can hold besides their answer.
#[derive(Debug)]
pub(crate) struct Markup {
    pub(crate) reasoning: Option<Markers>,
    pub(crate) call: Option<CallMarkup>,
    /// For a template whose replies are a run of messages.
    pub(crate) messages: Option<Messages>,
}

/// What opens and closes a part of a reply.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Markers {
    pub(crate) open: &'static str,
    pub(crate) close: &'static str,
}

#[derive(Debug)]
pub(crate) struct CallMarkup {
    markers: Markers,
    syntax: Syntax,
}

/// How a call is written between its markers.
#[derive(Debug)]
enum Syntax {
    Gemma4,
    Tags(Tags),
}

/// How a template writes a reply's messages, each headed by whom it's to:
/// itself to reason, the user, or a tool.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Messages {
    /// What a prompt ends in, for the model to write the heading.
    start: &'static str,
    /// What ends a message another follows, up to that one's heading.
    next: &'static str,
    /// What ends a heading.
    content: &'static str,
    /// The headings of a message to itself and of one to the user.
    pub(crate) to_self: &'static str,
    pub(crate) to_user: &'static str,
}

pub(crate) static GEMMA4: Markup = Markup {
    reasoning: Some(GEMMA4_REASONING),
    call: Some(CallMarkup {
        markers: Markers {
            open: "<|tool_call>",
            close: "<tool_call|>",
        },
        syntax: Syntax::Gemma4,
    }),
    messages: None,
};

/// Gemma 4 templates that render a tool result as a `tool` turn, a form
/// llama.cpp's `convert_tool_responses_gemma4` rewrites as outdated.
pub(crate) static GEMMA4_NO_TOOLS: Markup = Markup {
    reasoning: Some(GEMMA4_REASONING),
    call: None,
    messages: None,
};

const GEMMA4_REASONING: Markers = Markers {
    open: "<|channel>thought",
    close: "<channel|>",
};

/// Qwen's and LFM3's.
pub(crate) static FUNCTION_TAGS: Markup = Markup {
    reasoning: Some(Markers {
        open: "<think>",
        close: "</think>",
    }),
    call: Some(CallMarkup {
        markers: Markers {
            open: "<tool_call>",
            close: "</tool_call>",
        },
        syntax: Syntax::Tags(FUNCTION),
    }),
    messages: None,
};

/// Muse Glimmer's, as llama.cpp reads it (common/parsers/muse-glimmer.cpp at
/// b13494). `reasoning` is for a reply a schema holds: it closes where the
/// message to the user opens, whatever the model writes before that.
pub(crate) static MUSE: Markup = Markup {
    reasoning: Some(Markers {
        open: "to=self<|message|>",
        close: "<|eom|><|start|>assistant to=user<|message|>",
    }),
    call: Some(CallMarkup {
        markers: Markers {
            open: "<atem:function_calls>",
            close: "</atem:function_calls>",
        },
        syntax: Syntax::Tags(ATEM),
    }),
    messages: Some(Messages {
        start: "<|start|>assistant",
        next: "<|eom|><|start|>assistant",
        content: "<|message|>",
        to_self: " to=self<|message|>",
        to_user: " to=user<|message|>",
    }),
};

/// A tool call: its name, and arguments that are JSON unless the model wrote
/// them wrong.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Call {
    pub(crate) name: String,
    pub(crate) arguments: String,
}

impl CallMarkup {
    /// Reads one call's `body`. An error means no tool can be named; arguments
    /// that don't parse stay as written, for rig to send the model back to.
    fn parse(&self, body: &str, tools: &[Arc<ToolDefinition>]) -> Result<Call, String> {
        match &self.syntax {
            Syntax::Gemma4 => gemma4::parse(body),
            Syntax::Tags(tags) => function_tags::parse(tags, body, tools),
        }
    }
}

/// Whether `prompt` ends in what its template opened with `open`, so the reply
/// starts in it.
pub(crate) fn opened(open: &str, prompt: &str) -> bool {
    prompt.trim_end().ends_with(open)
}

/// Whether a reply that starts with `start` opens reasoning with `open`, past
/// ASCII whitespace: `None` while `start` could still begin `open`. Reasoning
/// the prompt didn't open comes only there, which the engine and [`Parser`]
/// both read by this.
pub(crate) fn opens(open: &str, start: &[u8]) -> Option<bool> {
    let start = start.trim_ascii_start();
    if start.starts_with(open.as_bytes()) {
        Some(true)
    } else if open.as_bytes().starts_with(start) {
        None
    } else {
        Some(false)
    }
}
