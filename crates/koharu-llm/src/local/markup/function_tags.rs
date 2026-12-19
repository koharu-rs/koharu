//! Calls written as a function's tag around its parameters' tags, each value a
//! string as it is and anything else as JSON.

use std::sync::Arc;

use rig_core::completion::ToolDefinition;
use serde_json::{Map, Value};

use super::Call;

/// How a template spells the tags.
#[derive(Debug)]
pub(super) struct Tags {
    pub(super) function: &'static str,
    pub(super) function_end: &'static str,
    pub(super) parameter: &'static str,
    pub(super) parameter_end: &'static str,
    /// What follows the name in an opening tag.
    pub(super) named: &'static str,
    /// Whether a value is on its own lines.
    pub(super) lines: bool,
}

/// Qwen's and LFM3's.
pub(super) const FUNCTION: Tags = Tags {
    function: "<function=",
    function_end: "</function>",
    parameter: "<parameter=",
    parameter_end: "</parameter>",
    named: ">",
    lines: true,
};

/// Muse Glimmer's.
pub(super) const ATEM: Tags = Tags {
    function: "<atem:invoke name=\"",
    function_end: "</atem:invoke>",
    parameter: "<atem:parameter name=\"",
    parameter_end: "</atem:parameter>",
    named: "\">",
    lines: false,
};

pub(super) fn parse(
    tags: &Tags,
    body: &str,
    tools: &[Arc<ToolDefinition>],
) -> Result<Call, String> {
    let body = body.trim();
    let function = body
        .strip_prefix(tags.function)
        .and_then(|function| function.split_once(tags.named))
        .filter(|(name, _)| !name.trim().is_empty());
    let Some((name, rest)) = function else {
        return Err(format!("a tool call names no function: {body}"));
    };
    let name = name.trim();
    let properties = tools
        .iter()
        .find(|tool| tool.name.as_str() == name)
        .and_then(|tool| tool.parameters.get("properties"));
    let arguments = match parameters(tags, rest, properties) {
        Some(arguments) => Value::Object(arguments).to_string(),
        None => rest.trim().to_owned(),
    };
    Ok(Call {
        name: name.to_owned(),
        arguments,
    })
}

fn parameters(
    tags: &Tags,
    mut rest: &str,
    properties: Option<&Value>,
) -> Option<Map<String, Value>> {
    let mut arguments = Map::new();
    while let Some(at) = rest.find(tags.parameter) {
        let (key, after) = rest[at + tags.parameter.len()..].split_once(tags.named)?;
        let (mut value, after) = after.split_once(tags.parameter_end)?;
        if tags.lines {
            value = value.strip_prefix('\n').unwrap_or(value);
            value = value.strip_suffix('\n').unwrap_or(value);
        }
        let schema = properties.and_then(|properties| properties.get(key));
        arguments.insert(key.trim().to_owned(), read(value, schema));
        rest = after;
    }
    // A function that never closes was cut short.
    rest.contains(tags.function_end).then_some(arguments)
}

/// A string as written, and anything else as the JSON the template wrote. What
/// doesn't read stays text for the schema check to refuse.
fn read(value: &str, schema: Option<&Value>) -> Value {
    if schema.is_some_and(takes_string) {
        return Value::String(value.to_owned());
    }
    serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_owned()))
}

fn takes_string(schema: &Value) -> bool {
    match schema.get("type") {
        Some(Value::String(kind)) => kind == "string",
        Some(Value::Array(kinds)) => kinds.iter().any(|kind| kind == "string"),
        _ => false,
    }
}
