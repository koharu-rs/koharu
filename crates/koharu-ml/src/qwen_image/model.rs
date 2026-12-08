//! Native Qwen-Image 2.1 Turbo model assembly.
//!
//! Component mapping follows stable-diffusion.cpp at:
//! https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15/docs/models/qwen_image_2.1.md
//! which builds the Qwen3-VL 8B text encoder, with its vision projector for
//! condition images, Qwen-Image 2.1's own VAE, and the denoiser in:
//! https://github.com/leejet/stable-diffusion.cpp/blob/532d2c15/src/model/integrations/qwen_image.cpp

use std::path::PathBuf;

use anyhow::{Context as _, Result};
use image::{DynamicImage, RgbaImage};
use koharu_diffusion::{Canceller, Context, ContextParams, ImageParams};
use koharu_runtime::Backend;

#[derive(Debug)]
pub(super) struct ModelPaths {
    pub(super) transformer: PathBuf,
    pub(super) text_encoder: PathBuf,
    pub(super) vision: PathBuf,
    pub(super) vae: PathBuf,
}

#[derive(Debug)]
pub(super) struct Model(Context);

impl Model {
    /// The model on `device`.
    pub(super) fn new(device: &crate::Device, paths: &ModelPaths) -> Result<Self> {
        let mut params = ContextParams::new(&paths.transformer)
            .llm(&paths.text_encoder)
            .llm_vision(&paths.vision)
            .vae(&paths.vae)
            .device(&device.name)
            .mmap(true)
            // On an RTX 5090, a megapixel output sampled 1.5 times as fast
            // (3.5 s to 2.4 s), within a level of the stored weights' image
            // at the same seed (PSNR 47 to 52 dB). The text encoder in INT8
            // saved under 30 ms more, so it runs as stored.
            .int8(true);
        // As for FLUX.3, sd.cpp keeps flash attention on Metal only if it is
        // 5% faster on two small shapes it times as the model loads. On an M2
        // Max a 1024x1024 window, which with its reference and the prompt
        // makes 8,233 tokens, took 185.8 s with it rather than 233.4 s and
        // peaked at 5.8 GB rather than 10.3 GB, near the image without it
        // (PSNR 47 to 56 dB from 512x512 to 1024x1024). Windows of 512x512
        // and 768x768 took 5% and 12% less with it. It goes with FLUX.3's,
        // once Koharu's pinned sd.cpp has leejet/stable-diffusion.cpp#2550.
        if device.backend == Backend::Metal {
            params = params.flash_attention(true);
        }
        let context =
            Context::load(&params).context("failed to load Qwen-Image 2.1 Turbo components")?;
        Ok(Self(context))
    }

    /// Stops a generation under way.
    pub(super) fn canceller(&self) -> Canceller {
        self.0.canceller()
    }

    /// Qwen-Image 2.1 decodes four channels, so its images carry alpha.
    pub(super) fn forward(&self, params: ImageParams) -> Result<Vec<RgbaImage>> {
        // No step cache: on a megapixel edit EasyCache saved a tenth of the
        // time, and in a sound effect it replaced, blurred letters.
        //
        // 512-pixel tiles keep the VAE within 1.2 GB on a megapixel, which an
        // 8 GB GPU beside the other models can spare.
        let images = self
            .0
            .generate(&params.vae_tile(512))
            .context("Qwen-Image 2.1 Turbo inference failed")?;
        Ok(images.into_iter().map(DynamicImage::into_rgba8).collect())
    }
}
