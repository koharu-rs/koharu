//! The text block tool: a block over the box a drag draws, for a text
//! detection missed.

use koharu_scene::{Edit, Layer, LayerId, LayerKind, Op, Rect, Ref};
use kurbo::{Point, Shape as _};
use serde_json::json;

use super::{added, text::Draft};
use crate::{Effect, gesture::Context};

/// The step adding the block: its source's frame and its mask are the box,
/// and it goes where `add` puts it. A click adds none.
pub(crate) fn finish(draft: &Draft, cx: &Context) -> anyhow::Result<Vec<Effect>> {
    let (size, drawn) = (cx.snapshot.size(), draft.rect());
    let Some(rect) =
        Rect::covering(drawn, size.width as u32, size.height as u32).filter(|_| !draft.clicked(cx))
    else {
        return Ok(Vec::new());
    };
    let pixels = vec![255; rect.width as usize * rect.height as usize];
    let (id, edit) = add(cx, rect, pixels, drawn.center())?;
    Ok(vec![Effect::Edit(edit), Effect::Selection(vec![id])])
}

/// The step adding a block for text detection missed: its source's frame is
/// `rect`, its mask `pixels` over it, a byte a pixel, and it goes in the
/// balloon under `middle`, else in the panel, else on the page. The text
/// block tool adds one over a box drawn, and the canvas one over the area the
/// marquee and the lasso marked.
pub(crate) fn add(
    cx: &Context,
    rect: Rect,
    pixels: Vec<u8>,
    middle: Point,
) -> anyhow::Result<(LayerId, Edit)> {
    let page = cx.snapshot.page();
    let content = serde_json::from_value(json!({
        "kind": "block",
        "source": {
            "frame": {"box": {"bounds": rect}},
            "direction": if rect.height > rect.width { "vertical" } else { "horizontal" },
        },
    }))?;
    let holder = [LayerKind::Balloon, LayerKind::Panel]
        .into_iter()
        .find_map(|kind| under(cx, &page.layers, kind, middle));
    let (id, add) = added(page, holder, content);
    let mask = Op::WritePixels {
        layer: Ref::try_from(format!("${}.mask", id.0)).map_err(anyhow::Error::msg)?,
        rect,
        pixels,
    };
    let edit = Edit {
        label: "add_text".to_owned(),
        ops: vec![add, mask],
    };
    Ok((id, edit))
}

/// The topmost unlocked layer of `kind` whose outline holds `at`.
fn under<'l>(cx: &Context, layers: &'l [Layer], kind: LayerKind, at: Point) -> Option<&'l Layer> {
    layers
        .iter()
        .rev()
        .filter(|layer| !layer.locked)
        .find_map(|layer| {
            under(cx, &layer.children, kind, at).or_else(|| {
                let outline = cx.snapshot.outline(layer.id);
                (layer.kind() == kind && outline.is_some_and(|outline| outline.contains(at)))
                    .then_some(layer)
            })
        })
}
