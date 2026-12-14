//! Detection in the box the text block tool drew: a block for each lettering
//! there that no block holds, in the balloon or panel under it, and nothing
//! else on the page changes. A box where detection finds nothing gets
//! nothing: its ink could as well be art.

use std::sync::{Arc, OnceLock};

use anyhow::Result;
use koharu_ml::koharu_layout_highres::{Layout, Options};
use koharu_scene::{Content, Layer, LayerId, LayerKind, Op, PageId, Project, Rect, Ref, Uuid};
use kurbo::{BezPath, Point, Shape as _};
use serde_json::json;

use super::{layers::Measured, tree};

/// What detection keeps in a box: lettering down to a confidence of 0.1,
/// below the page's thresholds, since a box drawn by hand says there's
/// lettering in it that detection on the page missed, a sound effect's
/// whatever the setting says; and no panel or balloon, as the page's stay as
/// they are. The model keeps scores above a threshold, and none is above 1.
pub(super) const OPTIONS: Options = Options {
    text: Some(0.1),
    onomatopoeia: Some(0.1),
    bubble: Some(1.0),
    panel: Some(1.0),
};

/// The box, and the blocks detection added in it, which the run's other
/// stages work on.
pub(crate) struct RegionWork {
    pub(crate) rect: Rect,
    added: OnceLock<Arc<[LayerId]>>,
}

impl RegionWork {
    pub(crate) fn new(rect: Rect) -> Self {
        Self {
            rect,
            added: OnceLock::new(),
        }
    }

    /// The blocks detection added; none until it has.
    pub(crate) fn added(&self) -> Arc<[LayerId]> {
        self.added.get().cloned().unwrap_or_default()
    }

    /// Keeps the layout's letterings the box holds, as `tree::held` takes a
    /// block's.
    pub(super) fn keep(&self, layout: &mut Layout) {
        let Rect {
            x,
            y,
            width,
            height,
        } = self.rect;
        let drawn = kurbo::Rect::from_origin_size(
            (f64::from(x), f64::from(y)),
            (f64::from(width), f64::from(height)),
        );
        layout
            .lettering
            .retain(|lettering| tree::held(lettering.bbox, &[drawn]));
    }

    /// The ops adding a block for each of the `measured` letterings that no
    /// block on the page holds, in the balloon under its middle, else the
    /// panel, else the page, after what's there.
    pub(super) fn ops(
        &self,
        project: &Project,
        page: PageId,
        mut measured: Measured,
        model: &str,
    ) -> Result<Vec<Op>> {
        let Ok(shown) = project.page(page) else {
            return Ok(Vec::new());
        };
        let blocks: Vec<kurbo::Rect> = project
            .blocks(page)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(_, block)| block.source.bounds())
            .collect();
        let (mut ops, mut added) = (Vec::new(), Vec::new());
        // Each goes in at its holder's end, the last first, so they keep
        // their reading order.
        for at in (0..measured.layout.lettering.len()).rev() {
            let bbox = measured.layout.lettering[at].bbox;
            if tree::held(bbox, &blocks) {
                continue;
            }
            let [x0, y0, x1, y1] = bbox.map(f64::from);
            let middle = Point::new((x0 + x1) / 2.0, (y0 + y1) / 2.0);
            let holder = [LayerKind::Balloon, LayerKind::Panel]
                .into_iter()
                .find_map(|kind| under(&shown.layers, kind, middle));
            let (layer, mask) = measured.block(at, model);
            let id = LayerId(Uuid::now_v7());
            ops.push(serde_json::from_value(json!({
                "op": "add_layer",
                "id": id,
                "page": page,
                "parent": holder.map(|holder| holder.id),
                "index": holder.map_or(&shown.layers, |holder| &holder.children).len(),
                "layer": layer,
            }))?);
            if let Some((rect, pixels)) = mask {
                // A block added under its id labels its parts by it.
                let layer = Ref::try_from(format!("${}.mask", id.0)).map_err(anyhow::Error::msg)?;
                ops.push(Op::WritePixels {
                    layer,
                    rect,
                    pixels,
                });
            }
            added.push(id);
        }
        // A run detects once.
        let _ = self.added.set(added.into());
        Ok(ops)
    }
}

/// The topmost unlocked layer of `kind` whose outline holds `at`.
fn under(layers: &[Layer], kind: LayerKind, at: Point) -> Option<&Layer> {
    layers
        .iter()
        .rev()
        .filter(|layer| !layer.locked)
        .find_map(|layer| {
            under(&layer.children, kind, at).or_else(|| {
                let outline = match &layer.content {
                    Content::Panel(panel) => &panel.outline,
                    Content::Balloon(balloon) => &balloon.outline,
                    _ => return None,
                };
                let holds = layer.kind() == kind
                    && BezPath::from_svg(outline.as_str()).is_ok_and(|path| path.contains(at));
                holds.then_some(layer)
            })
        })
}

#[cfg(test)]
mod tests {
    use anyhow::{Context as _, bail};
    use koharu_ml::koharu_layout_highres::{Kind, Lettering, Mask};
    use koharu_scene::{Edit, Session};
    use serde_json::json;

    use super::super::layers;
    use super::*;

    fn lettering(bbox: [f32; 4]) -> Lettering {
        Lettering {
            kind: Kind::Text,
            score: 0.2,
            bbox,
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
        }
    }

    /// `region`'s letterings of `layout`, unmeasured.
    fn measured(region: &RegionWork, mut layout: Layout) -> Measured {
        region.keep(&mut layout);
        let letterings = layout.lettering.len();
        Measured {
            masks: layers::masks(&layout, &vec![None; letterings], None),
            typography: vec![None; letterings],
            kernels: vec![None; letterings],
            layout,
        }
    }

    /// A lettering in the box goes in the balloon under it, and one a block
    /// holds or one mostly outside the box gets none; a box where detection
    /// found nothing gets nothing.
    #[test]
    fn a_box_adds_blocks_for_what_it_holds_that_no_block_has() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut session =
            Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())?;
        session.apply(Edit {
            label: "test".to_owned(),
            ops: serde_json::from_value(json!([
                {"op": "add_page", "id": "$p", "index": 0, "size": {"width": 400, "height": 400}},
                {"op": "add_layer", "id": "$panel", "page": "$p", "index": 0,
                    "layer": {"kind": "panel", "outline": "M0 0 H200 V400 H0 Z"}},
                {"op": "add_layer", "id": "$balloon", "page": "$p", "parent": "$panel", "index": 0,
                    "layer": {"kind": "balloon", "outline": "M10 10 H190 V190 H10 Z"}},
                {"op": "add_layer", "page": "$p", "parent": "$balloon", "index": 0,
                    "layer": {"kind": "block", "source": {"frame": {"box": {
                        "bounds": {"x": 20.0, "y": 20.0, "width": 40.0, "height": 120.0},
                    }}}}},
            ]))?,
        })?;
        let project = session.project();
        let page = project.pages().next().context("a page")?.id;
        let panel = project.page(page)?.layers[0].id;
        let balloon = project.layer(panel)?.children[0].id;
        let layout = |lettering| Layout {
            width: 400,
            height: 400,
            lettering,
            bubbles: Vec::new(),
            panels: Vec::new(),
        };

        let region = RegionWork::new(Rect {
            x: 0,
            y: 0,
            width: 200,
            height: 200,
        });
        let found = layout(vec![
            lettering([20.0, 20.0, 60.0, 140.0]),
            lettering([100.0, 20.0, 140.0, 140.0]),
            lettering([150.0, 150.0, 250.0, 250.0]),
        ]);
        let ops = region.ops(&project, page, measured(&region, found), "test")?;
        session.apply(Edit {
            label: "detect".to_owned(),
            ops,
        })?;
        let added = region.added();
        let [added] = added[..] else {
            bail!("one block added: {added:?}");
        };
        let project = session.project();
        assert_eq!(
            project.parent(added)?.1.map(|layer| layer.id),
            Some(balloon)
        );
        assert_eq!(project.blocks(page)?.len(), 2);

        let region = RegionWork::new(Rect {
            x: 20,
            y: 250,
            width: 100,
            height: 40,
        });
        let ops = region.ops(
            &project,
            page,
            measured(&region, layout(Vec::new())),
            "test",
        )?;
        assert!(ops.is_empty() && region.added().is_empty());
        Ok(())
    }
}
