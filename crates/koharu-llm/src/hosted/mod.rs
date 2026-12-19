//! Hosted models through rig's providers, on Koharu's HTTP client, and the
//! models each vendor lists, as rig's catalog describes them.

mod antigravity;
mod chatgpt;
mod copilot;
mod grok;
mod http;
mod lm_studio;
pub(crate) mod openai_compatible;
mod opencode;

use std::{collections::BTreeMap, num::NonZeroU32};

use anyhow::{Context, Result, bail};
use koharu_config::secrets;
use rig_core::{
    catalog::{Catalog, ModelFacts, ModelSpec, ReasoningSupport},
    driver::{DynModel, Model, Transport},
    error::BoxError,
    http_client::DynHttpClient,
    operation::Completion,
    providers::{
        anthropic,
        auth::TokenStore,
        cohere, deepseek, doubleword, gemini, groq, huggingface, minimax, mistral, moonshot,
        ollama,
        openai::{self, wire::OpenAiWire},
        openrouter,
        registry::{ProviderConfig, ProviderId},
        together, venice, xai, xiaomimimo, zai,
    },
    wasm_compat::WasmBoxedFuture,
    wire::Wire,
};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

pub(crate) use http::{Http, SignIn, reqwest};

/// The vendors Koharu lists models from, by rig's names.
pub const VENDORS: &[&str] = &[
    openai::PROVIDER_NAME,
    anthropic::PROVIDER_NAME,
    gemini::PROVIDER_NAME,
    xai::PROVIDER_NAME,
    deepseek::PROVIDER_NAME,
    minimax::PROVIDER_NAME,
    moonshot::PROVIDER_NAME,
    zai::PROVIDER_NAME,
    mistral::PROVIDER_NAME,
    xiaomimimo::PROVIDER_NAME,
    cohere::PROVIDER_NAME,
    openrouter::PROVIDER_NAME,
    // OpenCode Zen and Go, whose names rig's `opencode` module keeps to itself.
    openai::wire::OPENCODE.name,
    openai::wire::OPENCODE_GO.name,
    groq::PROVIDER_NAME,
    together::PROVIDER_NAME,
    huggingface::PROVIDER_NAME,
    venice::PROVIDER_NAME,
    doubleword::PROVIDER_NAME,
    chatgpt::PROVIDER_NAME,
    copilot::PROVIDER_NAME,
    grok::PROVIDER_NAME,
    antigravity::PROVIDER_NAME,
    ollama::PROVIDER_NAME,
    lm_studio::PROVIDER_NAME,
    openai_compatible::PROVIDER_NAME,
];

/// Whether `vendor` has its key or its sign-in, which Antigravity's program
/// keeps itself.
pub async fn connected(vendor: &str) -> Result<bool> {
    Ok(match vendor {
        antigravity::PROVIDER_NAME => antigravity::connected().await,
        _ => secrets::get(vendor).await?.is_some(),
    })
}

/// What a sign-in asks of the user: to sign in on a page, entering a code
/// there for a device code.
#[derive(Clone, Debug, Serialize, specta::Type)]
pub struct SignInPrompt {
    pub url: String,
    /// Whether the browser was opened on the page already.
    pub opened: bool,
    pub code: Option<String>,
}

/// Signs in to `vendor`, ChatGPT, GitHub Copilot, Grok or Antigravity, with
/// the user's plan in place of an API key, telling `prompt` what the user must
/// do. The sign-in is kept under the vendor's name, where a key would be;
/// Antigravity's program keeps its own.
pub async fn sign_in(
    vendor: &str,
    prompt: impl Fn(SignInPrompt) + Send + Sync + 'static,
) -> Result<()> {
    match vendor {
        chatgpt::PROVIDER_NAME => chatgpt::sign_in(prompt).await,
        copilot::PROVIDER_NAME => copilot::sign_in(prompt).await,
        grok::PROVIDER_NAME => grok::sign_in(prompt).await,
        antigravity::PROVIDER_NAME => antigravity::sign_in().await,
        _ => bail!("{vendor} takes an API key, not a sign-in"),
    }
}

/// Signs out of `vendor`, one [`sign_in`] signs in to: the vendor revokes
/// the sign-in where it can be asked to, and Koharu deletes it.
pub async fn sign_out(vendor: &str) -> Result<()> {
    match vendor {
        chatgpt::PROVIDER_NAME => chatgpt::sign_out().await,
        copilot::PROVIDER_NAME => copilot::sign_out().await,
        grok::PROVIDER_NAME => grok::sign_out().await,
        antigravity::PROVIDER_NAME => antigravity::sign_out().await,
        _ => bail!("{vendor} takes an API key, not a sign-in"),
    }
}

/// rig's sign-in record for a vendor, kept as a secret under the key rig
/// names, the vendor's own.
struct Secrets;

impl TokenStore for Secrets {
    fn load<'a>(&'a self, key: &'a str) -> WasmBoxedFuture<'a, Result<Option<String>, BoxError>> {
        Box::pin(async move {
            Ok(secrets::get(key)
                .await?
                .map(|record| record.expose_secret().to_owned()))
        })
    }

    fn save<'a>(
        &'a self,
        key: &'a str,
        record: &'a str,
    ) -> WasmBoxedFuture<'a, Result<(), BoxError>> {
        Box::pin(async move { Ok(secrets::set(key, SecretString::from(record)).await?) })
    }

    fn delete<'a>(&'a self, key: &'a str) -> WasmBoxedFuture<'a, Result<(), BoxError>> {
        Box::pin(async move { Ok(secrets::delete(key).await?) })
    }
}

/// `[providers]`: where a vendor's server is when it isn't where rig, or
/// Koharu for LM Studio, puts it, as Codex's `[model_providers.<id>]` holds a
/// `base_url`. Keyed by rig's vendor name.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
#[derive(specta::Type)]
pub struct Providers(pub BTreeMap<String, Endpoint>);

impl koharu_config::Section for Providers {
    const NAME: &'static str = "providers";
}

/// A vendor's server: where rig, or Koharu for LM Studio, puts it while
/// `base_url` is unset, as in an empty table.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, specta::Type)]
pub struct Endpoint {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<url::Url>,
    /// The context window, in tokens, an OpenAI-compatible server runs its
    /// models with: llama.cpp's server runs every model it serves with one
    /// `--ctx-size`, and Zed's OpenAI-compatible provider is told each model's
    /// `max_tokens`. A conversation keeps inside it; unset, inside the one the
    /// server's `/models` gives, and with neither, it grows until the server
    /// cuts it off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<NonZeroU32>,
}

/// The base URL `[providers]` sets for `vendor`, if it sets one.
fn base_url(vendor: &str) -> Result<Option<String>> {
    let providers: Providers = koharu_config::get()?;
    Ok(providers
        .0
        .get(vendor)
        .and_then(|endpoint| endpoint.base_url.as_ref())
        .map(|url| url.as_str().trim_end_matches('/').to_owned()))
}

/// The context window `[providers]` gives `vendor`'s server, if it gives one.
fn context_window(vendor: &str) -> Result<Option<u32>> {
    let providers: Providers = koharu_config::get()?;
    Ok(providers
        .0
        .get(vendor)
        .and_then(|endpoint| endpoint.context_window)
        .map(NonZeroU32::get))
}

/// The vendor's API key, stored under its rig name.
async fn key(vendor: &str) -> Result<Option<String>> {
    Ok(secrets::get(vendor)
        .await?
        .map(|key| key.expose_secret().to_owned()))
}

/// The id rig's catalog files `vendor`'s models under.
fn catalog_id(vendor: &str) -> Result<ProviderId> {
    ProviderId::catalog(vendor).with_context(|| format!("rig knows no vendor `{vendor}`"))
}

/// What rig reaches `vendor` with: the key it's configured with, the HTTP
/// client, which puts a sign-in's credential on each request, and the base
/// URL. None while the vendor needs a key or a sign-in and has none.
async fn access(vendor: &str, filed: ProviderId) -> Result<Option<(String, Http, Option<String>)>> {
    let base_url = base_url(vendor)?;
    Ok(match vendor {
        chatgpt::PROVIDER_NAME => chatgpt::http()
            .await?
            .map(|http| (String::new(), http, base_url)),
        // A business or enterprise plan has an API root of its own.
        copilot::PROVIDER_NAME => copilot::http()
            .await?
            .map(|(http, api_base)| (String::new(), http, base_url.or(api_base))),
        _ => {
            // Given a key, even an empty one, rig reads no environment
            // variable; an optional bearer then sends none.
            let key = key(vendor).await?;
            (key.is_some() || !filed.requires_credential())
                .then(|| (key.unwrap_or_default(), Http::default(), base_url))
        }
    })
}

pub(crate) async fn connect(vendor: &str, id: &str) -> Result<DynModel<Completion>> {
    match vendor {
        grok::PROVIDER_NAME => return grok::connect(id, base_url(vendor)?).await,
        antigravity::PROVIDER_NAME => return antigravity::connect(id),
        lm_studio::PROVIDER_NAME => return lm_studio::connect(id, base_url(vendor)?).await,
        openai_compatible::PROVIDER_NAME => {
            return openai_compatible::connect(id, base_url(vendor)?, context_window(vendor)?)
                .await;
        }
        _ => {}
    }
    let filed = catalog_id(vendor)?;
    let (key, http, base_url) = access(vendor, filed)
        .await?
        .with_context(|| format!("{vendor} has no API key or sign-in"))?;
    // The model's catalog row names the family its vendor reaches it by,
    // which is the vendor's primary unless the row says otherwise: OpenCode's
    // gateways serve a model on Chat Completions, Responses or Messages.
    let spec = spec(filed, id);
    Ok(model(
        config(spec.provider, key, base_url)?,
        spec,
        DynHttpClient::new(http),
    ))
}

/// How rig reaches `filed`'s vendor, at `base_url` or its own.
fn config(filed: ProviderId, key: String, base_url: Option<String>) -> Result<ProviderConfig> {
    let config = filed
        .config(key)
        .with_context(|| format!("rig can't configure {}", filed.vendor()))?;
    Ok(match base_url {
        Some(base_url) => config.with_base_url(base_url),
        None => config,
    })
}

/// The model `spec` describes, as rig's catalog connects it, but that in the
/// Responses format its vendor is asked not to store replies, which OpenAI and
/// xAI otherwise do for 30 days.
fn model(config: ProviderConfig, spec: ModelSpec, http: DynHttpClient) -> DynModel<Completion> {
    let id = spec.id.clone();
    let facts = ModelFacts::new(spec).with_catalog(Catalog::builtin());
    match config {
        ProviderConfig::OpenAi(mut config) => {
            let is_opencode = opencode::owns(config.dialect.name);
            if is_opencode {
                config.dialect.quirks.option_policy = &opencode::CHAT_OPTIONS;
            }
            let mut model = config.connect(http).completion(id);
            match model.wire.with_facts(facts) {
                OpenAiWire::Responses(wire) if is_opencode => untimed(Model::new(
                    opencode::Responses(wire.with_store(false)),
                    model.transport,
                )),
                OpenAiWire::Responses(wire) => {
                    model.wire = OpenAiWire::Responses(wire.with_store(false));
                    untimed(model)
                }
                chat => {
                    model.wire = chat;
                    untimed(model)
                }
            }
        }
        ProviderConfig::Anthropic(mut config) => {
            if opencode::owns(config.dialect.name) {
                config.dialect = config
                    .dialect
                    .with_option_policy(&opencode::MESSAGES_OPTIONS);
            }
            let mut model = config.connect(http).completion(id);
            model.wire = model.wire.with_facts(facts);
            untimed(model)
        }
        ProviderConfig::Gemini(config) => {
            let mut model = config.connect(http).completion(id);
            model.wire = model.wire.with_facts(facts);
            untimed(model)
        }
    }
}

/// `model`, waiting for a reply until it ends or the user stops it. rig fails a
/// streamed one that says nothing for five minutes, which a server can take to
/// load a model, read a long prompt, or think.
fn untimed<W: Wire, T: Transport<W>>(model: Model<W, T>) -> DynModel<W::Op> {
    model.with_idle_timeout(None).erase()
}

/// What the catalog says of `id`, or nothing certain of a model newer than it.
fn spec(vendor: ProviderId, id: &str) -> ModelSpec {
    match Catalog::builtin().get(vendor, id) {
        Some(found) => {
            // The catalog also answers for dated ids, which go out as asked.
            let mut spec = found.spec.clone();
            spec.id = id.to_owned();
            spec
        }
        None => unlisted(vendor, id),
    }
}

/// A model rig's catalog doesn't know: rig refuses nothing it might do, such
/// as calling tools or reading an image, which its provider refuses itself if
/// it can't, and its limits are unknown.
fn unlisted(vendor: ProviderId, id: &str) -> ModelSpec {
    let mut spec = ModelSpec::new(vendor, id)
        .with_tools(true)
        .with_reasoning(ReasoningSupport::Unknown { default: None });
    spec.input.image = true;
    spec
}

/// Whether the model `spec` describes writes text Koharu reads: one the
/// catalog knows as neither calling tools nor keeping to a schema, such as an
/// embedding or image model, writes none.
fn writes_text(spec: &ModelSpec) -> bool {
    spec.tools || spec.structured_output
}

/// The models `vendor` lists, or none when it needs a key or a sign-in and
/// has none, as rig's catalog describes them.
pub(crate) async fn models(vendor: &str) -> Result<Vec<ModelSpec>> {
    match vendor {
        chatgpt::PROVIDER_NAME => return chatgpt::models(&reqwest()?).await,
        grok::PROVIDER_NAME => return grok::models(base_url(vendor)?).await,
        antigravity::PROVIDER_NAME => return antigravity::models().await,
        lm_studio::PROVIDER_NAME => return lm_studio::models(base_url(vendor)?).await,
        openai_compatible::PROVIDER_NAME => {
            return openai_compatible::models(base_url(vendor)?, context_window(vendor)?).await;
        }
        _ => {}
    }
    let filed = catalog_id(vendor)?;
    let Some((key, http, base_url)) = access(vendor, filed).await? else {
        return Ok(Vec::new());
    };
    let listed = match config(filed, key, base_url)? {
        ProviderConfig::OpenAi(config) => config.connect(http).list_models().await?,
        ProviderConfig::Anthropic(config) => config.connect(http).list_models().await?,
        ProviderConfig::Gemini(config) => config.connect(http).list_models().await?,
    };
    let catalog = Catalog::builtin();
    Ok(listed
        .into_iter()
        .map(|model| match catalog.get(filed, &model.id) {
            Some(found) => found.spec.clone(),
            None => {
                let name = model.name.clone().unwrap_or_else(|| model.id.clone());
                unlisted(filed, &model.id).with_display_name(name)
            }
        })
        .filter(writes_text)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every vendor rig configures connects in its OpenAI, Anthropic, or
    /// Gemini format, and a model the catalog doesn't list keeps its id.
    #[test]
    fn every_vendor_connects() {
        for vendor in VENDORS.iter().filter(|vendor| {
            ![
                antigravity::PROVIDER_NAME,
                grok::PROVIDER_NAME,
                lm_studio::PROVIDER_NAME,
                openai_compatible::PROVIDER_NAME,
            ]
            .contains(vendor)
        }) {
            let filed = catalog_id(vendor).unwrap();
            let model = model(
                config(filed, "key".to_owned(), None).unwrap(),
                spec(filed, "a-model-from-next-year"),
                DynHttpClient::new(Http::default()),
            );
            assert_eq!(model.spec().unwrap().id, "a-model-from-next-year");
        }
    }

    /// A model newer than rig's catalog, such as a new Gemini, isn't refused
    /// a page image before its provider has a say.
    #[test]
    fn a_model_the_catalog_does_not_list_may_read_images() {
        let vendor = catalog_id(gemini::PROVIDER_NAME).unwrap();
        assert!(spec(vendor, "a-model-from-next-year").input.image);
    }

    #[test]
    fn a_listed_model_keeps_what_the_catalog_says() {
        let vendor = catalog_id(openai::PROVIDER_NAME).unwrap();
        let listed = Catalog::builtin()
            .iter()
            .find(|spec| spec.provider.vendor() == vendor.vendor() && spec.context_window.is_some())
            .unwrap();
        assert_eq!(
            spec(vendor, &listed.id).context_window,
            listed.context_window
        );
    }

    #[test]
    fn a_model_the_catalog_does_not_list_refuses_nothing() {
        let vendor = catalog_id(openai::PROVIDER_NAME).unwrap();
        let spec = spec(vendor, "a-model-from-next-year");
        assert!(spec.tools && spec.reasoning.supported());
        assert_eq!(spec.context_window, None);
    }
}
