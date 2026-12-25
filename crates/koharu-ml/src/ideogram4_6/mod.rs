//! Ideogram 4.6 dev generation and editing.
//!
//! Follows Ideogram's `Ideogram4_6Pipeline.__call__` with its one sampler
//! preset, `V4_6_TURBO_12`: 12 Euler steps on the resolution-aware
//! logit-normal schedule, one transformer pass each, without guidance.
//! Reference images condition an edit; without them it generates from text.
//! https://github.com/ideogram-oss/ideogram4.6/blob/8d4685de27e2ba222dee8c757842c923f4cbb67d/src/ideogram4/pipeline_ideogram4_6.py
//! https://github.com/ideogram-oss/ideogram4.6/blob/8d4685de27e2ba222dee8c757842c923f4cbb67d/src/ideogram4/sampler_configs.py
//!
//! Divergences from `__call__`:
//! - No snapback, which restores the pixels an edit left alone from the first
//!   reference. Koharu's inpainting fits every edit model's drawing back to its
//!   window and keeps it under the mask itself.
//! - No caption verifier: stable-diffusion.cpp takes the prompt as written,
//!   natural language or a JSON caption.
//!
//! The magic prompt and Hive screening that `run_inference.py` adds around the
//! pipeline aren't run: both send the prompt and images to a service, and the
//! prompt goes to the model as written, as `--no-magic-prompt` sends it.

mod model;

use anyhow::{Context, Result, bail, ensure};
use fast_image_resize::{FilterType, ResizeAlg};
use image::{DynamicImage, RgbImage};
use koharu_diffusion::{Canceller, ImageParams, SampleMethod};
use koharu_runtime::Repository;

use self::model::{Model, ModelPaths};

/// leejet's GGUF of the transformer, converted by stable-diffusion.cpp.
const TRANSFORMER: Repository = Repository::model(
    "leejet/Ideogram-4.6-dev-GGUF",
    "b04f25e3dbe125cfbcd83d4eeea372eef9ebd70b",
);
/// Qwen's own GGUF of the Qwen3-VL 8B text encoder, which Qwen-Image loads
/// too. Ideogram reads only its text, so its vision projector stays out.
const TEXT_ENCODER: Repository = Repository::model(
    "Qwen/Qwen3-VL-8B-Instruct-GGUF",
    "f982a07559d4a2f6c8744d840bf6fccab30eea96",
);
/// The FLUX.2 autoencoder from FLUX.2 [klein] 4B, which isn't gated as
/// Ideogram's own copy is. stable-diffusion.cpp normalizes its latents with
/// 4.6's own statistics, not the file's.
const VAE: Repository = Repository::model(
    "black-forest-labs/FLUX.2-klein-4B",
    "e7b7dc27f91deacad38e78976d1f2b499d76a294",
);

/// `ae_scale_factor * patch_size`: the output's sides are multiples of it.
const OUTPUT_MULTIPLE: u32 = 16;
/// `ae_scale_factor * reference_patch_size`, a reference token's side: a
/// reference's sides are multiples of it.
const REFERENCE_MULTIPLE: u32 = 32;
/// `Ideogram4_6PipelineConfig`'s limits.
const MAX_REFERENCE_TOKENS: u64 = 20480;
const MIN_IMAGE_SIDE: u32 = 256;
const MAX_IMAGE_SIDE: u32 = 8192;
const MAX_IMAGE_PIXELS: u64 = 4096 * 4096;
const MAX_ASPECT_RATIO: u32 = 6;
/// Pillow's bicubic filter, whose `a = -0.5` is Catmull-Rom, as convolution.
const RESIZE: ResizeAlg = ResizeAlg::Convolution(FilterType::CatmullRom);

/// `__call__`'s parameters and defaults. The schedule's `mu`, `std`, and
/// `alpha` are stable-diffusion.cpp's own for this model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// Both or neither. Unset, the first reference's size: generated on the
    /// reference token grid, then resized back to it, so an edit lines up
    /// with the image it edits.
    pub height: Option<u32>,
    pub width: Option<u32>,
    pub num_steps: u32,
    /// sd.cpp's seed; -1 picks one at random.
    pub seed: i64,
    /// `Ideogram4_6PipelineConfig.max_reference_pixels`: each reference is
    /// scaled down to at most this many pixels, and so is an edit with no
    /// size.
    pub max_reference_pixels: u64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            height: None,
            width: None,
            // `V4_6_TURBO_12`'s.
            num_steps: 12,
            seed: -1,
            max_reference_pixels: 4096 * 4096,
        }
    }
}

#[derive(Debug)]
pub struct Ideogram46 {
    model: Model,
}

impl Ideogram46 {
    /// What stops a generation under way, from another thread.
    pub fn canceller(&self) -> Canceller {
        self.model.canceller()
    }

    /// Loads the model once for generation and editing, its weights placed by
    /// stable-diffusion.cpp's own fit to the device's free memory.
    pub async fn load(device: &crate::Device) -> Result<Self> {
        let paths = async {
            // 4-bit, as Koharu's other diffusion models load.
            let [transformer] = TRANSFORMER.resolve(["ideogram_4.6-Q4_K_M.gguf"]).await?;
            let [text_encoder] = TEXT_ENCODER
                .resolve(["Qwen3VL-8B-Instruct-Q4_K_M.gguf"])
                .await?;
            let [vae] = VAE
                .resolve(["vae/diffusion_pytorch_model.safetensors"])
                .await?;
            anyhow::Ok(ModelPaths {
                transformer,
                text_encoder,
                vae,
            })
        }
        .await
        .context("failed to resolve Ideogram 4.6 dev's files")?;
        let model = Model::new(device, &paths)?;
        Ok(Self { model })
    }

    /// The image of `prompt`, an edit of `references` when there are any,
    /// which the prompt names as image 1, image 2, and on, in order.
    pub fn generate(
        &self,
        prompt: &str,
        references: &[DynamicImage],
        options: &Options,
    ) -> Result<RgbImage> {
        ensure!(
            !prompt.contains('\0'),
            "prompt contains an interior NUL byte"
        );
        ensure!(options.num_steps > 0, "num_steps must be greater than zero");

        // `check_sizes`, before the model runs.
        let references: Vec<RgbImage> = references.iter().map(DynamicImage::to_rgb8).collect();
        let (output, (width, height)) = match (options.width, options.height) {
            (Some(width), Some(height)) => (None, (width, height)),
            (None, None) => {
                let first = references
                    .first()
                    .context("height and width are required for text-to-image")?;
                let snapped = snap(first.dimensions(), options.max_reference_pixels);
                (Some(first.dimensions()), snapped)
            }
            _ => bail!("pass both height and width, or neither"),
        };
        ensure!(
            width % OUTPUT_MULTIPLE == 0 && height % OUTPUT_MULTIPLE == 0,
            "height and width must be multiples of {OUTPUT_MULTIPLE}; got {width}x{height}"
        );
        check("the output image", width, height)?;
        let sizes: Vec<(u32, u32)> = references
            .iter()
            .map(|reference| snap(reference.dimensions(), options.max_reference_pixels))
            .collect();
        for (index, (reference, &(width, height))) in references.iter().zip(&sizes).enumerate() {
            let (before_width, before_height) = reference.dimensions();
            check(
                &format!(
                    "reference image {index} ({before_width}x{before_height} before resizing)"
                ),
                width,
                height,
            )?;
        }
        let tokens: u64 = sizes
            .iter()
            .map(|&(width, height)| {
                u64::from(width / REFERENCE_MULTIPLE) * u64::from(height / REFERENCE_MULTIPLE)
            })
            .sum();
        ensure!(
            tokens <= MAX_REFERENCE_TOKENS,
            "{} reference image(s) need {tokens} tokens, exceeding {MAX_REFERENCE_TOKENS}",
            references.len()
        );

        // `_encode_reference_image` resizes each reference onto the token
        // grid; stable-diffusion.cpp takes one already there as it is.
        let references = references
            .iter()
            .zip(&sizes)
            .map(|(reference, &(width, height))| {
                crate::image::resize(reference, width, height, RESIZE)
            })
            .collect::<Result<Vec<RgbImage>>>()?;
        let image = self.model.forward(
            ImageParams::new(prompt)
                .size(width, height)
                .references(references)
                .cfg(1.0)
                .sample_method(SampleMethod::Euler)
                .steps(options.num_steps)
                .seed(options.seed),
        )?;
        match output {
            Some((width, height)) if (width, height) != image.dimensions() => {
                crate::image::resize(&image, width, height, RESIZE)
            }
            _ => Ok(image),
        }
    }
}

/// `_snap_reference_size`: `size` scaled down to at most `most` pixels, each
/// side then floored to a multiple of 32, and at least 32.
fn snap((width, height): (u32, u32), most: u64) -> (u32, u32) {
    let scale = (most as f64 / (f64::from(width) * f64::from(height)))
        .sqrt()
        .min(1.0);
    let side = |length: u32| {
        ((f64::from(length) * scale) as u32 / REFERENCE_MULTIPLE * REFERENCE_MULTIPLE)
            .max(REFERENCE_MULTIPLE)
    };
    (side(width), side(height))
}

/// `_check_image_size`: whether the model supports `width` by `height`.
fn check(name: &str, width: u32, height: u32) -> Result<()> {
    let (short, long) = (width.min(height), width.max(height));
    ensure!(
        short >= MIN_IMAGE_SIDE
            && long <= MAX_IMAGE_SIDE
            && u64::from(width) * u64::from(height) <= MAX_IMAGE_PIXELS
            && long <= MAX_ASPECT_RATIO * short,
        "{name} is {width}x{height} (width x height), outside the sizes the model supports: \
         each side from {MIN_IMAGE_SIDE} to {MAX_IMAGE_SIDE} pixels, at most \
         {MAX_IMAGE_PIXELS} pixels in total and an aspect ratio of at most {MAX_ASPECT_RATIO}:1"
    );
    Ok(())
}
