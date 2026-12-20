//! Image models, which draw an image again as a prompt asks. Each vendor with
//! one offers one, named beside its chat models: rig reaches Gemini's, OpenAI's
//! is reached here at its edits endpoint, which rig has no wire for, with an
//! API key or a ChatGPT plan, and Antigravity's is a tool of its agent.

use anyhow::{Context as _, Result, bail};
use base64::{Engine as _, prelude::BASE64_STANDARD};
use http::{
    Request,
    header::{AUTHORIZATION, CONTENT_TYPE},
};
use rig_core::{
    catalog::ModelSpec,
    completion::message::{DocumentSourceKind, Image, ImageMediaType},
    http_client::{HttpClientExt as _, RequestBody, read_all, reject_non_success},
    image_generation::ImageGenerationRequestBuilder,
    providers::{
        gemini::{self, GeminiConfig, ImageSize, image_generation::ImageOptions},
        openai::{self, image_generation::GPT_IMAGE_2, wire::OpenAIConfig},
        registry::{ProviderConfig, ProviderId},
    },
};
use serde_json::{Value, json};

use super::{Http, access, antigravity, catalog_id, chatgpt, config};

/// Nano Banana 3, which rig doesn't name yet:
/// <https://aistudio.google.com/docs/models/gemini-nano-banana-3>
const GEMINI_NANO_BANANA_3: &str = "gemini-nano-banana-3";

/// The id and name of the model `vendor` draws with.
fn model(vendor: &str) -> Option<(&'static str, &'static str)> {
    match vendor {
        openai::PROVIDER_NAME | chatgpt::PROVIDER_NAME => Some((GPT_IMAGE_2, "GPT Image 2")),
        gemini::PROVIDER_NAME => Some((GEMINI_NANO_BANANA_3, "Nano Banana 3")),
        // Its program chooses the model behind the tool.
        antigravity::PROVIDER_NAME => Some((antigravity::DRAW, "Antigravity")),
        _ => None,
    }
}

/// The model `vendor` draws with, if it has one.
pub(super) fn spec(vendor: &str) -> Result<Option<ModelSpec>> {
    let Some((id, name)) = model(vendor) else {
        return Ok(None);
    };
    let mut spec = ModelSpec::new(ProviderId::declare(vendor)?, id).with_display_name(name);
    spec.input.image = true;
    Ok(Some(spec))
}

/// Whether `vendor` draws with its model `id`.
pub(crate) fn draws(vendor: &str, id: &str) -> bool {
    model(vendor).is_some_and(|(model, _)| model == id)
}

/// The image `png` as the model `reference` names draws it again for `prompt`,
/// encoded in the format and at the size the model chose.
pub async fn generate_image(reference: &str, png: Vec<u8>, prompt: &str) -> Result<Vec<u8>> {
    let (vendor, id) = reference
        .split_once('/')
        .filter(|(vendor, id)| draws(vendor, id))
        .with_context(|| format!("`{reference}` names no image model"))?;
    if vendor == antigravity::PROVIDER_NAME {
        return antigravity::draw(&png, prompt).await;
    }
    let filed = catalog_id(vendor)?;
    let (key, http, base_url) = access(vendor, filed)
        .await?
        .with_context(|| format!("{vendor} has no API key or sign-in"))?;
    match config(filed, key.clone(), base_url)? {
        ProviderConfig::Gemini(config) => gemini(config, http, id, png, prompt).await,
        ProviderConfig::OpenAi(config) => openai(&config, &key, http, id, &png, prompt).await,
        ProviderConfig::Anthropic(_) => bail!("{vendor} has no image model"),
    }
}

async fn gemini(
    config: GeminiConfig,
    http: Http,
    id: &str,
    png: Vec<u8>,
    prompt: &str,
) -> Result<Vec<u8>> {
    let request = ImageGenerationRequestBuilder::new(prompt)
        // Without a size, the drawing keeps the shape of the image it's of.
        .width(0)
        .height(0)
        .image(Image {
            data: DocumentSourceKind::Raw(png),
            media_type: Some(ImageMediaType::PNG),
            ..Image::default()
        })
        .additional_params(ImageOptions::new().image_size(ImageSize::TwoK).params())
        .build();
    let model = config.connect(http).image_generation(id);
    Ok(model.call(request).await?.image)
}

/// The request Codex's image tool sends, which OpenAI's API takes too:
/// <https://github.com/openai/codex/blob/ad29dc197acc3e38c27f01969b6826214825e188/codex-rs/codex-api/src/endpoint/images.rs>
async fn openai(
    config: &OpenAIConfig,
    key: &str,
    http: Http,
    id: &str,
    png: &[u8],
    prompt: &str,
) -> Result<Vec<u8>> {
    let url = format!("data:image/png;base64,{}", BASE64_STANDARD.encode(png));
    let body = json!({
        "model": id,
        "prompt": prompt,
        "images": [{"image_url": url}],
        "quality": "high",
        "size": "auto",
        "background": "opaque",
    });
    let request = Request::post(format!("{}/images/edits", config.base_url))
        // A sign-in puts its own credential in the key's place.
        .header(AUTHORIZATION, format!("Bearer {key}"))
        .header(CONTENT_TYPE, "application/json")
        .body(RequestBody::Bytes(serde_json::to_vec(&body)?.into()))?;
    let reply = reject_non_success(http.send(request).await?).await?;
    let reply: Value = serde_json::from_slice(&read_all(reply.into_body()).await?)?;
    let image = reply["data"][0]["b64_json"]
        .as_str()
        .context("the reply has no image")?;
    Ok(BASE64_STANDARD.decode(image)?)
}
