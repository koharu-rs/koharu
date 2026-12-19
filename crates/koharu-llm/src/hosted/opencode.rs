//! OpenCode Zen and Go reasoning option mapping.
//!
//! rig treats both gateways with its default gateway policy, refusing every
//! typed option including `reasoning` across Chat Completions, Responses and
//! Messages. OpenCode forwards each format's standard reasoning parameters to
//! the serving endpoint (`reasoning_effort`, `reasoning.effort`, or Anthropic
//! `thinking` / `output_config.effort`), bounded by each model's catalog row.
#![expect(clippy::result_large_err, reason = "rig's encode error is rig's")]

use rig_core::{
    catalog::ModelSpec,
    completion::{
        CompletionRequest, OnUnsupported, Reasoning,
        options::{Mapping, OptionFields, OptionMap, OptionPolicy},
    },
    error::EncodeError,
    providers::{
        anthropic::wire::Messages,
        openai::{
            responses_api::wire::Responses as OpenAiResponses,
            wire::{Chat, OPENCODE, OPENCODE_GO},
        },
    },
    wire::{Descriptor, Mode, Wire},
};
use serde_json::{Value, json};

const UNSUPPORTED_CHAT: &str =
    "no option mapping is known for this gateway; send it through `additional_params`";
const UNSUPPORTED_MESSAGES: &str = "no option mapping is known for this Messages-format provider";

/// Whether `vendor` is OpenCode Zen or OpenCode Go.
pub(super) fn owns(vendor: &str) -> bool {
    vendor == OPENCODE.name || vendor == OPENCODE_GO.name
}

/// Chat Completions option policy for OpenCode Zen and Go: maps `reasoning`
/// to `reasoning_effort` per the model's catalog row, leaves `cache_key` to
/// the `x-opencode-session` header, and keeps rig's gateway refusal for the
/// remaining typed options.
pub(super) static CHAT_OPTIONS: OptionPolicy<Chat> = OptionPolicy(|chat, request, fields| {
    let model = effective_model(request, &chat.model);
    let spec = chat.facts.for_model(chat.provider.dialect.name, model);
    option_map(
        fields,
        Mapping::of(fields.reasoning, |reasoning| {
            effort_reasoning(
                spec,
                reasoning,
                |level| json!({"reasoning_effort": level}),
                "Chat Completions takes an effort level, not a budget",
            )
        }),
        UNSUPPORTED_CHAT,
    )
});

/// Messages-format option policy for OpenCode Zen and Go: maps `reasoning` to
/// Anthropic's `thinking` / `output_config.effort`, leaves `cache_key` to the
/// `x-opencode-session` header, and keeps rig's gateway refusal for the rest.
pub(super) static MESSAGES_OPTIONS: OptionPolicy<Messages> =
    OptionPolicy(|wire, request, fields| {
        let model = effective_model(request, &wire.model);
        let spec = wire.facts.for_model(wire.provider.dialect.name, model);
        let max_tokens = request
            .max_tokens
            .or_else(|| wire.provider.dialect.default_max_tokens(&wire.facts, model));
        option_map(
            fields,
            Mapping::of(fields.reasoning, |reasoning| {
                messages_reasoning(spec, reasoning, max_tokens)
            }),
            UNSUPPORTED_MESSAGES,
        )
    });

/// OpenCode's Responses wire: rig's `Responses` matches only its built-in
/// dialect names in `responses_options`, so this maps `options.reasoning` into
/// `additional_params` before encoding on the inner wire.
#[derive(Clone, Debug)]
pub(super) struct Responses(pub(super) OpenAiResponses);

impl Wire for Responses {
    type Op = <OpenAiResponses as Wire>::Op;
    type Payload = <OpenAiResponses as Wire>::Payload;
    type Frame = <OpenAiResponses as Wire>::Frame;
    type Event = <OpenAiResponses as Wire>::Event;
    type Decoder = <OpenAiResponses as Wire>::Decoder;
    type Reassembler = <OpenAiResponses as Wire>::Reassembler;

    fn describe(&self) -> Descriptor<'_> {
        self.0.describe()
    }

    fn encode(
        &self,
        mut request: CompletionRequest,
        mode: Mode,
    ) -> Result<Self::Payload, EncodeError> {
        if let Some(reasoning) = request.options.reasoning.take() {
            let model = effective_model(&request, &self.0.model);
            let vendor = self.0.provider.dialect.name;
            let spec = self.0.facts.for_model(vendor, model);
            match effort_reasoning(
                spec,
                &reasoning,
                |level| json!({"reasoning": {"effort": level}}),
                "Responses takes an effort level, not a budget",
            ) {
                Mapping::Send(mut patch) => {
                    if let Some(existing) = request.additional_params.take() {
                        merge(&mut patch, existing);
                    }
                    request.additional_params = Some(patch);
                }
                Mapping::Omit(reason) => {
                    tracing::debug!(vendor, model, reason, "omitting reasoning option");
                }
                Mapping::Unsupported(reason) => match request.options.on_unsupported {
                    Some(OnUnsupported::Ignore) => {
                        tracing::warn!(vendor, model, reason, "ignoring unsupported reasoning");
                    }
                    _ => {
                        return Err(EncodeError::request(format!(
                            "`reasoning` is not supported by {vendor} model `{model}`: {reason}"
                        )));
                    }
                },
                _ => {}
            }
        }
        self.0.encode(request, mode)
    }

    fn decoder(&self) -> Self::Decoder {
        self.0.decoder()
    }

    fn reassembler(&self) -> Self::Reassembler {
        self.0.reassembler()
    }

    fn with_model(&self, model: &str) -> Option<Self> {
        self.0.with_model(model).map(Self)
    }
}

fn effective_model<'a>(request: &'a CompletionRequest, default: &'a str) -> &'a str {
    request
        .model
        .as_deref()
        .filter(|model| !model.is_empty())
        .unwrap_or(default)
}

fn refuse<T>(set: Option<T>, unsupported: &str) -> Mapping {
    Mapping::of(set, |_| Mapping::unsupported(unsupported))
}

fn option_map(fields: OptionFields<'_>, reasoning: Mapping, unsupported: &str) -> OptionMap {
    OptionMap {
        reasoning,
        cache: refuse(fields.cache, unsupported),
        cache_mode: refuse(fields.cache_mode, unsupported),
        service_tier: refuse(fields.service_tier, unsupported),
        verbosity: refuse(fields.verbosity, unsupported),
        parallel_tool_calls: refuse(fields.parallel_tool_calls, unsupported),
        top_p: refuse(fields.top_p, unsupported),
        seed: refuse(fields.seed, unsupported),
        stop: Mapping::of_stop(fields.stop, |_| Mapping::unsupported(unsupported)),
        cache_key: Mapping::unrouted(fields.cache_key),
    }
}

fn effort_reasoning(
    spec: Option<&ModelSpec>,
    reasoning: &Reasoning,
    payload: impl FnOnce(&str) -> Value,
    budget_refusal: &str,
) -> Mapping {
    if spec.is_some_and(|spec| !spec.reasoning.supported()) {
        return Mapping::does_not_reason(reasoning);
    }
    if let Some(reason) = spec.and_then(|spec| spec.reasoning.refusal(reasoning)) {
        return Mapping::unsupported(reason);
    }
    match reasoning {
        Reasoning::Off => Mapping::Send(payload("none")),
        Reasoning::Effort(effort) => Mapping::Send(payload(effort.as_str())),
        _ => Mapping::unsupported(budget_refusal),
    }
}

fn messages_reasoning(
    spec: Option<&ModelSpec>,
    reasoning: &Reasoning,
    max_tokens: Option<u64>,
) -> Mapping {
    if spec.is_some_and(|spec| !spec.reasoning.supported()) {
        return Mapping::does_not_reason(reasoning);
    }
    if let Some(reason) = spec.and_then(|spec| spec.reasoning.refusal(reasoning)) {
        return Mapping::unsupported(reason);
    }
    match reasoning {
        Reasoning::Off => {
            let off = spec
                .and_then(|spec| spec.compat.thinking_off.as_deref())
                .unwrap_or("disabled");
            Mapping::Send(json!({"thinking": {"type": off}}))
        }
        Reasoning::Effort(effort) => match spec {
            // Claude Opus 4.5 takes `output_config.effort` without adaptive thinking.
            Some(spec) if spec.id == "claude-opus-4-5" => {
                Mapping::Send(json!({"output_config": {"effort": effort.as_str()}}))
            }
            _ => Mapping::Send(json!({
                "thinking": {"type": "adaptive"},
                "output_config": {"effort": effort.as_str()},
            })),
        },
        Reasoning::Budget { tokens } => {
            if *tokens < 1024 {
                Mapping::unsupported("a thinking budget must be at least 1024 tokens")
            } else if max_tokens.is_some_and(|cap| u64::from(*tokens) >= cap) {
                Mapping::unsupported("a thinking budget must be below `max_tokens`")
            } else {
                Mapping::Send(json!({
                    "thinking": {"type": "enabled", "budget_tokens": tokens},
                }))
            }
        }
        _ => Mapping::unsupported("unsupported reasoning option"),
    }
}

/// Deep-merges `overlay` into `base`, matching rig's `additional_params`
/// precedence over mapped options.
fn merge(base: &mut Value, overlay: Value) {
    match (base, overlay) {
        (Value::Object(base), Value::Object(overlay)) => {
            for (key, value) in overlay {
                match base.get_mut(&key) {
                    Some(existing) => merge(existing, value),
                    None => {
                        base.insert(key, value);
                    }
                }
            }
        }
        (base, overlay) => *base = overlay,
    }
}

#[cfg(test)]
mod tests {
    use rig_core::{
        catalog::{Catalog, ModelFacts},
        completion::{Effort, GenerationOptions},
        http_client::DynHttpClient,
        providers::{
            openai::wire::OpenAiWire,
            registry::{ProviderConfig, ProviderId},
        },
        wire::{Body, Encoded, Mode, Wire},
    };

    use super::*;
    use crate::hosted::{Http, config, spec};

    fn body(encoded: Encoded) -> Value {
        let Body::Bytes(bytes) = encoded.request.body() else {
            panic!("expected a JSON body");
        };
        serde_json::from_slice(bytes).unwrap()
    }

    fn encode_opencode(
        vendor: &str,
        id: &str,
        request: CompletionRequest,
    ) -> Result<Encoded, EncodeError> {
        let filed = ProviderId::catalog(vendor).unwrap();
        let spec = spec(filed, id);
        let facts = ModelFacts::new(spec.clone()).with_catalog(Catalog::builtin());
        let http = DynHttpClient::new(Http::default());
        match config(spec.provider, "sk-test".to_owned(), None).unwrap() {
            ProviderConfig::OpenAi(mut cfg) => {
                assert!(owns(cfg.dialect.name));
                cfg.dialect.quirks.option_policy = &CHAT_OPTIONS;
                let wire = cfg.connect(http).completion(id).wire.with_facts(facts);
                match wire {
                    OpenAiWire::Responses(wire) => {
                        Responses(wire.with_store(false)).encode(request, Mode::Unary)
                    }
                    chat => chat.encode(request, Mode::Unary),
                }
            }
            ProviderConfig::Anthropic(mut cfg) => {
                assert!(owns(cfg.dialect.name));
                cfg.dialect = cfg.dialect.with_option_policy(&MESSAGES_OPTIONS);
                let wire = cfg.connect(http).completion(id).wire.with_facts(facts);
                wire.encode(request, Mode::Unary)
            }
            ProviderConfig::Gemini(_) => panic!("unexpected Gemini route for OpenCode"),
        }
    }

    fn request_with(reasoning: Reasoning) -> CompletionRequest {
        CompletionRequest::new("hi").options(GenerationOptions::default().reasoning(reasoning))
    }

    #[test]
    fn chat_maps_effort_and_enforces_catalog_levels() {
        let encoded = encode_opencode(
            OPENCODE_GO.name,
            "deepseek-v4.1-flash",
            request_with(Reasoning::Effort(Effort::High)),
        )
        .unwrap();
        assert_eq!(body(encoded)["reasoning_effort"], "high");

        let off =
            encode_opencode(OPENCODE_GO.name, "hy4-flash", request_with(Reasoning::Off)).unwrap();
        assert_eq!(body(off)["reasoning_effort"], "none");

        // `deepseek-v4.1-flash` on opencode-go lists only low, high, max (no medium or off).
        let err = encode_opencode(
            OPENCODE_GO.name,
            "deepseek-v4.1-flash",
            request_with(Reasoning::Effort(Effort::Medium)),
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("medium"), "{err}");

        let err = encode_opencode(
            OPENCODE_GO.name,
            "deepseek-v4.1-flash",
            request_with(Reasoning::Off),
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("turned off"), "{err}");
    }

    #[test]
    fn responses_maps_effort_and_preserves_additional_params() {
        let request = request_with(Reasoning::Effort(Effort::High))
            .additional_params(json!({"metadata": {"tag": "test"}}));
        let encoded = encode_opencode(OPENCODE_GO.name, "muse-ember-1.1-free", request).unwrap();
        let json = body(encoded);
        assert_eq!(json.pointer("/reasoning/effort"), Some(&json!("high")));
        assert_eq!(json.pointer("/metadata/tag"), Some(&json!("test")));
        assert_eq!(json["store"], json!(false));

        let off =
            encode_opencode(OPENCODE_GO.name, "gpt-6-luna", request_with(Reasoning::Off)).unwrap();
        assert_eq!(body(off).pointer("/reasoning/effort"), Some(&json!("none")));
    }

    #[test]
    fn messages_maps_effort_and_off() {
        let high = encode_opencode(
            OPENCODE_GO.name,
            "claude-haiku-5-5",
            request_with(Reasoning::Effort(Effort::High)),
        )
        .unwrap();
        let json = body(high);
        assert_eq!(json.pointer("/thinking/type"), Some(&json!("adaptive")));
        assert_eq!(json.pointer("/output_config/effort"), Some(&json!("high")));

        let off = encode_opencode(
            OPENCODE_GO.name,
            "claude-haiku-5-5",
            request_with(Reasoning::Off),
        )
        .unwrap();
        assert_eq!(
            body(off).pointer("/thinking/type"),
            Some(&json!("disabled"))
        );

        let non_reasoning = encode_opencode(
            OPENCODE.name,
            "claude-3-5-haiku",
            request_with(Reasoning::Off),
        )
        .unwrap();
        assert!(body(non_reasoning).get("thinking").is_none());
    }
}
