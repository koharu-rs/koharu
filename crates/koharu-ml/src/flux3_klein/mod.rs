//! FLUX.3 Image Klein generation, which edits when it's given references,
//! following Black Forest Labs' reference implementation:
//! https://github.com/black-forest-labs/flux-3-image-klein/blob/62e90b9278b73ecc52927770c6965dc6b1966498/src/flux3/generate.py
//! https://github.com/black-forest-labs/flux-3-image-klein/blob/62e90b9278b73ecc52927770c6965dc6b1966498/src/flux3/pipeline.py

mod model;
mod processor;

use anyhow::{Context, Result, ensure};
use image::{DynamicImage, RgbImage, imageops};
use koharu_diffusion::{Canceller, ImageParams, SampleMethod};
use koharu_runtime::Repository;

use self::model::{Model, ModelPaths};

const TRANSFORMER: Repository = Repository::model(
    "unsloth/flux-3-image-klein-GGUF",
    "12ef13ce920d53f45fe805093910c899668b9e76",
);
/// FLUX.3 encodes and decodes with the FLUX.2 autoencoder.
const DECODER: Repository = Repository::model(
    "black-forest-labs/FLUX.2-small-decoder",
    "a3efc24f613ef42d9428af62fdbd6f5fd8856c4a",
);
const TEXT_ENCODER: Repository = Repository::model(
    "Qwen/Qwen3-VL-4B-Instruct-GGUF",
    "1cd86afb9a95c410a6038ab3b40d8b578c892266",
);

/// The flow map's time shift, `alpha` in the reference's `Pipeline.generate`.
/// sd.cpp's default for this model, 6.93, is the reference's at release
/// (45e57c9fb06f9751cdced29a65c5d2171003be05); it has been 16 since 62e90b9.
const FLOW_SHIFT: f32 = 16.0;
/// `MAX_REFERENCES` upstream.
const MAX_REFERENCES: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateOptions {
    /// The output's size, or the reference's, or 1024.
    pub height: Option<u32>,
    pub width: Option<u32>,
    pub num_inference_steps: i32,
    /// sd.cpp's seed; -1 picks one at random.
    pub seed: i64,
    pub num_images_per_prompt: i32,
    /// The area a lone reference is fitted under, at least 64x64, and so the
    /// output's when it takes the reference's size.
    pub max_reference_pixels: u32,
}

impl Default for GenerateOptions {
    fn default() -> Self {
        Self {
            height: None,
            width: None,
            // The distilled checkpoint's steps, `MODELS["distilled"]` upstream.
            num_inference_steps: 16,
            seed: -1,
            num_images_per_prompt: 1,
            // `_resize_if_canvas_exceeds_area`'s target area upstream.
            max_reference_pixels: 4 * 1024 * 1024,
        }
    }
}

#[derive(Debug)]
pub struct Flux3Klein {
    model: Model,
}

impl Flux3Klein {
    /// What stops a generation under way, from another thread.
    pub fn canceller(&self) -> Canceller {
        self.model.canceller()
    }

    /// Loads the model once for generation and editing, its weights
    /// placed by stable-diffusion.cpp's own fit to the device's free memory.
    pub async fn load(device: &crate::Device) -> Result<Self> {
        let paths = async {
            // The model card's recommended file.
            let [transformer] = TRANSFORMER
                .resolve(["flux-3-image-klein-UD-Q4_K_XL.gguf"])
                .await?;
            let [text_encoder] = TEXT_ENCODER
                .resolve(["Qwen3VL-4B-Instruct-Q4_K_M.gguf"])
                .await?;
            let [vae] = DECODER
                .resolve(["full_encoder_small_decoder.safetensors"])
                .await?;
            anyhow::Ok(ModelPaths {
                transformer,
                text_encoder,
                vae,
            })
        }
        .await
        .context("failed to resolve FLUX.3 Image Klein's files")?;
        let model = Model::new(device, &paths)?;
        Ok(Self { model })
    }

    /// Images of `prompt`, conditioned on `references`.
    pub fn generate(
        &self,
        references: &[DynamicImage],
        prompt: &str,
        options: &GenerateOptions,
    ) -> Result<Vec<RgbImage>> {
        ensure!(
            !prompt.contains('\0'),
            "prompt contains an interior NUL byte"
        );
        ensure!(
            options.num_inference_steps > 0,
            "num_inference_steps must be greater than zero"
        );
        ensure!(
            options.num_images_per_prompt > 0,
            "num_images_per_prompt must be greater than zero"
        );
        ensure!(
            references.len() <= MAX_REFERENCES,
            "FLUX.3 Image Klein takes at most {MAX_REFERENCES} reference images"
        );

        // The least canvas is 64x64, which no scale fits under less.
        ensure!(
            options.max_reference_pixels >= 64 * 64,
            "max_reference_pixels must be at least 64x64"
        );

        let (references, region) = processor::references(references, options.max_reference_pixels)?;
        let height = options
            .height
            .or_else(|| references.first().map(RgbImage::height))
            .unwrap_or(1024);
        let width = options
            .width
            .or_else(|| references.first().map(RgbImage::width))
            .unwrap_or(1024);
        let height = (height / 16) * 16;
        let width = (width / 16) * 16;
        ensure!(width > 0 && height > 0);

        let images = self.model.forward(
            ImageParams::new(prompt)
                .size(width, height)
                // sd.cpp sizes each reference to the output's area, at most a
                // megapixel (`reference_pixels`), where Black Forest Labs'
                // pipeline keeps a lone one whole up to 4 megapixels: a window
                // up to a megapixel goes in as it is, a bigger one downscaled.
                .references(references)
                .cfg(1.0)
                .flow_shift(FLOW_SHIFT)
                .sample_method(SampleMethod::Euler)
                .steps(u32::try_from(options.num_inference_steps)?)
                .seed(options.seed)
                .count(u32::try_from(options.num_images_per_prompt)?),
        )?;
        // Upstream crops back only when the size is the padded reference's.
        Ok(match region {
            Some((left, top, right, bottom))
                if options.width.is_none() && options.height.is_none() =>
            {
                images
                    .iter()
                    .map(|image| {
                        imageops::crop_imm(image, left, top, right - left, bottom - top).to_image()
                    })
                    .collect()
            }
            _ => images,
        })
    }
}
