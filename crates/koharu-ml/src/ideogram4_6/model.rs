//! Native Ideogram 4.6 dev model assembly.
//!
//! Component mapping follows stable-diffusion.cpp at:
//! https://github.com/leejet/stable-diffusion.cpp/blob/9e2415c/docs/models/ideogram4.md
//! which builds the Qwen3-VL 8B text encoder, the FLUX.2 autoencoder with
//! 4.6's latent statistics, and the denoiser in:
//! https://github.com/leejet/stable-diffusion.cpp/blob/9e2415c/src/model/integrations/ideogram4.cpp

use std::path::PathBuf;

use anyhow::{Context as _, Result};
use image::{DynamicImage, RgbImage};
use koharu_diffusion::{Canceller, Context, ContextParams, ImageParams};

#[derive(Debug)]
pub(super) struct ModelPaths {
    pub(super) transformer: PathBuf,
    pub(super) text_encoder: PathBuf,
    pub(super) vae: PathBuf,
}

#[derive(Debug)]
pub(super) struct Model(Context);

impl Model {
    /// The model on `device`.
    pub(super) fn new(device: &crate::Device, paths: &ModelPaths) -> Result<Self> {
        // No `vae_format`: naming the VAE FLUX.2's would make sd.cpp normalize
        // its latents with FLUX.2's statistics rather than 4.6's, which it
        // keys on the denoiser's version.
        let params = ContextParams::new(&paths.transformer)
            .llm(&paths.text_encoder)
            .vae(&paths.vae)
            .device(&device.name)
            .mmap(true)
            // As FLUX.3 Klein and Qwen-Image 2.1 Turbo run: sd.cpp builds all
            // of 4.6's denoiser's projections from the `Linear` its INT8 path
            // requantizes.
            .int8(true);
        let context =
            Context::load(&params).context("failed to load Ideogram 4.6 dev components")?;
        Ok(Self(context))
    }

    /// Stops a generation under way.
    pub(super) fn canceller(&self) -> Canceller {
        self.0.canceller()
    }

    pub(super) fn forward(&self, params: ImageParams) -> Result<RgbImage> {
        // No step cache, as Ideogram's pipeline runs every step.
        //
        // 512-pixel tiles, as FLUX.3 Klein takes the same FLUX.2 encoder:
        // whole, its megapixel took 1.5 GB to encode.
        let images = self
            .0
            .generate(&params.vae_tile(512))
            .context("Ideogram 4.6 dev inference failed")?;
        images
            .into_iter()
            .next()
            .map(DynamicImage::into_rgb8)
            .context("Ideogram 4.6 dev returned no image")
    }
}
