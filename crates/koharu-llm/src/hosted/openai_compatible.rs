//! A server that speaks OpenAI's format at the base URL the user gives, such
//! as a relay or a server they run, as Zed's OpenAI-compatible provider
//! reaches one: rig's OpenAI client on Chat Completions, which such servers
//! speak far more widely than OpenAI's Responses.

use anyhow::{Context as _, Result};
use rig_core::{
    catalog::{ModelFacts, ModelSpec},
    driver::DynModel,
    operation::Completion,
    providers::{
        openai::{OpenAI, OpenAIConfig},
        registry::ProviderId,
    },
};

use super::{Http, key, unlisted, untimed};

pub(crate) const PROVIDER_NAME: &str = "openai-compatible";

/// The server at `base_url`, which ends where OpenAI's `/v1` does, such as
/// `https://example.com/v1`, with the key stored for it if any.
async fn client(base_url: String) -> Result<OpenAI> {
    let key = key(PROVIDER_NAME).await?.unwrap_or_default();
    Ok(OpenAIConfig::new(key)
        .with_base_url(base_url)
        .connect(Http::default()))
}

/// Model `id` on the server, within the context window the user gives it, or
/// else the one the server's `/models` gives it, if any.
pub(super) async fn connect(
    id: &str,
    base_url: Option<String>,
    context_window: Option<u32>,
) -> Result<DynModel<Completion>> {
    let base_url = base_url.context("the OpenAI-compatible server has no base URL")?;
    let client = client(base_url).await?;
    let context_window = match context_window {
        Some(tokens) => Some(tokens),
        // A server whose list fails can still answer; its window stays unknown.
        None => match client.list_models().await {
            Ok(listed) => listed
                .into_iter()
                .find(|model| model.id == id)
                .and_then(|model| model.context_length),
            Err(error) => {
                tracing::warn!("couldn't list the OpenAI-compatible server's models: {error:#}");
                None
            }
        },
    };
    let mut model = client.chat(id);
    let vendor = ProviderId::declare(PROVIDER_NAME)?;
    model.wire = model
        .wire
        .with_facts(ModelFacts::new(spec(vendor, id, context_window)));
    Ok(untimed(model))
}

/// The server's `/models` list, or none while it has no base URL. The list
/// says little of what a model can do, so each is offered with its limits
/// unknown but its context window: the one the user gives the server, or
/// else the one the list gives it, if any.
pub(super) async fn models(
    base_url: Option<String>,
    context_window: Option<u32>,
) -> Result<Vec<ModelSpec>> {
    let Some(base_url) = base_url else {
        return Ok(Vec::new());
    };
    let vendor = ProviderId::declare(PROVIDER_NAME)?;
    Ok(client(base_url)
        .await?
        .list_models()
        .await?
        .into_iter()
        .map(|model| {
            let name = model.name.clone().unwrap_or_else(|| model.id.clone());
            spec(vendor, &model.id, context_window.or(model.context_length)).with_display_name(name)
        })
        .collect())
}

/// A model the server runs, within `context_window`.
fn spec(vendor: ProviderId, id: &str, context_window: Option<u32>) -> ModelSpec {
    let spec = unlisted(vendor, id);
    match context_window {
        Some(tokens) => spec.with_context_window(tokens),
        None => spec,
    }
}
