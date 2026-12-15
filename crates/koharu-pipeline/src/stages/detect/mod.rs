//! Detection: the page's panels, balloons, and blocks in reading order, in
//! place of the ones there, whoever made them, or in a box, blocks for what
//! it holds. A block gets its source's frame, tilt, and direction, and its
//! mask.

mod layers;
mod model;
mod region;
mod tree;

use std::collections::BTreeMap;

use koharu_ml::koharu_layout_highres::{Options, Typography};
use koharu_ml::yuzumarker_font_detection::Kernel;
use koharu_scene::{Content, Layer, Op, PageId, Project, locked_inside};
use kurbo::Rect;
use rayon::prelude::*;
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};

use self::layers::Measured;
pub use self::model::Detector;
use super::{Task, key};
use crate::{PipelineConfig, Stage};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[derive(specta::Type)]
pub struct DetectorConfig {
    pub model: Detector,
    /// Whether onomatopoeia get blocks, as text does.
    pub onomatopoeia: bool,
    /// Per-run guard for scans that must stay unmarked until detection commits.
    #[serde(skip)]
    #[specta(skip)]
    pub unmarked_only: bool,
    /// Whether YuzuMarker.FontDetection reads each lettering's style, which
    /// placement letters its translation in; antique without it.
    pub style: bool,
    /// How far a block's mask reaches past its glyphs, in pixels, or a few.
    pub dilation: Option<u8>,
    pub thresholds: Thresholds,
}

/// Each lettering class's lowest confidence a detection keeps, from 0 to 1,
/// or the model's own. Balloons and panels keep the model's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[derive(specta::Type)]
pub struct Thresholds {
    #[serde(deserialize_with = "threshold")]
    #[specta(type = Option<f32>)]
    pub text: Option<f32>,
    #[serde(deserialize_with = "threshold")]
    #[specta(type = Option<f32>)]
    pub onomatopoeia: Option<f32>,
}

fn threshold<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<f32>, D::Error> {
    let threshold = Option::<f32>::deserialize(deserializer)?;
    match threshold {
        Some(value) if !(0.0..=1.0).contains(&value) => Err(D::Error::custom(format!(
            "a detection threshold of {value} isn't between 0 and 1"
        ))),
        _ => Ok(threshold),
    }
}

/// What detection records of a layer in its `koharu` namespace: its score,
/// and how likely each kernel is to be its face and its glyph stroke over
/// its size, which placement picks its style by. A block found before
/// kernels were read has neither, and one found without the font model no
/// kernels.
#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Detection {
    pub(crate) score: f32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) kernels: BTreeMap<Kernel, f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) stroke: Option<f64>,
}

pub(crate) async fn detect(
    task: &Task,
    config: &PipelineConfig,
    region: Option<koharu_scene::Rect>,
) -> anyhow::Result<()> {
    let member = &task.members[0];
    let read = member.clone();
    let scan = tokio::task::spawn_blocking(move || {
        let _span =
            tracing::info_span!("read", stage = %Stage::Detect, page = read.index + 1).entered();
        read.scan()
    })
    .await??;
    let Some((_, scan)) = scan else {
        return Ok(());
    };
    let key = key(Stage::Detect, config).expect("a detector is Koharu's");
    let config = config.detector;
    let options = match region {
        Some(_) => region::OPTIONS,
        None => Options {
            text: config.thresholds.text,
            // The model keeps scores above a threshold, and none is above 1.
            onomatopoeia: match config.onomatopoeia {
                true => config.thresholds.onomatopoeia,
                false => Some(1.0),
            },
            ..Options::default()
        },
    };
    let loading = key.clone();
    let (scan, detected) = task
        .inference(&[member], move |models| {
            let (detector, _) = models.get(&loading, |device| {
                model::load(config.model, config.style, device)
            })?;
            let detected = detector.inference(&scan, &options)?;
            Ok((scan, detected))
        })
        .await?;
    let page = member.page;
    let name = config.model.to_string();
    let (layout, typography, masks, crops) = tokio::task::spawn_blocking(move || {
        let pixels = scan.to_rgb8();
        let layout = {
            let _span = tracing::info_span!("layout").entered();
            let mut layout = detected.layout(&pixels);
            if let Some(drawn) = region {
                region::keep(drawn, &mut layout);
            }
            layout
        };
        let _span = tracing::info_span!("typography").entered();
        let typography: Vec<Option<Typography>> = layout
            .lettering
            .par_iter()
            .map(|lettering| lettering.typography(&pixels))
            .collect();
        let masks = layers::masks(&layout, &typography, config.dilation);
        let crops = config.style.then(|| layers::crops(&layout, &pixels));
        (layout, typography, masks, crops)
    })
    .await?;
    let letterings = layout.lettering.len();
    let kernels = match crops {
        None => vec![None; letterings],
        Some(crops) => {
            task.inference(&[member], move |models| {
                let (_, fonts) = models.get(&key, |device| {
                    model::load(config.model, config.style, device)
                })?;
                let fonts = fonts.as_ref().expect("reading fonts loads the font model");
                let (at, crops): (Vec<usize>, Vec<_>) = crops.into_iter().unzip();
                let _span = tracing::info_span!("fonts", crops = crops.len()).entered();
                // Each lettering's readings, one a crop, averaged.
                let mut sums: Vec<Option<(layers::Kernels, f32)>> = vec![None; letterings];
                for (at, read) in at.into_iter().zip(fonts.inference(&crops)?) {
                    let (sum, count) = sums[at].get_or_insert_with(Default::default);
                    for (kernel, probability) in read {
                        *sum.entry(kernel).or_default() += probability;
                    }
                    *count += 1.0;
                }
                Ok(sums
                    .into_iter()
                    .map(|sum| {
                        sum.map(|(sum, count)| {
                            sum.into_iter()
                                .map(|(kernel, total)| (kernel, total / count))
                                .collect()
                        })
                    })
                    .collect::<Vec<_>>())
            })
            .await?
        }
    };
    let measured = Measured {
        layout,
        typography,
        kernels,
        masks,
    };
    member
        .apply(Stage::Detect, move |session| {
            let project = session.project();
            match region {
                Some(drawn) => region::ops(drawn, &project, page, measured, &name),
                None => ops(&project, page, measured, &name, config.unmarked_only),
            }
        })
        .await
}

/// The ops putting the layout's parts in place of the page's, but the blocks
/// kept, whose lettering takes no second one.
fn ops(
    project: &Project,
    page: PageId,
    measured: Measured,
    model: &str,
    unmarked_only: bool,
) -> anyhow::Result<Vec<Op>> {
    let Ok(shown) = project.page(page) else {
        return Ok(Vec::new());
    };
    anyhow::ensure!(
        !unmarked_only || shown.layers.is_empty(),
        "page was edited during detection; existing layers kept"
    );
    let mut ops = Vec::new();
    removals(&shown.layers, &mut ops);
    let kept = kept(project, page);
    ops.extend(layers::additions(measured, &kept, page, model)?);
    Ok(ops)
}

/// The boxes of the blocks `removals` leaves on the page: the locked ones and
/// those in a locked layer.
fn kept(project: &Project, page: PageId) -> Vec<Rect> {
    project
        .blocks(page)
        .unwrap_or_default()
        .into_iter()
        .filter(|(id, _)| project.locked_at(*id).is_some())
        .filter_map(|(_, block)| block.source.bounds())
        .collect()
}

/// Removes the page's panels, balloons, and blocks, each with what's inside
/// it, but a locked one, which the user keeps. One holding a locked layer
/// stays, as the scene removes no layer with a lock inside, and the panels,
/// balloons, and blocks in it go.
fn removals(layers: &[Layer], ops: &mut Vec<Op>) {
    for layer in layers.iter().filter(|layer| !layer.locked) {
        match layer.content {
            Content::Panel(_) | Content::Balloon(_) | Content::Block(_)
                if locked_inside(layer).is_none() =>
            {
                ops.push(Op::RemoveLayer {
                    layer: layer.id.into(),
                })
            }
            _ => removals(&layer.children, ops),
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::{Context as _, Result, bail};
    use koharu_ml::koharu_layout_highres::{Kind, Layout, Lettering, Mask};
    use koharu_scene::{Edit, LayerId, Session};
    use serde_json::json;

    use super::*;

    #[test]
    fn detecting_again_keeps_a_locked_block_and_adds_no_second() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut session =
            Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())?;
        let outline = "M0 0 L200 0 L200 160 L0 160 Z";
        let block = |x: f64, locked: bool| {
            json!({"kind": "block", "locked": locked, "source": {"frame": {"box": {
                "bounds": {"x": x, "y": 20.0, "width": 40.0, "height": 120.0},
            }}}})
        };
        session.apply(Edit {
            label: "test".to_owned(),
            ops: serde_json::from_value(json!([
                {"op": "add_page", "id": "$p", "index": 0, "size": {"width": 400, "height": 400}},
                {"op": "add_layer", "id": "$panel", "page": "$p", "index": 0,
                    "layer": {"kind": "panel", "outline": outline}},
                {"op": "add_layer", "id": "$balloon", "page": "$p", "parent": "$panel", "index": 0,
                    "layer": {"kind": "balloon", "outline": outline}},
                {"op": "add_layer", "page": "$p", "parent": "$balloon", "index": 0,
                    "layer": block(20.0, true)},
                {"op": "add_layer", "page": "$p", "parent": "$balloon", "index": 1,
                    "layer": block(80.0, false)},
            ]))?,
        })?;
        let blocks = |project: &Project, page| -> Result<Vec<LayerId>> {
            let blocks = project.blocks(page)?;
            Ok(blocks.into_iter().map(|(id, _)| id).collect())
        };
        let project = session.project();
        let page = project.pages().next().context("a page")?.id;
        let &[kept, beside] = &blocks(&project, page)?[..] else {
            bail!("two blocks");
        };
        // Both letterings, found again where they were.
        let lettering = |x: f32| Lettering {
            kind: Kind::Text,
            score: 0.9,
            bbox: [x, 20.0, x + 40.0, 140.0],
            mask: Mask {
                x: 0,
                y: 0,
                width: 0,
                height: 0,
                pixels: Vec::new(),
            },
            bubble: None,
            panel: None,
            room: None,
        };
        let measured = || {
            let layout = Layout {
                width: 400,
                height: 400,
                lettering: vec![lettering(20.0), lettering(80.0)],
                bubbles: Vec::new(),
                panels: Vec::new(),
            };
            Measured {
                masks: layers::masks(&layout, &[None, None], None),
                typography: vec![None, None],
                kernels: vec![None, None],
                layout,
            }
        };
        assert!(ops(&project, page, measured(), "test", true).is_err());
        let ops = ops(&project, page, measured(), "test", false)?;
        session.apply(Edit {
            label: "detect".to_owned(),
            ops,
        })?;
        let found = blocks(&session.project(), page)?;
        assert_eq!(found.len(), 2);
        assert!(found.contains(&kept) && !found.contains(&beside));
        Ok(())
    }
}
