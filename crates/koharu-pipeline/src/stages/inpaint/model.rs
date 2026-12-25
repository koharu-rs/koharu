//! The inpainters, and how each redraws a window: LaMa under the mask, the
//! edit models all of it. Each returns what it drew; the redraw fits it back
//! to the window the same way for all of them.

use anyhow::Context as _;
use image::{DynamicImage, GrayImage, RgbImage};
use koharu_ml::{
    Canceller,
    flux3_klein::{self, Flux3Klein},
    ideogram4_6::{self, Ideogram46},
    lama::{self, Lama},
    qwen_image::{self, QwenImage},
    qwen_image_uncensored::{self, QwenImageUncensored},
};
use koharu_runtime::Device;
use serde::{Deserialize, Serialize};
use strum::{Display, VariantArray};

/// The inpainters, by id in the section and by name.
#[derive(
    Clone, Copy, Debug, Default, Display, Eq, Hash, PartialEq, Serialize, Deserialize, VariantArray,
)]
#[serde(rename_all = "kebab-case")]
#[derive(specta::Type)]
pub enum Inpainter {
    #[default]
    #[strum(to_string = "LaMa")]
    Lama,
    #[strum(to_string = "FLUX.3 Klein")]
    Flux3Klein,
    #[strum(to_string = "Qwen-Image 2.1 Turbo")]
    QwenImage,
    #[strum(to_string = "Qwen-Image 2.1 Uncensored")]
    QwenImageUncensored,
    #[serde(rename = "ideogram-4.6")]
    #[strum(to_string = "Ideogram 4.6 dev")]
    Ideogram46,
}

/// An inpainter, loaded.
pub(super) type Model = Box<dyn Inpaint + Send>;

pub(super) trait Inpaint {
    /// `image` redrawn where `mask` is set, after `prompt`, which may be
    /// blank, as the model drew it: an edit model on its own grid, and all of
    /// it.
    fn inference(
        &self,
        image: &RgbImage,
        mask: &GrayImage,
        prompt: &str,
    ) -> anyhow::Result<RgbImage>;

    /// Whether it's a generative edit model, which redraws the whole image
    /// rather than only the mask, so all of what it drew is worth keeping.
    fn generative(&self) -> bool {
        false
    }

    /// The longest side of a window it redraws in one pass.
    fn pass(&self) -> u32 {
        u32::MAX
    }

    /// What stops a redraw under way, for a model that can be stopped.
    fn canceller(&self) -> Option<Canceller> {
        None
    }
}

impl Inpaint for Lama {
    fn inference(
        &self,
        image: &RgbImage,
        mask: &GrayImage,
        // It takes no prompt.
        _: &str,
    ) -> anyhow::Result<RgbImage> {
        Lama::inference(self, &DynamicImage::ImageRgb8(image.clone()), mask)
    }

    /// Past it LaMa crops around each masked region and runs once for each.
    fn pass(&self) -> u32 {
        lama::WHOLE
    }
}

impl Inpaint for Flux3Klein {
    /// An edit of the window, its only reference, as Black Forest Labs and
    /// stable-diffusion.cpp publish the model's editing; neither inpaints it.
    /// It edits the window at its own size, at most a megapixel rather than
    /// upstream's 4, as the other edit models do: 1.7 took a 6 GB GPU holding
    /// the other models two to three minutes a step (koharu-rs/koharu#2046).
    fn inference(
        &self,
        image: &RgbImage,
        // An edit finds the lettering itself.
        _: &GrayImage,
        prompt: &str,
    ) -> anyhow::Result<RgbImage> {
        Flux3Klein::generate(
            self,
            &[DynamicImage::ImageRgb8(image.clone())],
            prompt,
            &flux3_klein::GenerateOptions {
                max_reference_pixels: 1024 * 1024,
                ..flux3_klein::GenerateOptions::default()
            },
        )?
        .into_iter()
        .next()
        .context("FLUX.3 Image Klein returned no image")
    }

    fn generative(&self) -> bool {
        true
    }

    fn canceller(&self) -> Option<Canceller> {
        Some(Flux3Klein::canceller(self))
    }
}

impl Inpaint for QwenImage {
    /// An edit of the window, its one condition image, on Turbo's 8 sigmas,
    /// as Qwen publishes the model's editing; it has no inpainting pipeline.
    /// It edits the window at its own size, at most a megapixel, as FLUX.3
    /// does and as ComfyUI's Qwen-Image 2.1 edit template keeps a reference.
    fn inference(
        &self,
        image: &RgbImage,
        // An edit finds the lettering itself.
        _: &GrayImage,
        prompt: &str,
    ) -> anyhow::Result<RgbImage> {
        let side = (f64::from(image.width()) * f64::from(image.height())).sqrt();
        let options = qwen_image::Options {
            output_resolution: side.min(1024.0).round() as u32,
            ..qwen_image::Options::default()
        };
        let edited = QwenImage::generate(
            self,
            prompt,
            &[DynamicImage::ImageRgb8(image.clone())],
            &options,
        )?
        .into_iter()
        .next()
        .context("Qwen-Image 2.1 Turbo returned no image")?;
        Ok(DynamicImage::ImageRgba8(edited).into_rgb8())
    }

    fn generative(&self) -> bool {
        true
    }

    fn canceller(&self) -> Option<Canceller> {
        Some(QwenImage::canceller(self))
    }
}

impl Inpaint for QwenImageUncensored {
    /// An edit of the window, its one condition image, in the Turbo LoRA's 8
    /// steps, as Qwen-Image 2.1 Turbo edits it.
    fn inference(
        &self,
        image: &RgbImage,
        // An edit finds the lettering itself.
        _: &GrayImage,
        prompt: &str,
    ) -> anyhow::Result<RgbImage> {
        let side = (f64::from(image.width()) * f64::from(image.height())).sqrt();
        let options = qwen_image_uncensored::Options {
            output_resolution: side.min(1024.0).round() as u32,
            ..qwen_image_uncensored::Options::default()
        };
        let edited = QwenImageUncensored::generate(
            self,
            prompt,
            &[DynamicImage::ImageRgb8(image.clone())],
            &options,
        )?
        .into_iter()
        .next()
        .context("Qwen-Image 2.1 Uncensored returned no image")?;
        Ok(DynamicImage::ImageRgba8(edited).into_rgb8())
    }

    fn generative(&self) -> bool {
        true
    }

    fn canceller(&self) -> Option<Canceller> {
        Some(QwenImageUncensored::canceller(self))
    }
}

impl Inpaint for Ideogram46 {
    /// An edit of the window, its one reference, as Ideogram publishes the
    /// model's editing; it has no inpainting pipeline. It edits the window at
    /// its own size, at most a megapixel as Qwen-Image 2.1 Turbo does rather
    /// than upstream's 16: a window's tokens grow with its area, and their
    /// attention with its square. The edit comes back at the window's size,
    /// as upstream returns one at its reference's.
    fn inference(
        &self,
        image: &RgbImage,
        // An edit finds the lettering itself.
        _: &GrayImage,
        prompt: &str,
    ) -> anyhow::Result<RgbImage> {
        Ideogram46::generate(
            self,
            prompt,
            &[DynamicImage::ImageRgb8(image.clone())],
            &ideogram4_6::Options {
                max_reference_pixels: 1024 * 1024,
                ..ideogram4_6::Options::default()
            },
        )
    }

    fn generative(&self) -> bool {
        true
    }

    fn canceller(&self) -> Option<Canceller> {
        Some(Ideogram46::canceller(self))
    }
}

pub(super) async fn load(model: Inpainter, device: &'static Device) -> anyhow::Result<Model> {
    Ok(match model {
        Inpainter::Lama => Box::new(Lama::load(device).await?),
        Inpainter::Flux3Klein => Box::new(Flux3Klein::load(device).await?),
        Inpainter::QwenImage => Box::new(QwenImage::load(device).await?),
        Inpainter::QwenImageUncensored => Box::new(QwenImageUncensored::load(device).await?),
        Inpainter::Ideogram46 => Box::new(Ideogram46::load(device).await?),
    })
}
