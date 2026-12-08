//! Native FLUX.3 Image Klein model assembly.
//!
//! Component mapping follows stable-diffusion.cpp at:
//! https://github.com/leejet/stable-diffusion.cpp/blob/58bb3c1b1cd4749e94e39f537e9adfce295dcaee/docs/flux3.md
//! which builds the Qwen3-VL text encoder, the FLUX.2 autoencoder, and the
//! flow-map denoiser in:
//! https://github.com/leejet/stable-diffusion.cpp/blob/58bb3c1b1cd4749e94e39f537e9adfce295dcaee/src/model/integrations/flux3.cpp

use std::path::PathBuf;

use anyhow::{Context as _, Result};
use image::{DynamicImage, RgbImage};
use koharu_diffusion::{Canceller, Context, ContextParams, ImageParams, VaeFormat};
use koharu_runtime::Backend;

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
        let mut params = ContextParams::new(&paths.transformer)
            .llm(&paths.text_encoder)
            .vae(&paths.vae)
            .vae_format(VaeFormat::Flux2)
            .device(&device.name)
            .mmap(true)
            // On an RTX 5090, a 906x768 window sampled 1.5 times as fast
            // (5.2 s to 3.4 s) in no more memory, within a level of the
            // stored weights' image at the same seed (PSNR 41 to 49 dB).
            .int8(true);
        // sd.cpp keeps flash attention on Metal only if it is 5% faster on
        // two small shapes it times as the model loads. On an M2 Max the two
        // are that close, so 8 of 12 loads ran plain attention. A 1024x1024
        // window and its reference make 8,272 tokens, where a step sampled
        // 1.4 times as fast with flash attention (31.0 s to 22.7 s), within
        // two levels of the image without it. Windows of 256 to 768 took 3%
        // to 13% less a step with it. leejet/stable-diffusion.cpp#2550 turns
        // it on in sd.cpp's own pick on Metal; once Koharu's pinned sd.cpp
        // has it, this goes.
        if device.backend == Backend::Metal {
            params = params.flash_attention(true);
        }
        let context =
            Context::load(&params).context("failed to load FLUX.3 Image Klein components")?;
        Ok(Self(context))
    }

    /// Stops a generation under way.
    pub(super) fn canceller(&self) -> Canceller {
        self.0.canceller()
    }

    pub(super) fn forward(&self, params: ImageParams) -> Result<Vec<RgbImage>> {
        // No step cache, as Black Forest Labs and ComfyUI's templates run it:
        // EasyCache removed lettering as cleanly, 1.7 times as fast, but
        // smeared one of seven words a fill lettered.
        //
        // Whole, a megapixel takes 1.5 GB to encode and 2.1 GB to decode,
        // more than an 8 GB GPU has free beside the other models; 512-pixel
        // tiles take a quarter, for fills within a level of whole ones.
        let images = self
            .0
            .generate(&params.vae_tile(512))
            .context("FLUX.3 Image Klein inference failed")?;
        Ok(images.into_iter().map(DynamicImage::into_rgb8).collect())
    }
}
