//! Detection on blocks: each block measured where it stands, as page
//! detection measures the letterings it finds, for a block it didn't find,
//! such as one added over text it missed.

use koharu_ml::koharu_layout_highres::{Kind, Lettering, Mask, Typography};
use koharu_scene::{LayerId, Op, Ref, Role};
use rayon::prelude::*;
use serde_json::json;

use super::{Detection, kernels, layers};
use crate::{
    PipelineConfig, Stage,
    stages::{Task, action, key, writable},
};

/// Gives each of the run's blocks on the page what detection gives a block
/// it adds: its source's frame, turn, direction, size, fill, and outline,
/// measured from the glyphs its mask holds over the page, and the font
/// model's reading of its kernels, which placement picks its style by. The
/// typography reads the lines' tilt and direction from its mask's shape, so it
/// measures the glyphs, as a detection's mask holds them, and not the area
/// marked round them. Its text, translation, mask, and clean-up stay.
pub(super) async fn measure(task: &Task, config: &PipelineConfig) -> anyhow::Result<()> {
    let member = &task.members[0];
    let read = member.clone();
    let found = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let _span =
            tracing::info_span!("measure", stage = %Stage::Detect, page = read.index + 1).entered();
        let Some((project, scan)) = read.scan()? else {
            return Ok(None);
        };
        let pixels = scan.to_rgb8();
        let (mut ids, mut letterings) = (Vec::new(), Vec::new());
        {
            let session = read.session.lock();
            for (id, block) in read.blocks(&project) {
                let tiles = session.tiles(block.mask.id, None)?;
                let Some((rect, mask)) = tiles.coverage(pixels.width(), pixels.height()) else {
                    continue;
                };
                // The coverage lies on the page.
                let (x, y) = (rect.x as u32, rect.y as u32);
                ids.push(id);
                letterings.push(Lettering {
                    kind: match block.role {
                        Role::Text => Kind::Text,
                        Role::Sfx => Kind::Onomatopoeia,
                    },
                    score: 1.0,
                    bbox: [x, y, x + rect.width, y + rect.height].map(|edge| edge as f32),
                    mask: Mask {
                        x,
                        y,
                        width: rect.width,
                        height: rect.height,
                        pixels: mask.into_raw(),
                    },
                    bubble: None,
                    panel: None,
                    room: None,
                });
            }
        }
        let typography: Vec<Option<Typography>> = letterings
            .par_iter_mut()
            .map(|lettering| {
                if let Some(glyphs) = lettering.mask.glyphs(&pixels) {
                    // The glyphs' extent, as a detection's box is: the
                    // block's box turned by their tilt must fit in it.
                    let Mask { x, y, width, .. } = glyphs;
                    let (mut low, mut high) = ([u32::MAX; 2], [0; 2]);
                    for (at, _) in glyphs
                        .pixels
                        .iter()
                        .enumerate()
                        .filter(|(_, value)| **value != 0)
                    {
                        let at = [x + at as u32 % width, y + at as u32 / width];
                        low = [low[0].min(at[0]), low[1].min(at[1])];
                        high = [high[0].max(at[0] + 1), high[1].max(at[1] + 1)];
                    }
                    lettering.bbox = [low[0], low[1], high[0], high[1]].map(|edge| edge as f32);
                    lettering.mask = glyphs;
                }
                lettering.typography(&pixels)
            })
            .collect();
        let crops = layers::crops(&letterings, &pixels);
        Ok(Some((ids, letterings, typography, crops)))
    })
    .await??;
    let Some((ids, letterings, typography, crops)) = found else {
        return Ok(());
    };
    if ids.is_empty() {
        return Ok(());
    }
    let key = key(Stage::Detect, config).expect("a detector is Koharu's");
    let model = config.detector.model;
    let kernels = kernels(task, member, key, model, crops, letterings.len()).await?;
    let name = model.to_string();
    member
        .apply(Stage::Detect, move |session| {
            let project = session.project();
            let mut ops = Vec::new();
            for (at, id) in ids.iter().enumerate() {
                // A block removed or locked meanwhile is measured no more:
                // the scene refuses the page's whole edit for one locked write.
                if writable(&project, *id).is_none() {
                    continue;
                }
                ops.extend(measured(
                    *id,
                    &letterings[at],
                    typography[at].as_ref(),
                    kernels[at].as_ref(),
                    &name,
                )?);
            }
            Ok(ops)
        })
        .await
}

/// The ops giving block `id` what detection gives the block it adds for
/// `lettering`: its source as `layers::block` makes it, merged over the
/// block's, which keeps its text, and the record of its detection. The box
/// replaces a path frame, which a reshaped block has; the patch clears the
/// path, as `Frame` asks of a patch switching its variant.
fn measured(
    id: LayerId,
    lettering: &Lettering,
    typography: Option<&Typography>,
    kernels: Option<&layers::Kernels>,
    model: &str,
) -> anyhow::Result<Vec<Op>> {
    let mut source = layers::block(lettering, typography)["source"].take();
    source["frame"]["path"] = serde_json::Value::Null;
    let detection = Detection {
        score: lettering.score,
        kernels: kernels.map(layers::rounded).unwrap_or_default(),
        stroke: typography.and_then(layers::stroke),
    };
    let parameters =
        (!detection.kernels.is_empty()).then(|| json!({"fonts": "YuzuMarker.FontDetection"}));
    let layer = Ref::from(id);
    Ok(vec![
        Op::UpdateLayer {
            layer: layer.clone(),
            patch: json!({ "source": source }),
        },
        Op::SetAttribute {
            layer: layer.clone(),
            namespace: "koharu".to_owned(),
            key: "detection".to_owned(),
            value: Some(serde_json::to_value(&detection)?),
        },
        Op::SetAttribute {
            layer,
            namespace: "c2pa".to_owned(),
            key: "detection".to_owned(),
            value: Some(action("c2pa.edited", model, parameters)),
        },
    ])
}

#[cfg(test)]
mod tests {
    use anyhow::{Context as _, Result};
    use koharu_ml::koharu_layout_highres::{Kind, Lettering, Mask};
    use koharu_scene::{Content, Edit, Frame, Session};
    use serde_json::json;

    use super::*;

    #[test]
    fn measuring_a_reshaped_block_gives_it_a_box_for_its_path() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut session =
            Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())?;
        session.apply(Edit {
            label: "test".to_owned(),
            ops: serde_json::from_value(json!([
                {"op": "add_page", "id": "$p", "index": 0, "size": {"width": 400, "height": 400}},
                {"op": "add_layer", "page": "$p", "index": 0, "layer": {"kind": "block",
                    "source": {"content": "kept", "frame": {"path": {
                        "path": "M20 20 L60 20 L60 140 L20 140 Z",
                    }}}}},
            ]))?,
        })?;
        let project = session.project();
        let page = project.pages().next().context("a page")?.id;
        let (id, _) = project
            .blocks(page)?
            .into_iter()
            .next()
            .context("a block")?;
        let lettering = Lettering {
            kind: Kind::Text,
            score: 1.0,
            bbox: [20.0, 20.0, 60.0, 140.0],
            mask: Mask {
                x: 20,
                y: 20,
                width: 0,
                height: 0,
                pixels: Vec::new(),
            },
            bubble: None,
            panel: None,
            room: None,
        };
        session.apply(Edit {
            label: "detect".to_owned(),
            ops: measured(id, &lettering, None, None, "test")?,
        })?;
        let project = session.project();
        let Content::Block(block) = &project.layer(id)?.content else {
            anyhow::bail!("a block");
        };
        assert!(matches!(block.source.frame, Frame::Box { .. }));
        assert_eq!(block.source.content, "kept".into());
        Ok(())
    }
}
