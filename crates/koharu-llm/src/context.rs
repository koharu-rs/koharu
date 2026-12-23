//! A conversation kept inside a model's context window, with rig-memory's
//! compaction: nothing in rig's agent runs it, so this does.

use std::{borrow::Borrow, sync::Arc};

use anyhow::{Context as _, Error, Result};
use rig_core::{
    catalog::{ModelSpec, ReasoningSupport},
    completion::{Message, Usage},
    conversation::Conversation,
    driver::DynModel,
    operation::Completion,
};
use rig_memory::{
    CompactionCut, CompactionSettings, apply_summary, extract_summary, find_cut_point,
    may_keep_from, message_estimate, plan_compaction_at, summarized_prefix, summary_author,
    summary_request,
};

use crate::TRANSLATION;

/// The smallest window a summary is asked for in. rig leaves 4,096 tokens of it
/// for the reply and 4,096 for an estimate that falls short, so in 8,192 the
/// request holds none of the conversation (`summary_request`,
/// crates/rig-memory/src/compaction.rs at d9e6da6c). This leaves the messages
/// as much as the reply.
const SUMMARY_WINDOW: u32 = 3 * 4_096;

/// A conversation that fits the model it's sent to.
///
/// It's kept in memory; where a conversation is saved isn't decided.
#[derive(Clone, Debug, Default)]
pub struct Context {
    conversation: Conversation,
    /// The tokens a provider last reported, and how many messages they cover.
    /// rig's estimate of 4 bytes a token undercounts Japanese and Chinese,
    /// so it only stands in for what comes after them.
    count: Option<(u64, usize)>,
}

impl Context {
    /// What the next request sends as its history.
    #[must_use]
    pub fn messages(&self) -> &[Arc<Message>] {
        self.conversation.messages()
    }

    /// Adds replies to one history, in order, each with the messages of its
    /// run and the usage of its last model call. Each usage covers that history
    /// and its own reply, so only the first reply's sets the count, and the
    /// others are estimated.
    pub fn record(&mut self, replies: impl IntoIterator<Item = (Vec<Message>, Usage)>) {
        for (index, (messages, usage)) in replies.into_iter().enumerate() {
            self.conversation.extend(messages);
            if index == 0 {
                let through = self.conversation.messages().len();
                self.count = usage.context_tokens().map(|tokens| (tokens, through));
            }
        }
    }

    /// Compacts if a request that goes on with `next` wouldn't leave the model's
    /// reserve free. A model with no known limit is never over; [`Self::compact`]
    /// answers its refusal. As in rig's own agent, a summary that fails leaves
    /// the conversation as it was.
    pub async fn fit(&mut self, model: &DynModel<Completion>, next: &Message) {
        let Some(spec) = model.spec() else {
            return;
        };
        let tokens = self.tokens() + estimate_tokens(&[next]);
        let over = spec
            .input_limit()
            .is_some_and(|limit| compaction(spec).should_compact(tokens, limit.into()));
        if over && let Err(error) = self.compact_with(model, spec, false).await {
            tracing::warn!("{error:#}");
        }
    }

    /// Compacts now, because the model refused the request as too long.
    pub async fn compact(&mut self, model: &DynModel<Completion>) -> Result<()> {
        let spec = model
            .spec()
            .context("the model says nothing of its limits")?;
        self.compact_with(model, spec, true).await
    }

    /// Summarizes older messages, or drops them for a model that can't, keeping
    /// the newest.
    async fn compact_with(
        &mut self,
        model: &DynModel<Completion>,
        spec: &ModelSpec,
        refused: bool,
    ) -> Result<()> {
        let keep = self.keep(spec, refused);
        if !summarizes(spec) {
            self.drop_turns(keep);
            return Ok(());
        }
        let messages = self.conversation.messages();
        let end = messages.len();
        let range = (summarized_prefix(&self.conversation), end);
        let mut cut = find_cut_point(messages, range, keep);
        // A last message that fills what's kept would be refused again.
        if refused && cut + 1 == end {
            cut = end;
        }
        let Some(plan) = plan_compaction_at(&self.conversation, cut) else {
            return Ok(());
        };
        let summary = summarize(&plan, model, spec)
            .await
            .context("couldn't summarize the conversation")?;
        if apply_summary(&mut self.conversation, &plan.replaces, &summary).is_some() {
            self.count = None;
        }
        Ok(())
    }

    /// Drops the oldest turns, keeping about `keep` tokens of the newest and at
    /// least the last turn.
    fn drop_turns(&mut self, keep: u64) {
        let messages = self.conversation.messages();
        let cut = find_cut_point(messages, (0, messages.len()), keep);
        // The cut may be at a reply, but a reply stays with the turn it answers,
        // and so do its tool calls' results, which are user messages too.
        let turn = (1..messages.len()).rfind(|&at| {
            at <= cut
                && matches!(*messages[at], Message::User { .. })
                && may_keep_from(messages, at)
        });
        if let Some(turn) = turn {
            self.conversation
                .splice(..turn, std::iter::empty(), summary_author());
            self.count = None;
        }
    }

    /// How many tokens of the newest messages a compaction keeps, as rig
    /// estimates them, which can make fewer of Japanese and Chinese than the
    /// provider counted.
    fn keep(&self, spec: &ModelSpec, refused: bool) -> u64 {
        let estimate = estimate_tokens(self.messages());
        let keep = compaction(spec).keep_recent_tokens;
        let keep = (keep * estimate / self.tokens().max(1)).clamp(keep / 4, keep);
        // What the model refused gets shorter, even if it would all be kept.
        if refused {
            keep.min(estimate / 2)
        } else {
            keep
        }
    }

    /// About how many tokens the next request's history takes.
    fn tokens(&self) -> u64 {
        let messages = self.conversation.messages();
        match self.count {
            Some((tokens, through)) => {
                tokens.saturating_add(estimate_tokens(messages.get(through..).unwrap_or_default()))
            }
            None => estimate_tokens(messages),
        }
    }
}

/// rig's defaults, which assume a large window (16,384 tokens reserved and
/// 20,000 of the newest kept), capped at a quarter of this model's, so a small
/// local model still works.
pub fn compaction(spec: &ModelSpec) -> CompactionSettings {
    let mut settings = CompactionSettings::default();
    if let Some(limit) = spec.input_limit() {
        let quarter = u64::from(limit) / 4;
        settings.reserve_tokens = settings.reserve_tokens.min(quarter);
        settings.keep_recent_tokens = settings.keep_recent_tokens.min(quarter);
    }
    settings
}

/// Whether the model `spec` describes can summarize a conversation: one that
/// only translates can't, nor one with too small a window.
fn summarizes(spec: &ModelSpec) -> bool {
    spec.details.kind.as_deref() != Some(TRANSLATION)
        && spec
            .context_window
            .or(spec.input_limit())
            .is_none_or(|window| window >= SUMMARY_WINDOW)
}

/// rig's estimate of `messages`' tokens, as a [`compaction`] counts what it
/// keeps: without the 4 rig otherwise adds to each message.
pub fn estimate_tokens(messages: &[impl Borrow<Message>]) -> u64 {
    messages
        .iter()
        .map(|message| message_estimate(message.borrow()).saturating_sub(4) as u64)
        .sum()
}

/// What `plan` summarizes, in one call.
async fn summarize(
    plan: &CompactionCut,
    model: &DynModel<Completion>,
    spec: &ModelSpec,
) -> Result<String> {
    let previous = plan.previous.as_deref();
    let mut request = summary_request(&plan.messages, (previous, ""), spec, None, None)?;
    // rig asks a model whose reasoning levels it doesn't know for a low one,
    // which a local model would think at and a hosted one may refuse.
    if matches!(spec.reasoning, ReasoningSupport::Unknown { .. }) {
        request.options.reasoning = None;
    }
    let response = model.stream(request)?.finish().await?;
    extract_summary(&response).map_err(Error::msg)
}

#[cfg(test)]
mod tests {
    use rig_core::{
        completion::AssistantContent,
        message::{CallId, LocalCallId, ToolName},
    };
    use serde_json::json;

    use super::*;
    use crate::local::{
        markup::FUNCTION_TAGS,
        scripted::{scripted, scripted_kind},
    };

    fn usage(tokens: u64) -> Usage {
        let mut usage = Usage::default();
        usage.input_tokens = Some(tokens);
        usage
    }

    fn turns(count: usize, text: &str) -> Vec<Message> {
        (0..count)
            .flat_map(|_| [Message::user(text), Message::assistant(text)])
            .collect()
    }

    #[test]
    fn only_the_first_reply_in_a_batch_sets_the_count() {
        let mut context = Context::default();
        let first = vec![Message::user("One."), Message::assistant("A.")];
        let second = vec![Message::user("x".repeat(4000)), Message::assistant("B.")];
        let estimate = estimate_tokens(&second);
        context.record([(first, usage(100)), (second, usage(100))]);
        assert_eq!(context.tokens(), 100 + estimate);
    }

    #[test]
    fn with_no_usage_it_estimates() {
        let mut context = Context::default();
        let messages = vec![Message::user("x".repeat(4000))];
        let estimate = estimate_tokens(&messages);
        context.record([(messages, Usage::default())]);
        assert_eq!(context.tokens(), estimate);
    }

    #[tokio::test]
    async fn a_conversation_that_fits_is_left_alone() {
        // An empty script: asking the model anything panics its thread.
        let script = scripted(Some(&FUNCTION_TAGS), 8192, Vec::new());
        let mut context = Context::default();
        context.record([(vec![Message::user("Hi.")], usage(10))]);
        context.fit(&script.model, &Message::user("Go on.")).await;
        assert_eq!(context.messages().len(), 1);
    }

    #[tokio::test]
    async fn older_messages_are_summarized() {
        let script = scripted(
            Some(&FUNCTION_TAGS),
            SUMMARY_WINDOW,
            vec![Ok("The story so far.")],
        );
        let mut context = Context::default();
        context.record([(turns(40, &"x".repeat(1000)), Usage::default())]);
        context.fit(&script.model, &Message::user("Go on.")).await;
        assert!(context.messages().len() < 80);
        let Message::User { content } = &*context.messages()[0] else {
            panic!("a summary");
        };
        assert!(format!("{content:?}").contains("The story so far."));
        assert!(context.tokens() < 4000);
        let prompts = script.prompts.lock().unwrap();
        assert!(prompts[0].contains("[User]: xxx"));
    }

    /// rig's estimate of these messages is three quarters of what they take,
    /// and by it 37 of them would be kept.
    #[tokio::test]
    async fn japanese_is_kept_by_what_the_provider_counted() {
        let script = scripted(Some(&FUNCTION_TAGS), 32_768, vec![Ok("これまでの話。")]);
        let mut context = Context::default();
        context.record([(turns(42, &"あ".repeat(300)), usage(25_200))]);
        context.fit(&script.model, &Message::user("次。")).await;
        assert!(
            context.messages().len() < 32,
            "{}",
            context.messages().len()
        );
    }

    #[tokio::test]
    async fn a_summary_that_fails_leaves_the_conversation_as_it_was() {
        let script = scripted(Some(&FUNCTION_TAGS), SUMMARY_WINDOW, vec![Ok(" ")]);
        let mut context = Context::default();
        context.record([(turns(40, &"x".repeat(1000)), Usage::default())]);
        context.fit(&script.model, &Message::user("Go on.")).await;
        assert_eq!(context.messages().len(), 80);
    }

    #[tokio::test]
    async fn a_translation_model_drops_its_oldest_turns_unsummarized() {
        // An empty script: asking the model for a summary panics its thread.
        let script = scripted_kind(Some(&FUNCTION_TAGS), Some(TRANSLATION), 4000, Vec::new());
        let mut context = Context::default();
        context.record([(turns(40, &"x".repeat(1000)), Usage::default())]);
        context.fit(&script.model, &Message::user("Go on.")).await;
        // The newest pages stay whole, each turn with its reply.
        let kept = context.messages();
        assert!(kept.len() < 80 && kept.len() % 2 == 0, "{}", kept.len());
        assert!(matches!(*kept[0], Message::User { .. }));
        assert!(context.tokens() < 3000);
    }

    /// A tool's result is a user message, but starts no turn.
    #[tokio::test]
    async fn a_window_too_small_to_summarize_in_drops_whole_turns() {
        // An empty script: asking the model for a summary panics its thread.
        let script = scripted(Some(&FUNCTION_TAGS), 8192, Vec::new());
        let name = ToolName::new("get_page").unwrap();
        let call = AssistantContent::tool_call("1", name.clone(), json!({}));
        let id = CallId::Local(LocalCallId::new());
        let mut messages = turns(20, &"x".repeat(1000));
        messages.extend([
            Message::user("Read the page."),
            Message::from(call),
            Message::tool_result(id, name, "A page."),
            Message::assistant("x".repeat(10_000)),
        ]);
        let mut context = Context::default();
        context.record([(messages, Usage::default())]);
        context.fit(&script.model, &Message::user("Go on.")).await;
        assert_eq!(context.messages().len(), 4);
        assert_eq!(*context.messages()[0], Message::user("Read the page."));
    }

    #[tokio::test]
    async fn a_model_that_refused_gets_a_shorter_conversation() {
        let script = scripted(Some(&FUNCTION_TAGS), 400_000, vec![Ok("The story so far.")]);
        let mut context = Context::default();
        context.record([(turns(4, "Page."), usage(10))]);
        context.compact(&script.model).await.unwrap();
        assert!(context.messages().len() < 8);
    }

    #[test]
    fn a_small_window_caps_the_defaults() {
        let window = |tokens| {
            let vendor = rig_core::providers::registry::ProviderId::declare("test").unwrap();
            ModelSpec::new(vendor, "test").with_context_window(tokens)
        };
        let small = compaction(&window(4000));
        assert_eq!(small.reserve_tokens, 1000);
        assert_eq!(small.keep_recent_tokens, 1000);
        let large = compaction(&window(1_000_000));
        assert_eq!(large.reserve_tokens, 16_384);
    }
}
