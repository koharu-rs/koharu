//! Qwen-Image 2.1 Uncensored generation and editing: ChatR Labs' Uncensored
//! Omni fine-tune of Qwen-Image 2.1, run with their 8-step Turbo LoRA.
//!
//! Follows diffusers' `QwenImage21Pipeline` as the model card runs the LoRA:
//! 8 flow-matching Euler steps, no guidance, a 1024-pixel side, and 2.1's
//! scheduler without its terminal stretch (`shift_terminal=None`). On a cover
//! title over art and a manga panel, their 4-step LoRA left lettering or drew
//! speech bubbles where the 8-step one didn't.
//! https://github.com/huggingface/diffusers/blob/74fb49b5506a6960d55de0f7e6f4e0631213dc63/src/diffusers/pipelines/qwenimage21/pipeline_qwenimage21.py
//! https://huggingface.co/chatrlabs/Qwen-Image-2.1-Uncensored-Omni-Quantized/blob/79d823a994650dd1d9ba3222f2950a4cc088570a/README.md
//! https://huggingface.co/Qwen/Qwen-Image-2.1/blob/d26bb61231c349cf6b7896fa83353113880e1ba3/scheduler/scheduler_config.json
//! Editing is generation conditioned on images, which the model reads in the
//! order given. A mask or a painted annotation is one more condition image
//! the prompt names, as Qwen-Image 2.1's model card describes local edits.
//! https://huggingface.co/Qwen/Qwen-Image-2.1/blob/d26bb61231c349cf6b7896fa83353113880e1ba3/README.md

mod model;

use anyhow::{Context, Result, ensure};
use fast_image_resize::{FilterType, ResizeAlg};
use image::{DynamicImage, RgbImage, RgbaImage};
use koharu_diffusion::{Canceller, ImageParams, SampleMethod};
use koharu_runtime::Repository;

use self::model::{Model, ModelPaths};

/// ChatR Labs' GGUFs of the Omni fine-tune, whose text encoder, vision
/// projector, and VAE are 2.1's.
const TRANSFORMER: Repository = Repository::model(
    "chatrlabs/Qwen-Image-2.1-Uncensored-Omni-Quantized",
    "79d823a994650dd1d9ba3222f2950a4cc088570a",
);
/// ChatR Labs' LoRAs for the Omni fine-tune, with the 8-step Turbo one.
const TURBO: Repository = Repository::model(
    "chatrlabs/Qwen-Image-2.1-Uncensored-Omni-LoRA-v0.1",
    "63a5339deed64c829baef5600c8c199c64d18a58",
);
/// Qwen-Image 2.1's own VAE, which stable-diffusion.cpp's guide names.
const VAE: Repository = Repository::model(
    "Comfy-Org/Qwen-Image-2.1",
    "aacf31a6d48e707f352ecba714cee0680da3479b",
);
/// Qwen's own GGUF of the Qwen3-VL 8B text encoder, with the vision projector
/// that reads condition images, as Qwen-Image loads it.
const TEXT_ENCODER: Repository = Repository::model(
    "Qwen/Qwen3-VL-8B-Instruct-GGUF",
    "f982a07559d4a2f6c8744d840bf6fccab30eea96",
);

/// The VAE's 16× downscale by the transformer's 2×2 patches: sizes are
/// multiples of it.
const MULTIPLE: u32 = 32;
/// diffusers' `VaeImageProcessor.resize`, a PIL Lanczos.
const RESIZE: ResizeAlg = ResizeAlg::Convolution(FilterType::Lanczos3);
/// The Turbo LoRA's step count.
const STEPS: usize = 8;

/// `QwenImage21Pipeline.__call__`'s parameters and defaults, but the steps,
/// which the Turbo LoRA sets.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// Steers away with classifier-free guidance, when `true_cfg_scale` is
    /// above 1.
    pub negative_prompt: Option<String>,
    pub true_cfg_scale: f32,
    /// Unset, `output_resolution`'s side, or the last condition image's
    /// aspect ratio at its area; rounded down to a multiple of 32.
    pub height: Option<u32>,
    pub width: Option<u32>,
    pub num_images_per_prompt: u32,
    /// sd.cpp's seed; -1 picks one at random.
    pub seed: i64,
    /// The side the output and every condition image are sized to the area of.
    pub output_resolution: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            negative_prompt: None,
            true_cfg_scale: 1.0,
            height: None,
            width: None,
            num_images_per_prompt: 1,
            seed: -1,
            output_resolution: 1024,
        }
    }
}

#[derive(Debug)]
pub struct QwenImageUncensored {
    model: Model,
}

impl QwenImageUncensored {
    /// What stops a generation under way, from another thread.
    pub fn canceller(&self) -> Canceller {
        self.model.canceller()
    }

    /// Loads the model once for generation and editing, its weights placed by
    /// stable-diffusion.cpp's own fit to the device's free memory.
    pub async fn load(device: &crate::Device) -> Result<Self> {
        let paths = async {
            // 4-bit, as Koharu's other diffusion models load.
            let [transformer] = TRANSFORMER
                .resolve(["qwen-image-2.1-step90000-Q4_K_M.gguf"])
                .await?;
            let [turbo] = TURBO
                .resolve(["chatrlabs-omni-turbo-8step-fp32.safetensors"])
                .await?;
            let [vae] = VAE
                .resolve(["vae/qwen_image_2.1_vae_bf16.safetensors"])
                .await?;
            let [text_encoder, vision] = TEXT_ENCODER
                .resolve([
                    "Qwen3VL-8B-Instruct-Q4_K_M.gguf",
                    "mmproj-Qwen3VL-8B-Instruct-F16.gguf",
                ])
                .await?;
            anyhow::Ok(ModelPaths {
                transformer,
                turbo,
                text_encoder,
                vision,
                vae,
            })
        }
        .await
        .context("failed to resolve Qwen-Image 2.1 Uncensored's files")?;
        let model = Model::new(device, &paths)?;
        Ok(Self { model })
    }

    /// Images of `prompt`, conditioned on `images` when there are any. They
    /// carry alpha, which the prompt asks for as the model card describes.
    pub fn generate(
        &self,
        prompt: &str,
        images: &[DynamicImage],
        options: &Options,
    ) -> Result<Vec<RgbaImage>> {
        ensure!(
            !prompt.contains('\0'),
            "prompt contains an interior NUL byte"
        );
        ensure!(
            options.num_images_per_prompt > 0 && options.output_resolution > 0,
            "num_images_per_prompt and output_resolution must be greater than zero"
        );
        ensure!(
            options.true_cfg_scale.is_finite(),
            "true_cfg_scale must be finite"
        );
        let area = options.output_resolution * options.output_resolution;
        let (width, height) = match images.last() {
            Some(last) => {
                let (width, height) = dimensions(area, last.width(), last.height());
                (
                    options.width.unwrap_or(width),
                    options.height.unwrap_or(height),
                )
            }
            None => (
                options.width.unwrap_or(options.output_resolution),
                options.height.unwrap_or(options.output_resolution),
            ),
        };
        let (width, height) = (width / MULTIPLE * MULTIPLE, height / MULTIPLE * MULTIPLE);
        ensure!(
            width > 0 && height > 0,
            "height and width must be at least {MULTIPLE}"
        );

        // One resize feeds both the text encoder and the VAE. The images go as
        // RGB, which sd.cpp gives an opaque alpha, as diffusers' `RGBA`
        // conversion does.
        let references = images
            .iter()
            .map(|image| {
                let (width, height) = dimensions(area, image.width(), image.height());
                crate::image::resize(&image.to_rgb8(), width, height, RESIZE)
            })
            .collect::<Result<Vec<RgbImage>>>()?;
        let negative_prompt = options.negative_prompt.as_deref();
        let guided = options.true_cfg_scale > 1.0 && negative_prompt.is_some();
        self.model.forward(
            ImageParams::new(prompt)
                .negative_prompt(negative_prompt.unwrap_or_default())
                .size(width, height)
                .references(references)
                .cfg(if guided { options.true_cfg_scale } else { 1.0 })
                .sample_method(SampleMethod::Euler)
                .steps(STEPS as u32)
                .sigmas(&sigmas(width, height))
                .seed(options.seed)
                .count(options.num_images_per_prompt),
        )
    }
}

/// The Turbo LoRA's schedule for a `width`×`height` output and the terminal
/// zero, which sd.cpp takes in the list: `np.linspace(1, 1 / STEPS, STEPS)`
/// shifted by `calculate_shift` of the output's latent tokens, one per 16×16
/// pixels, in 2.1's scheduler. sd.cpp's own 2.1 schedule also stretches it
/// to 2.1's `shift_terminal` of 0.02, which the LoRA wasn't distilled for.
fn sigmas(width: u32, height: u32) -> [f32; STEPS + 1] {
    // 2.1's `base_image_seq_len`, `max_image_seq_len`, `base_shift`, and
    // `max_shift`.
    let (base_tokens, max_tokens, base_shift, max_shift) = (256.0, 8192.0, 0.5, 0.9);
    let tokens = f64::from((width / 16) * (height / 16));
    let slope = (max_shift - base_shift) / (max_tokens - base_tokens);
    let mu = tokens * slope + base_shift - slope * base_tokens;
    // `time_shift` with the `exponential` type.
    std::array::from_fn(|step| match step {
        STEPS => 0.0,
        step => {
            let t = 1.0 - step as f64 / STEPS as f64;
            (mu.exp() / (mu.exp() + (1.0 / t - 1.0))) as f32
        }
    })
}

/// `calculate_dimensions`: `target_area` at the image's aspect ratio, each
/// side rounded to a multiple of 32 as Python's `round` rounds, half to even.
fn dimensions(target_area: u32, image_width: u32, image_height: u32) -> (u32, u32) {
    let ratio = f64::from(image_width) / f64::from(image_height);
    let width = (f64::from(target_area) * ratio).sqrt();
    let height = width / ratio;
    let round = |side: f64| ((side / f64::from(MULTIPLE)).round_ties_even() as u32) * MULTIPLE;
    (round(width), round(height))
}
