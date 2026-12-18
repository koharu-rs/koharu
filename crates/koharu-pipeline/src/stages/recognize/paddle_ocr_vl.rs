//! PaddleOCR-VL 1.8 on koharu-llm's llama.cpp engine, asked for a crop's text
//! as PaddleX asks it.

use std::io::Cursor;

use anyhow::Result;
use image::{DynamicImage, ImageFormat};
use koharu_llm::{
    Size,
    rig::{
        completion::{
            CompletionRequest, Message,
            message::{DocumentSourceKind, Image, ImageMediaType, UserContent},
        },
        driver::DynModel,
        operation::Completion,
    },
};

use super::{Crops, Texts};

const MODEL: &str = "koharu/paddleocr-vl-1.8";

/// One crop at a time: most of a crop's time is the vision encoder's, which
/// llama.cpp runs on one image at a time, so on 1.6, whose architecture 1.8
/// keeps, eight crops decoded together took no less time than one by one. The
/// largest image takes 1,280 tokens, which leaves a long caption room.
const SIZE: Size = Size {
    sequences: 1,
    context: 4096,
    images: true,
};

/// The prompt of its text recognition, among its tasks
/// (https://huggingface.co/PaddlePaddle/PaddleOCR-VL-1.8/blob/a8037ff7afecd809e9e9fc171494e3a5e2cb80cf/README.md).
const PROMPT: &str = "OCR:";

/// A handle to the loaded model, whose engine runs on a thread of its own.
#[derive(Clone)]
pub(super) struct PaddleOcrVl(DynModel<Completion>);

impl PaddleOcrVl {
    pub(super) async fn load() -> Result<Self> {
        Ok(Self(koharu_llm::connect(MODEL, SIZE).await?))
    }

    /// The text of each of a page's `crops`.
    pub(super) async fn read(&self, crops: Crops) -> Result<Texts> {
        let mut texts = Vec::with_capacity(crops.len());
        for (block, crop) in crops {
            texts.push((block, self.text(crop).await?));
        }
        Ok(texts)
    }

    async fn text(&self, crop: DynamicImage) -> Result<String> {
        let png = tokio::task::spawn_blocking(move || {
            let mut png = Vec::new();
            crop.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)?;
            anyhow::Ok(png)
        })
        .await??;
        let content = vec![
            UserContent::Image(Image {
                data: DocumentSourceKind::Raw(png),
                media_type: Some(ImageMediaType::PNG),
                detail: None,
                native: None,
            }),
            UserContent::text(PROMPT),
        ];
        let request = CompletionRequest::new(Message::User { content });
        Ok(self.0.call(request).await?.text())
    }
}
