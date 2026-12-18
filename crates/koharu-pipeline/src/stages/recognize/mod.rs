//! Recognition: each block's source wording, read from the scan inside its
//! source's frame, with the glyphs of the page's other blocks there blanked
//! in the crop's median colour: a frame can reach over a neighbour's
//! lettering, which would be read as this block's. One call reads every page
//! the task holds, but for PaddleOCR-VL, which reads a block at a time.

mod model;
mod paddle_ocr_vl;

use image::{DynamicImage, GrayImage, Luma, Rgb, RgbImage};
use koharu_scene::{LayerId, Rect};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tracing::{Instrument as _, info_span};

pub use self::model::Recognizer;
use self::{model::Model, paddle_ocr_vl::PaddleOcrVl};
use super::{Member, Task, action, key, writable};
use crate::{PipelineConfig, Stage};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[derive(specta::Type)]
pub struct RecognizerConfig {
    pub model: Recognizer,
}

/// Each page's blocks and the scan inside their frames.
type Crops = Vec<Vec<(LayerId, DynamicImage)>>;

/// What the GPU thread gives for the pages' crops.
enum Reading {
    /// Each page's blocks and their texts, and the texts' language.
    Read(Vec<Vec<(LayerId, String)>>, &'static str),
    /// The model that reads them off that thread.
    Left(PaddleOcrVl, Crops),
}

pub(crate) async fn recognize(task: &Task, config: &PipelineConfig) -> anyhow::Result<()> {
    let members = task.members.clone();
    let read = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let mut read = Vec::new();
        for member in members {
            let _span =
                info_span!("read", stage = %Stage::Recognize, page = member.index + 1).entered();
            if let Some(crops) = crops(&member)? {
                read.push((member, crops));
            }
        }
        Ok(read)
    })
    .await??;
    if read.is_empty() {
        return Ok(());
    }
    let (members, crops): (Vec<Member>, Crops) = read.into_iter().unzip();
    let key = key(Stage::Recognize, config).expect("a recognizer is Koharu's");
    let model = config.recognizer.model;
    let reading = task
        .inference(&members.iter().collect::<Vec<_>>(), move |models| {
            let recognizer = match models.get(&key, |device| model::load(model, device))? {
                Model::Torch(recognizer) => recognizer,
                Model::PaddleOcrVl(ocr) => return Ok(Reading::Left(ocr.clone(), crops)),
            };
            let counts: Vec<usize> = crops.iter().map(Vec::len).collect();
            let (blocks, images): (Vec<LayerId>, Vec<DynamicImage>) =
                crops.into_iter().flatten().unzip();
            let _span = info_span!("ocr", crops = images.len()).entered();
            let texts = recognizer.inference(&images)?;
            anyhow::ensure!(
                texts.len() == images.len(),
                "{} texts for {} blocks",
                texts.len(),
                images.len()
            );
            let mut read = blocks.into_iter().zip(texts);
            let texts: Vec<Vec<(LayerId, String)>> = counts
                .into_iter()
                .map(|count| read.by_ref().take(count).collect())
                .collect();
            Ok(Reading::Read(texts, recognizer.language()))
        })
        .await?;
    match reading {
        Reading::Read(texts, language) => {
            for (member, texts) in members.iter().zip(texts) {
                write(member, model, language, texts).await?;
            }
        }
        // It takes so long over a page that each is written as it's read, and
        // the other stages go on meanwhile, as they do beside a local
        // translation.
        Reading::Left(ocr, crops) => {
            for (member, crops) in members.iter().zip(crops) {
                let span = info_span!("ocr", crops = crops.len());
                let page = async {
                    let mut texts = Vec::with_capacity(crops.len());
                    for (block, crop) in crops {
                        texts.push((block, ocr.read(crop).await?));
                    }
                    anyhow::Ok(texts)
                };
                let texts = tokio::select! {
                    texts = page.instrument(span) => texts?,
                    () = member.cancel.cancelled() => continue,
                };
                write(member, model, "und", texts).await?;
            }
        }
    }
    Ok(())
}

/// Writes the `texts` `model` read on `member`'s page to their blocks.
async fn write(
    member: &Member,
    model: Recognizer,
    language: &'static str,
    texts: Vec<(LayerId, String)>,
) -> anyhow::Result<()> {
    member
        .apply(Stage::Recognize, move |session| {
            let project = session.project();
            let name = model.to_string();
            let mut ops = Vec::new();
            for (block, text) in texts {
                if writable(&project, block).is_none() {
                    continue;
                }
                ops.push(koharu_scene::Op::UpdateLayer {
                    layer: block.into(),
                    patch: json!({"source": {"content": text, "language": language}}),
                });
                ops.push(koharu_scene::Op::SetAttribute {
                    layer: block.into(),
                    namespace: "c2pa".to_owned(),
                    key: "ocr".to_owned(),
                    value: Some(action("c2pa.created", &name, None)),
                });
            }
            Ok(ops)
        })
        .await
}

/// Each of the page's blocks the task works on, and the scan inside its
/// source's frame; `None` when there's none.
fn crops(member: &Member) -> anyhow::Result<Option<Vec<(LayerId, DynamicImage)>>> {
    let Some((project, scan)) = member.scan()? else {
        return Ok(None);
    };
    let (width, height) = (scan.width(), scan.height());
    let masks: Vec<(LayerId, Rect, GrayImage)> = {
        let session = member.session.lock();
        project
            .blocks(member.page)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(id, block)| {
                let tiles = session.tiles(block.mask.id, None).ok()?;
                let (rect, mask) = tiles.coverage(width, height)?;
                Some((id, rect, mask))
            })
            .collect()
    };
    let crops: Vec<(LayerId, DynamicImage)> = member
        .blocks(&project)
        .into_iter()
        .filter_map(|(id, block)| {
            let rect = Rect::covering(block.source.bounds()?, width, height)?;
            let mut crop = scan
                .crop_imm(rect.x as u32, rect.y as u32, rect.width, rect.height)
                .to_rgb8();
            blank(&mut crop, rect, id, &masks);
            Some((id, DynamicImage::ImageRgb8(crop)))
        })
        .collect();
    Ok((!crops.is_empty()).then_some(crops))
}

/// Blanks in `crop`, the scan over `rect`, the pixels of the other blocks'
/// `masks` that block `own`'s mask doesn't hold, in the crop's median colour.
fn blank(crop: &mut RgbImage, rect: Rect, own: LayerId, masks: &[(LayerId, Rect, GrayImage)]) {
    // Each channel's middle value, the one a sort would put at `len / 2`:
    // count the pixels of each value, then add the counts up from 0 until they
    // pass the middle. An empty crop has none, and gets white.
    let middle = crop.pixels().len() / 2;
    let median: [u8; 3] = std::array::from_fn(|channel| {
        let mut counts = [0; 256];
        for pixel in crop.pixels() {
            counts[usize::from(pixel[channel])] += 1;
        }
        let mut seen = 0;
        for (value, count) in counts.into_iter().enumerate() {
            seen += count;
            if seen > middle {
                return value as u8;
            }
        }
        u8::MAX
    });
    // The crop's pixels the other blocks' masks hold, and those `own`'s do.
    // Each mask is read only where it lies over the crop.
    let (width, height) = crop.dimensions();
    let mut others = GrayImage::new(width, height);
    let mut mine = GrayImage::new(width, height);
    for (id, at, mask) in masks {
        let held = if *id == own { &mut mine } else { &mut others };
        let (left, top) = (at.x - rect.x, at.y - rect.y);
        let columns = left.max(0)..(left + mask.width() as i32).min(width as i32);
        let rows = top.max(0)..(top + mask.height() as i32).min(height as i32);
        for y in rows {
            for x in columns.clone() {
                if mask.get_pixel((x - left) as u32, (y - top) as u32)[0] != 0 {
                    held.put_pixel(x as u32, y as u32, Luma([u8::MAX]));
                }
            }
        }
    }
    for (x, y, pixel) in crop.enumerate_pixels_mut() {
        if others.get_pixel(x, y)[0] != 0 && mine.get_pixel(x, y)[0] == 0 {
            *pixel = Rgb(median);
        }
    }
}
