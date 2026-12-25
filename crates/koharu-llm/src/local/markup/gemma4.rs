//! Gemma 4's call syntax, `call:name{key:value,...}`, as its chat template's
//! `format_argument` writes it: strings between `<|"|>`, bare keys, and bare
//! numbers, booleans, and nulls.

use serde_json::{Map, Value};

use super::Call;

const QUOTE: &str = "<|\"|>";

pub(super) fn parse(body: &str) -> Result<Call, String> {
    let body = body.trim();
    let call = body
        .strip_prefix("call:")
        .and_then(|call| call.split_once('{'))
        .filter(|(name, _)| !name.trim().is_empty());
    let Some((name, rest)) = call else {
        return Err(format!("a Gemma 4 tool call names no tool: {body}"));
    };
    let mut reader = Reader(rest);
    let arguments = match reader.object() {
        Some(arguments) if reader.0.trim().is_empty() => Value::Object(arguments).to_string(),
        _ => format!("{{{rest}"),
    };
    Ok(Call {
        name: name.trim().to_owned(),
        arguments,
    })
}

/// Reads values off the front of what's left of a call's arguments.
struct Reader<'a>(&'a str);

impl Reader<'_> {
    fn value(&mut self) -> Option<Value> {
        if self.eat(QUOTE) {
            self.quoted().map(Value::String)
        } else if self.eat("{") {
            self.object().map(Value::Object)
        } else if self.eat("[") {
            self.array().map(Value::Array)
        } else {
            self.bare()
        }
    }

    /// The rest of an object whose brace is open.
    fn object(&mut self) -> Option<Map<String, Value>> {
        let mut object = Map::new();
        while !self.eat("}") {
            object.insert(self.key()?, self.value()?);
            self.separator("}")?;
        }
        Some(object)
    }

    /// The rest of an array whose bracket is open.
    fn array(&mut self) -> Option<Vec<Value>> {
        let mut array = Vec::new();
        while !self.eat("]") {
            array.push(self.value()?);
            self.separator("]")?;
        }
        Some(array)
    }

    /// A key, quoted or bare, and its colon.
    fn key(&mut self) -> Option<String> {
        if self.eat(QUOTE) {
            let key = self.quoted()?;
            self.0 = self.0.strip_prefix(':')?;
            return Some(key);
        }
        let (key, rest) = self.0.split_once(':')?;
        self.0 = rest;
        Some(key.trim().to_owned())
    }

    /// The rest of a string whose quote is open.
    fn quoted(&mut self) -> Option<String> {
        let (text, rest) = self.0.split_once(QUOTE)?;
        self.0 = rest;
        Some(text.to_owned())
    }

    /// A number, a boolean, or null.
    fn bare(&mut self) -> Option<Value> {
        let end = self.0.find([',', '}', ']']).unwrap_or(self.0.len());
        let (literal, rest) = self.0.split_at(end);
        self.0 = rest;
        serde_json::from_str(literal.trim())
            .ok()
            .filter(|value: &Value| !value.is_string())
    }

    /// Takes a comma, or checks that `close` comes next.
    fn separator(&mut self, close: &str) -> Option<()> {
        (self.eat(",") || self.0.trim_start().starts_with(close)).then_some(())
    }

    /// Takes `text`, past whitespace, when it comes next.
    fn eat(&mut self, text: &str) -> bool {
        let rest = self.0.trim_start().strip_prefix(text);
        self.0 = rest.unwrap_or(self.0);
        rest.is_some()
    }
}
