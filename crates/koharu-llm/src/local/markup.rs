//! Each model family's native tool-call and reasoning markup, as the catalog's
//! chat templates write it, and the parser that reads it from a reply as the
//! reply streams.

mod function_tags;
mod gemma4;
mod parser;

use std::sync::Arc;

use rig_core::completion::{Effort, ToolDefinition};

use function_tags::{ATEM, FUNCTION, Tags};
pub(crate) use parser::{Item, Parser};

/// What a model's replies can hold besides their answer, and what its chat
/// template asks for that others don't.
#[derive(Debug)]
pub(crate) struct Markup {
    pub(crate) reasoning: Option<Markers>,
    pub(crate) call: Option<CallMarkup>,
    /// For a template whose replies are a run of messages.
    pub(crate) messages: Option<Messages>,
    /// What the template gets as `reasoning_effort`, `None` leaving it
    /// undefined, for a request's effort, which is `None` without reasoning.
    pub(crate) effort: fn(Option<Effort>) -> Option<&'static str>,
    /// What the template writes for an image, for one that gives each image a
    /// message of its own; the engine's marker takes its place.
    pub(crate) image: Option<&'static str>,
    /// The template to use in place of the GGUF's.
    pub(crate) template: Option<&'static str>,
}

/// A template that asks for nothing, and whose replies are all answer.
pub(crate) const PLAIN: Markup = Markup {
    reasoning: None,
    call: None,
    messages: None,
    effort: |_| None,
    image: None,
    template: None,
};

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
    /// `{"name":"name","args":{...}}`, with no space between its parts.
    Json,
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
    /// What ends the heading of one that isn't to itself.
    content: &'static str,
    /// The headings of a message to itself and of one to the user.
    pub(crate) to_self: &'static str,
    pub(crate) to_user: &'static str,
}

pub(crate) const GEMMA4: Markup = Markup {
    reasoning: Some(GEMMA4_REASONING),
    call: Some(CallMarkup {
        markers: Markers {
            open: "<|tool_call>",
            close: "<tool_call|>",
        },
        syntax: Syntax::Gemma4,
    }),
    ..PLAIN
};

/// Gemma 4 templates that render a tool result as a `tool` turn, a form
/// llama.cpp's `convert_tool_responses_gemma4` rewrites as outdated.
pub(crate) const GEMMA4_NO_TOOLS: Markup = Markup {
    reasoning: Some(GEMMA4_REASONING),
    ..PLAIN
};

const GEMMA4_REASONING: Markers = Markers {
    open: "<|channel>thought",
    close: "<channel|>",
};

/// Qwen's and LFM3's.
pub(crate) const FUNCTION_TAGS: Markup = Markup {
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
    // Qwen 3.8's reads high as xhigh, and Qwen 4's refuses medium; the others
    // read none.
    effort: |effort| effort.map(level),
    ..PLAIN
};

/// Ternary Bonsai's, which is Qwen 3.8's but refuses high, and reasons at low
/// as it does at xhigh.
pub(crate) const BONSAI: Markup = Markup {
    effort: |effort| {
        effort.map(|effort| match effort {
            Effort::Minimal | Effort::Low | Effort::Medium => "medium",
            _ => "xhigh",
        })
    },
    ..FUNCTION_TAGS
};

/// Inkling 2's, as llama.cpp reads it (common/parsers/inkling.cpp at b13494):
/// a call's marker ends the heading that names its tool.
pub(crate) const INKLING: Markup = Markup {
    reasoning: Some(Markers {
        open: "<|message_model|><|content_thinking|>",
        close: "<|end_message|><|message_model|><|content_text|>",
    }),
    call: Some(CallMarkup {
        markers: Markers {
            open: "<|content_invoke_tool_json|>",
            close: "<|end_message|>",
        },
        syntax: Syntax::Json,
    }),
    messages: Some(Messages {
        start: "<|end_message|>",
        next: "<|end_message|>",
        content: "<|content_text|>",
        to_self: "<|message_model|><|content_thinking|>",
        to_user: "<|message_model|><|content_text|>",
    }),
    effort: |effort| Some(effort.map_or("none", |effort| effort.as_str())),
    image: Some("<|content_image|><|unused_200054|>"),
    ..PLAIN
};

/// Sakura's, which takes no system prompt and opens each message with its one
/// instruction, "translate the Japanese text below into Chinese", as its card
/// writes it; the GGUF keeps Qwen 3's template, which can't.
pub(crate) const SAKURA: Markup = Markup {
    template: Some(
        r"{%- for message in messages -%}
        {%- if message.role == 'user' -%}
            {{- '<|im_start|>user\n将下面的日文文本翻译成中文：' ~ message.content ~ '<|im_end|>\n' -}}
        {%- elif message.role == 'assistant' -%}
            {{- '<|im_start|>assistant\n' ~ message.content ~ '<|im_end|>\n' -}}
        {%- endif -%}
        {%- endfor -%}
        {{- '<|im_start|>assistant\n' -}}",
    ),
    ..PLAIN
};

/// Muse Glimmer's, as llama.cpp reads it (common/parsers/muse-glimmer.cpp at
/// b13494). `reasoning` is for a reply a schema holds: it closes where the
/// message to the user opens, whatever the model writes before that.
pub(crate) const MUSE: Markup = Markup {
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
    // The template has no level for none and reads an undefined effort as
    // xhigh, so without reasoning it gets the lowest
    // (ggml-org/llama.cpp#35191).
    effort: |effort| Some(effort.map_or("low", level)),
    ..PLAIN
};

/// `effort` as the one of low, medium, high, and xhigh nearest to it.
fn level(effort: Effort) -> &'static str {
    match effort {
        Effort::Minimal | Effort::Low => "low",
        Effort::Medium => "medium",
        Effort::High => "high",
        _ => "xhigh",
    }
}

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
            Syntax::Json => json(body),
            Syntax::Tags(tags) => function_tags::parse(tags, body, tools),
        }
    }
}

/// Reads a call of [`Syntax::Json`].
fn json(body: &str) -> Result<Call, String> {
    let (name, arguments) = body
        .trim()
        .strip_prefix(r#"{"name":""#)
        .and_then(|call| call.split_once(r#"","args":"#))
        .ok_or_else(|| format!("a tool call names no tool: {body}"))?;
    Ok(Call {
        name: name.to_owned(),
        // The last brace closes the call, which one cut short doesn't have.
        arguments: arguments.strip_suffix('}').unwrap_or(arguments).to_owned(),
    })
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
