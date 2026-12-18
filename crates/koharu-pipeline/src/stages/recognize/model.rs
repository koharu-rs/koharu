use image::DynamicImage;
use koharu_ml::{baberu_ocr::BaberuOcr, hayai_ocr::HayaiOcr, manga_ocr_ar::MangaOcrAr};
use koharu_runtime::Device;
use serde::{Deserialize, Serialize};
use strum::{Display, VariantArray};

use super::paddle_ocr_vl::PaddleOcrVl;

/// The recognizers, by id in the section and by name.
#[derive(
    Clone, Copy, Debug, Default, Display, Eq, Hash, PartialEq, Serialize, Deserialize, VariantArray,
)]
#[serde(rename_all = "kebab-case")]
#[derive(specta::Type)]
pub enum Recognizer {
    #[strum(to_string = "Manga OCR AR")]
    MangaOcrAr,
    #[strum(to_string = "Baberu OCR")]
    BaberuOcr,
    #[default]
    #[strum(to_string = "Hayai OCR")]
    HayaiOcr,
    #[strum(to_string = "PaddleOCR-VL")]
    PaddleOcrVl,
}

impl Recognizer {
    /// The language it reads, as a BCP 47 tag: `und` for one that reads
    /// several and doesn't say which.
    pub(super) fn language(self) -> &'static str {
        match self {
            Self::MangaOcrAr | Self::BaberuOcr => "ja",
            Self::HayaiOcr | Self::PaddleOcrVl => "und",
        }
    }
}

/// A recognizer, loaded.
pub(super) enum Model {
    /// One on libtorch, which reads on the GPU thread.
    Torch(Box<dyn Recognize + Send>),
    /// The one on llama.cpp, which reads on a thread of its own.
    PaddleOcrVl(PaddleOcrVl),
}

pub(super) trait Recognize {
    /// Each image's text, in order.
    fn inference(&self, images: &[DynamicImage]) -> anyhow::Result<Vec<String>>;
}

impl Recognize for MangaOcrAr {
    fn inference(&self, images: &[DynamicImage]) -> anyhow::Result<Vec<String>> {
        MangaOcrAr::inference(self, images)
    }
}

impl Recognize for BaberuOcr {
    fn inference(&self, images: &[DynamicImage]) -> anyhow::Result<Vec<String>> {
        BaberuOcr::inference(self, images)
    }
}

impl Recognize for HayaiOcr {
    fn inference(&self, images: &[DynamicImage]) -> anyhow::Result<Vec<String>> {
        HayaiOcr::inference(self, images)
    }
}

pub(super) async fn load(model: Recognizer, device: &'static Device) -> anyhow::Result<Model> {
    Ok(match model {
        Recognizer::MangaOcrAr => Model::Torch(Box::new(MangaOcrAr::load(device).await?)),
        Recognizer::BaberuOcr => Model::Torch(Box::new(BaberuOcr::load(device).await?)),
        Recognizer::HayaiOcr => Model::Torch(Box::new(HayaiOcr::load(device).await?)),
        Recognizer::PaddleOcrVl => Model::PaddleOcrVl(PaddleOcrVl::load().await?),
    })
}
