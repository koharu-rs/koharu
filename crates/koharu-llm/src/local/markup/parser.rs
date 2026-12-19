//! Reads a reply's markup as the reply streams.

use std::sync::Arc;

use rig_core::completion::ToolDefinition;

use super::{Call, CallMarkup, Markers, Markup, opened, opens};

/// One piece of a reply.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Item {
    Text(String),
    Reasoning(String),
    Call(Call),
    /// A call the reply ended in the middle of.
    Unfinished(Call),
}

/// What the reply is in the middle of.
#[derive(Clone, Copy, Debug, Default)]
enum State {
    #[default]
    Text,
    /// The start of a reply that may open with this reasoning.
    Start(Markers),
    /// Reasoning, up to the marker that closes it.
    Reasoning(&'static str),
    /// A message's heading, up to its content.
    Heading,
    Call(&'static CallMarkup),
}

/// Reads a reply's text into [`Item`]s, holding back what could be the start
/// of a marker. The default reads every reply as answer text.
#[derive(Default)]
pub(crate) struct Parser {
    state: State,
    /// The markers answer text can stop at, and what each opens.
    markers: Vec<(&'static str, State)>,
    /// What can end a message's heading, and what each says the message is.
    headings: Vec<(&'static str, State)>,
    tools: Vec<Arc<ToolDefinition>>,
    held: String,
    /// Whitespace right after a marker, or before an answer, belongs to no
    /// item.
    skip_space: bool,
    /// Whether the reply is over, so nothing is held back.
    ended: bool,
    items: Vec<Result<Item, String>>,
}

impl Parser {
    /// A parser for the reply to `prompt`. Calls are only looked for when the
    /// request offered `tools`. The reply starts in reasoning when the
    /// prompt's end left a reasoning marker open, and in a heading when it
    /// left that to the model.
    pub(crate) fn new(
        markup: &'static Markup,
        tools: Vec<Arc<ToolDefinition>>,
        prompt: &str,
    ) -> Self {
        // What opens a part of the reply that isn't text, the prompt's end as
        // well as the reply, which in a run of messages is a heading.
        let (start, section) = match (markup.messages, markup.reasoning) {
            (Some(messages), _) => (messages.start, Some((messages.next, State::Heading))),
            (None, Some(Markers { open, close })) => (open, Some((open, State::Reasoning(close)))),
            (None, None) => ("", None),
        };
        let state = section
            .filter(|_| opened(start, prompt))
            .map_or(State::Text, |(_, state)| state);
        let call = markup
            .call
            .as_ref()
            .filter(|_| !tools.is_empty())
            .map(|call| (call.markers.open, State::Call(call)));
        let headings = markup.messages.map(|messages| {
            [
                (messages.to_self, State::Reasoning(messages.next)),
                (messages.content, State::Text),
            ]
        });
        Self {
            state,
            markers: section.into_iter().chain(call).collect(),
            headings: headings.into_iter().flatten().chain(call).collect(),
            tools,
            skip_space: matches!(state, State::Reasoning(_)),
            ..Self::default()
        }
    }

    /// A parser for a reply to `prompt` that a schema holds once its
    /// `reasoning` closes, which may start in the prompt or the reply; once
    /// answer text starts, a JSON string's markers stay literal.
    pub(crate) fn answer(reasoning: Markers, prompt: &str) -> Self {
        Self {
            state: match opened(reasoning.open, prompt) {
                true => State::Reasoning(reasoning.close),
                false => State::Start(reasoning),
            },
            skip_space: true,
            ..Self::default()
        }
    }

    pub(crate) fn feed(&mut self, text: &str) -> Vec<Result<Item, String>> {
        self.held.push_str(text);
        self.read()
    }

    /// What's left at the end of the reply.
    pub(crate) fn finish(&mut self) -> Vec<Result<Item, String>> {
        self.ended = true;
        self.read()
    }

    fn read(&mut self) -> Vec<Result<Item, String>> {
        while self.step() {}
        std::mem::take(&mut self.items)
    }

    /// Reads on from the state the reply is in; answers whether that led to
    /// another, or it needs more of the reply.
    fn step(&mut self) -> bool {
        match self.state {
            State::Text => self.read_text(),
            State::Start(reasoning) => self.read_start(reasoning),
            State::Reasoning(close) => self.read_reasoning(close),
            State::Heading => self.read_heading(),
            State::Call(call) => self.read_call(call),
        }
    }

    fn read_text(&mut self) -> bool {
        match first(&self.held, &self.markers) {
            Some((at, length, state)) => {
                self.send(at, Item::Text);
                self.enter(state, length)
            }
            None => {
                let markers = self.markers.iter().map(|&(marker, _)| marker);
                self.send(self.settled(markers), Item::Text);
                false
            }
        }
    }

    fn read_start(&mut self, reasoning: Markers) -> bool {
        match opens(reasoning.open, self.held.as_bytes()) {
            Some(true) => {
                let space = self.held.len() - self.held.trim_ascii_start().len();
                self.enter(
                    State::Reasoning(reasoning.close),
                    space + reasoning.open.len(),
                )
            }
            None if !self.ended => false,
            _ => self.enter(State::Text, 0),
        }
    }

    fn read_reasoning(&mut self, close: &'static str) -> bool {
        match self.held.find(close) {
            Some(at) => {
                self.send(at, Item::Reasoning);
                self.enter(self.after(close), close.len())
            }
            None => {
                self.send(self.settled([close].into_iter()), Item::Reasoning);
                false
            }
        }
    }

    fn read_heading(&mut self) -> bool {
        match first(&self.held, &self.headings) {
            Some((at, length, state)) => self.enter(state, at + length),
            None => {
                let held = self.held.trim();
                if self.ended && !held.is_empty() {
                    self.items
                        .push(Err(format!("the reply doesn't say whom it's to: {held}")));
                }
                false
            }
        }
    }

    fn read_call(&mut self, call: &CallMarkup) -> bool {
        match self.held.find(call.markers.close) {
            Some(at) => {
                let read = call.parse(&self.held[..at], &self.tools);
                self.items.push(read.map(Item::Call));
                let close = call.markers.close;
                self.enter(self.after(close), at + close.len())
            }
            None => {
                if self.ended && !self.held.trim().is_empty() {
                    let read = call.parse(&self.held, &self.tools);
                    self.items.push(read.map(Item::Unfinished));
                }
                false
            }
        }
    }

    /// What `close` leads to: text, unless it opens something too, as what ends
    /// a message opens the next one's heading.
    fn after(&self, close: &str) -> State {
        self.markers
            .iter()
            .find(|(marker, _)| *marker == close)
            .map_or(State::Text, |&(_, state)| state)
    }

    /// Goes on in `state`, past the next `length` bytes, which belong to no
    /// item; answers that the reply led here.
    fn enter(&mut self, state: State, length: usize) -> bool {
        self.held.drain(..length);
        self.state = state;
        self.skip_space = true;
        true
    }

    /// Sends the next `length` bytes as an item, without the whitespace a
    /// marker left.
    fn send(&mut self, length: usize, item: fn(String) -> Item) {
        let text = &self.held[..length];
        let text = match self.skip_space {
            true => text.trim_start(),
            false => text,
        };
        if !text.is_empty() {
            self.items.push(Ok(item(text.to_owned())));
            self.skip_space = false;
        }
        self.held.drain(..length);
    }

    /// How many of the held bytes can't be the start of one of `markers`.
    fn settled<'a>(&self, markers: impl Iterator<Item = &'a str>) -> usize {
        let partial = markers
            .filter(|_| !self.ended)
            .filter_map(|marker| {
                (1..marker.len())
                    .rev()
                    .find(|&length| self.held.ends_with(&marker[..length]))
            })
            .max();
        self.held.len() - partial.unwrap_or(0)
    }
}

/// The first of `markers` in `text`: where it is, its length, and what it
/// leads to.
fn first(text: &str, markers: &[(&'static str, State)]) -> Option<(usize, usize, State)> {
    markers
        .iter()
        .filter_map(|&(marker, state)| Some((text.find(marker)?, marker.len(), state)))
        .min_by_key(|&(at, ..)| at)
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use rig_core::message::ToolName;
    use serde_json::{Value, json};

    use super::*;
    use crate::local::markup::{FUNCTION_TAGS, GEMMA4, INKLING, MUSE};

    fn tools() -> Vec<Arc<ToolDefinition>> {
        vec![Arc::new(ToolDefinition::new(
            ToolName::new("get_page").expect("`get_page` names a tool"),
            "",
            json!({
                "type": "object",
                "properties": {
                    "page": {"type": "integer"},
                    "title": {"type": "string"},
                    "number": {"type": "string"},
                },
            }),
        ))]
    }

    fn all(parser: &mut Parser, pieces: &[&str]) -> Vec<Item> {
        let mut items: Vec<Item> = Vec::new();
        let mut results = Vec::new();
        for piece in pieces {
            results.extend(parser.feed(piece));
        }
        results.extend(parser.finish());
        for result in results {
            let item = result.expect("every item reads");
            // Streaming splits text and reasoning at arbitrary points.
            match (items.last_mut(), item) {
                (Some(Item::Text(held)), Item::Text(more))
                | (Some(Item::Reasoning(held)), Item::Reasoning(more)) => held.push_str(&more),
                (_, item) => items.push(item),
            }
        }
        items
    }

    /// [`reads`] by a parser for `prompt` that's offered the tools.
    fn parses(markup: &'static Markup, prompt: &str, reply: &str, expected: &[Item]) {
        reads(|| Parser::new(markup, tools(), prompt), reply, expected);
    }

    fn answering(markup: &Markup, prompt: &str) -> Parser {
        Parser::answer(markup.reasoning.expect("the model reasons"), prompt)
    }

    /// The same items whether the reply arrives whole or cut anywhere.
    fn reads(parser: impl Fn() -> Parser, reply: &str, expected: &[Item]) {
        let whole = all(&mut parser(), &[reply]);
        assert_eq!(whole, expected, "whole");
        for (at, _) in reply.char_indices().skip(1) {
            let cut = all(&mut parser(), &[&reply[..at], &reply[at..]]);
            assert_eq!(cut, expected, "cut at byte {at}");
        }
    }

    fn call(name: &str, arguments: Value) -> Item {
        Item::Call(Call {
            name: name.to_owned(),
            arguments: arguments.to_string(),
        })
    }

    fn arguments(item: &Item) -> Value {
        let Item::Call(call) = item else {
            panic!("a call");
        };
        serde_json::from_str(&call.arguments).expect("the arguments are JSON")
    }

    #[test]
    fn gemma4() {
        let reply = indoc! {r#"
            <|channel>thought
            I should read it.
            <channel|><|tool_call>call:get_page{flags:[<|"|>a<|"|>,1],on:true,page:3,title:<|"|>一, {two}<|"|>,nested:{x:null}}<tool_call|>"#
        };
        let items = all(
            &mut Parser::new(&GEMMA4, tools(), "<|turn>model\n"),
            &[reply],
        );
        assert_eq!(items[0], Item::Reasoning("I should read it.\n".to_owned()));
        assert_eq!(
            arguments(&items[1]),
            json!({
                "flags": ["a", 1],
                "on": true,
                "page": 3,
                "title": "一, {two}",
                "nested": {"x": null},
            })
        );
        parses(&GEMMA4, "<|turn>model\n", reply, &items);
    }

    #[test]
    fn gemma4_starts_in_reasoning_after_a_tool_result() {
        parses(
            &GEMMA4,
            "<tool_response|><|channel>thought\n",
            "Done.\n<channel|>The answer.",
            &[
                Item::Reasoning("Done.\n".to_owned()),
                Item::Text("The answer.".to_owned()),
            ],
        );
    }

    #[test]
    fn gemma4_drops_an_empty_thought() {
        parses(
            &GEMMA4,
            "<|turn>model\n",
            "<|channel>thought\n<channel|>The answer.",
            &[Item::Text("The answer.".to_owned())],
        );
    }

    #[test]
    fn gemma4_arguments_that_do_not_parse_stay_as_written() {
        let reply = "<|tool_call>call:get_page{page:three}<tool_call|>";
        parses(
            &GEMMA4,
            "",
            reply,
            &[Item::Call(Call {
                name: "get_page".to_owned(),
                arguments: "{page:three}".to_owned(),
            })],
        );
    }

    #[test]
    fn function_tags() {
        let reply = indoc! {"
            <think>
            I should read it.
            </think>

            Reading.

            <tool_call>
            <function=get_page>
            <parameter=page>
            3
            </parameter>
            <parameter=title>
            3
            </parameter>
            <parameter=number>
            </parameter>
            </function>
            </tool_call>
            <tool_call>
            <function=get_page>
            </function>
            </tool_call>"
        };
        let items = all(
            &mut Parser::new(&FUNCTION_TAGS, tools(), "<|im_start|>assistant\n"),
            &[reply],
        );
        assert_eq!(items[0], Item::Reasoning("I should read it.\n".to_owned()));
        assert_eq!(items[1], Item::Text("Reading.\n\n".to_owned()));
        // A string stays text even when it reads as a number.
        assert_eq!(
            arguments(&items[2]),
            json!({"page": 3, "title": "3", "number": ""})
        );
        assert_eq!(items[3], call("get_page", json!({})));
        parses(&FUNCTION_TAGS, "<|im_start|>assistant\n", reply, &items);
    }

    #[test]
    fn muse() {
        let reply = indoc! {r#"
             to=self<|message|>I should read both.<|eom|><|start|>assistant to=commentary<|message|>Reading.<|eom|><|start|>assistant to=get_page<|message|><atem:function_calls>
            <atem:invoke name="get_page">
            <atem:parameter name="page">3</atem:parameter>
            <atem:parameter name="title"> "3"
            </atem:parameter>
            </atem:invoke>
            </atem:function_calls><|eom|><|start|>assistant to=get_page<|message|><atem:function_calls>
            <atem:invoke name="get_page">
            </atem:invoke>
            </atem:function_calls>"#
        };
        let prompt = "<|start|>assistant";
        let items = all(&mut Parser::new(&MUSE, tools(), prompt), &[reply]);
        assert_eq!(
            items[..2],
            [
                Item::Reasoning("I should read both.".to_owned()),
                Item::Text("Reading.".to_owned()),
            ]
        );
        // A string keeps its spaces and lines.
        assert_eq!(
            arguments(&items[2]),
            json!({"page": 3, "title": " \"3\"\n"})
        );
        assert_eq!(items[3], call("get_page", json!({})));
        parses(&MUSE, prompt, reply, &items);
        parses(
            &MUSE,
            prompt,
            " to=user<|message|>The answer.",
            &[Item::Text("The answer.".to_owned())],
        );
        let mut unaddressed = Parser::new(&MUSE, tools(), prompt);
        unaddressed.feed("The answer.");
        assert!(unaddressed.finish()[0].is_err());
    }

    #[test]
    fn inkling() {
        let reply = "<|message_model|><|content_thinking|>I should read both.<|end_message|><|message_model|><|content_text|>Reading.<|end_message|><|message_model|>get_page<|content_invoke_tool_json|>{\"name\":\"get_page\",\"args\":{\"page\":3,\"title\":\"{a}\"}}<|end_message|><|message_model|>get_page<|content_invoke_tool_json|>{\"name\":\"get_page\",\"args\":{}}<|end_message|>";
        let prompt = "Thinking effort level: 0.9<|end_message|>";
        let items = all(&mut Parser::new(&INKLING, tools(), prompt), &[reply]);
        assert_eq!(
            items[..2],
            [
                Item::Reasoning("I should read both.".to_owned()),
                Item::Text("Reading.".to_owned()),
            ]
        );
        assert_eq!(arguments(&items[2]), json!({"page": 3, "title": "{a}"}));
        assert_eq!(items[3], call("get_page", json!({})));
        parses(&INKLING, prompt, reply, &items);
        // One the prompt heads, as without reasoning, ends as any other.
        parses(
            &INKLING,
            "<|end_message|><|message_model|><|content_text|>",
            "The answer.<|end_message|>",
            &[Item::Text("The answer.".to_owned())],
        );
    }

    #[test]
    fn function_tags_start_in_reasoning_when_the_prompt_opens_it() {
        for prompt in ["assistant\n<think>\n", "assistant\n<think>"] {
            parses(
                &FUNCTION_TAGS,
                prompt,
                "Thinking.</think>The answer.",
                &[
                    Item::Reasoning("Thinking.".to_owned()),
                    Item::Text("The answer.".to_owned()),
                ],
            );
        }
        // Reasoning turned off leaves the prompt ending in the closing marker.
        parses(
            &FUNCTION_TAGS,
            "assistant\n<think></think>",
            "The answer.",
            &[Item::Text("The answer.".to_owned())],
        );
    }

    #[test]
    fn no_tools_means_no_calls() {
        let reply = "<tool_call>not a call</tool_call>";
        let items = all(&mut Parser::new(&FUNCTION_TAGS, Vec::new(), ""), &[reply]);
        assert_eq!(items, [Item::Text(reply.to_owned())]);
    }

    #[test]
    fn a_plain_parser_reads_markers_as_text() {
        let reply = "{\"text\": \"<think>a</think><tool_call>\"}";
        assert_eq!(
            all(&mut Parser::default(), &[reply]),
            [Item::Text(reply.to_owned())]
        );
    }

    #[test]
    fn a_call_cut_short_still_reaches_rig() {
        let items = all(
            &mut Parser::new(&FUNCTION_TAGS, tools(), ""),
            &["<tool_call><function=get_page><parameter=page>3"],
        );
        assert_eq!(
            items,
            [Item::Unfinished(Call {
                name: "get_page".to_owned(),
                arguments: "<parameter=page>3".to_owned(),
            })]
        );
    }

    #[test]
    fn a_call_with_no_tool_named_fails() {
        let mut parser = Parser::new(&FUNCTION_TAGS, tools(), "");
        let results = parser.feed("<tool_call>nothing</tool_call>");
        assert!(results[0].is_err());
    }

    #[test]
    fn an_answer_after_reasoning_holds_no_markers() {
        // Reasoning the template left open, then a JSON answer whose string
        // holds what would otherwise open reasoning again.
        let reply = "Reading it.\n</think>\n\n{\"01\": \"<think>a</think>\"}";
        let expected = [
            Item::Reasoning("Reading it.\n".to_owned()),
            Item::Text("{\"01\": \"<think>a</think>\"}".to_owned()),
        ];
        let prompt = "<|im_start|>assistant\n<think>\n";
        reads(|| answering(&FUNCTION_TAGS, prompt), reply, &expected);
        let reply = "Reading it.\n<|eom|><|start|>assistant to=user<|message|>{\"01\": \"<think>a</think>\"}";
        let prompt = "<|start|>assistant to=self<|message|>";
        reads(|| answering(&MUSE, prompt), reply, &expected);
        let reply = "Reading it.\n<|end_message|><|message_model|><|content_text|>{\"01\": \"<think>a</think>\"}";
        let prompt = "<|message_model|><|content_thinking|>";
        reads(|| answering(&INKLING, prompt), reply, &expected);
        // With reasoning off the reply is all answer.
        let closed = "<|im_start|>assistant\n<think>\n\n</think>\n\n";
        assert_eq!(
            all(
                &mut answering(&FUNCTION_TAGS, closed),
                &["{\"01\": \"<think>\"}"]
            ),
            [Item::Text("{\"01\": \"<think>\"}".to_owned())]
        );
    }

    #[test]
    fn an_answer_with_generated_reasoning_holds_no_markers() {
        for (markup, prompt, reply, answer) in [
            (
                &GEMMA4,
                "<|turn>model\n",
                "<|channel>thought\nReading it.\n<channel|>\n{\"01\": \"<|channel>thought\\n<channel|>\"}",
                "{\"01\": \"<|channel>thought\\n<channel|>\"}",
            ),
            // Whitespace before the reasoning belongs to no item.
            (
                &FUNCTION_TAGS,
                "<|im_start|>assistant\n",
                "\n<think>\nReading it.\n</think>\n{\"01\": \"<think>a</think>\"}",
                "{\"01\": \"<think>a</think>\"}",
            ),
        ] {
            let expected = [
                Item::Reasoning("Reading it.\n".to_owned()),
                Item::Text(answer.to_owned()),
            ];
            reads(|| answering(markup, prompt), reply, &expected);
        }
    }

    #[test]
    fn an_answer_without_reasoning_reads_markers_as_text() {
        let reply = " \n{\"01\": \"<|channel>thought\\n<channel|><think>a</think>\"}";
        for markup in [&GEMMA4, &FUNCTION_TAGS] {
            let expected = [Item::Text(reply.trim_start().to_owned())];
            reads(|| answering(markup, ""), reply, &expected);
        }
    }
}
