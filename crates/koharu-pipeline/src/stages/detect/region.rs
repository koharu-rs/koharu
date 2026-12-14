//! Detection in the box the text block tool drew: a block for each lettering
//! there that no block holds, in the balloon or panel under it, and nothing
//! else on the page changes. A box where detection finds no lettering is an
//! empty block itself, for text the detector can't see; one where it finds
//! only what blocks hold gets nothing.

use anyhow::Result;
use koharu_ml::koharu_layout_highres::{Layout, Options};
use koharu_scene::{
    Content, Layer, LayerId, LayerKind, Op, Page, PageId, Project, Rect, Ref, Uuid,
};
use kurbo::{BezPath, Point, Shape as _};
use serde_json::{Value, json};

use super::{
    layers::{Grown, Measured},
    tree,
};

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

/// Keeps the layout's letterings the `drawn` box holds, as `tree::held`
/// takes a block's.
pub(super) fn keep(drawn: Rect, layout: &mut Layout) {
    let drawn = area(drawn);
    layout
        .lettering
        .retain(|lettering| tree::held(lettering.bbox, &[drawn]));
}

/// The ops adding a block for each of the `measured` letterings that no
/// block on the page holds, or the `drawn` box's own where there's none.
pub(super) fn ops(
    drawn: Rect,
    project: &Project,
    page: PageId,
    mut measured: Measured,
    model: &str,
) -> Result<Vec<Op>> {
    let Ok(page) = project.page(page) else {
        return Ok(Vec::new());
    };
    if measured.layout.lettering.is_empty() {
        let Rect { width, height, .. } = drawn;
        let block = json!({
            "kind": "block",
            "source": {
                "frame": {"box": {"bounds": drawn}},
                "direction": if height > width { "vertical" } else { "horizontal" },
            },
        });
        let mask = (drawn, vec![255; width as usize * height as usize]);
        return add(page, block, area(drawn).center(), Some(mask));
    }
    let blocks: Vec<kurbo::Rect> = project
        .blocks(page.id)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(_, block)| block.source.bounds())
        .collect();
    let mut ops = Vec::new();
    // Each goes in at its holder's end, the last first, so they keep their
    // reading order.
    for at in (0..measured.layout.lettering.len()).rev() {
        let [x0, y0, x1, y1] = measured.layout.lettering[at].bbox;
        if tree::held([x0, y0, x1, y1], &blocks) {
            continue;
        }
        let middle = kurbo::Rect::new(x0.into(), y0.into(), x1.into(), y1.into()).center();
        let (block, mask) = measured.block(at, model);
        ops.extend(add(page, block, middle, mask)?);
    }
    Ok(ops)
}

/// The ops adding `block` to `page`, with its `mask`, in the balloon under
/// `middle`, else the panel, else on the page, after what's there.
fn add(page: &Page, block: Value, middle: Point, mask: Option<Grown>) -> Result<Vec<Op>> {
    let holder = [LayerKind::Balloon, LayerKind::Panel]
        .into_iter()
        .find_map(|kind| under(&page.layers, kind, middle));
    let id = LayerId(Uuid::now_v7());
    let mut ops = vec![serde_json::from_value(json!({
        "op": "add_layer",
        "id": id,
        "page": page.id,
        "parent": holder.map(|holder| holder.id),
        "index": holder.map_or(&page.layers, |holder| &holder.children).len(),
        "layer": block,
    }))?];
    if let Some((rect, pixels)) = mask {
        // A block added under its id labels its parts by it.
        let layer = Ref::try_from(format!("${}.mask", id.0)).map_err(anyhow::Error::msg)?;
        ops.push(Op::WritePixels {
            layer,
            rect,
            pixels,
        });
    }
    Ok(ops)
}

/// The page's area `rect` covers.
fn area(rect: Rect) -> kurbo::Rect {
    let Rect {
        x,
        y,
        width,
        height,
    } = rect;
    kurbo::Rect::from_origin_size(
        (f64::from(x), f64::from(y)),
        (f64::from(width), f64::from(height)),
    )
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

    /// Applies what a box drawn at `drawn` adds where detection found
    /// `lettering`, unmeasured, and gives the blocks it added.
    fn detect(
        session: &mut Session,
        drawn: Rect,
        lettering: Vec<Lettering>,
    ) -> Result<Vec<LayerId>> {
        let project = session.project();
        let page = project.pages().next().context("a page")?.id;
        let blocks = |project: &Project| -> Result<Vec<LayerId>> {
            Ok(project
                .blocks(page)?
                .into_iter()
                .map(|(id, _)| id)
                .collect())
        };
        let before = blocks(&project)?;
        let mut layout = Layout {
            width: 400,
            height: 400,
            lettering,
            bubbles: Vec::new(),
            panels: Vec::new(),
        };
        keep(drawn, &mut layout);
        let letterings = layout.lettering.len();
        let measured = Measured {
            masks: layers::masks(&layout, &vec![None; letterings], None),
            typography: vec![None; letterings],
            kernels: vec![None; letterings],
            layout,
        };
        let ops = ops(drawn, &project, page, measured, "test")?;
        session.apply(Edit {
            label: "detect".to_owned(),
            ops,
        })?;
        let mut added = blocks(&session.project())?;
        added.retain(|block| !before.contains(block));
        Ok(added)
    }

    /// A lettering in the box goes in the balloon under it, and one a block
    /// holds or one mostly outside the box gets none; a box with only what a
    /// block holds adds nothing, and one where detection found nothing is a
    /// block itself.
    #[test]
    fn a_box_adds_lettering_no_block_holds_or_itself() -> Result<()> {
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
        let rect = |x, y, width, height| Rect {
            x,
            y,
            width,
            height,
        };
        let parent = |session: &Session, block| -> Result<Option<LayerId>> {
            Ok(session.project().parent(block)?.1.map(|layer| layer.id))
        };

        let held = lettering([20.0, 20.0, 60.0, 140.0]);
        let found = vec![
            held.clone(),
            lettering([100.0, 20.0, 140.0, 140.0]),
            lettering([150.0, 150.0, 250.0, 250.0]),
        ];
        let added = detect(&mut session, rect(0, 0, 200, 200), found)?;
        let [added] = added[..] else {
            bail!("one block added: {added:?}");
        };
        assert_eq!(parent(&session, added)?, Some(balloon));

        let added = detect(&mut session, rect(15, 15, 50, 130), vec![held])?;
        assert!(added.is_empty());

        let drawn = rect(20, 250, 100, 40);
        let added = detect(&mut session, drawn, Vec::new())?;
        let [added] = added[..] else {
            bail!("the drawn block added: {added:?}");
        };
        assert_eq!(parent(&session, added)?, Some(panel));
        let project = session.project();
        let Content::Block(block) = &project.layer(added)?.content else {
            bail!("{added} isn't a block");
        };
        assert_eq!(block.source.bounds(), Some(area(drawn)));
        Ok(())
    }
}
