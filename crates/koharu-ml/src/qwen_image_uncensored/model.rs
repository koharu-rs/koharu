//! Native Qwen-Image 2.1 Uncensored model assembly.
//!
//! Component mapping follows stable-diffusion.cpp at:
//! https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15/docs/models/qwen_image_2.1.md
//! which builds the Qwen3-VL 8B text encoder, with its vision projector for
//! condition images, Qwen-Image 2.1's own VAE, and the denoiser in:
//! https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15/src/model/integrations/qwen_image.cpp
//! The fine-tune's GGUF keeps diffusers' tensor names and its unfused
//! `img_mlp.gate_layer` and `img_mlp.proj`, which sd.cpp loads as they are.

use std::path::PathBuf;

use anyhow::{Context as _, Result};
use image::{DynamicImage, RgbaImage};
use koharu_diffusion::{Canceller, Context, ContextParams, ImageParams};

#[derive(Debug)]
pub(super) struct ModelPaths {
    pub(super) transformer: PathBuf,
    /// The few-step LoRA every generation runs with.
    pub(super) turbo: PathBuf,
    pub(super) text_encoder: PathBuf,
    pub(super) vision: PathBuf,
    pub(super) vae: PathBuf,
}

#[derive(Debug)]
pub(super) struct Model {
    context: Context,
    turbo: PathBuf,
}

impl Model {
    /// The model on `device`.
    pub(super) fn new(device: &crate::Device, paths: &ModelPaths) -> Result<Self> {
        let params = ContextParams::new(&paths.transformer)
            .llm(&paths.text_encoder)
            .llm_vision(&paths.vision)
            .vae(&paths.vae)
            .device(&device.name)
            .mmap(true)
            // As Qwen-Image 2.1 Turbo's denoiser runs; the LoRA runs beside
            // the requantized weights.
            .int8(true);
        let context = Context::load(&params)
            .context("failed to load Qwen-Image 2.1 Uncensored components")?;
        Ok(Self {
            context,
            turbo: paths.turbo.clone(),
        })
    }

    /// Stops a generation under way.
    pub(super) fn canceller(&self) -> Canceller {
        self.context.canceller()
    }

    /// Qwen-Image 2.1 decodes four channels, so its images carry alpha.
    pub(super) fn forward(&self, params: ImageParams) -> Result<Vec<RgbaImage>> {
        // 512-pixel tiles keep the VAE within 1.2 GB on a megapixel, as
        // Qwen-Image 2.1 Turbo's do. The Turbo LoRA at strength 1, as the
        // model card loads it.
        let images = self
            .context
            .generate(&params.vae_tile(512).lora(&self.turbo, 1.0))
            .context("Qwen-Image 2.1 Uncensored inference failed")?;
        Ok(images.into_iter().map(DynamicImage::into_rgba8).collect())
    }
}
