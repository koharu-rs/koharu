//! Each tool's presses and the gestures they start.

pub(crate) mod block;
pub(crate) mod brush;
pub(crate) mod direct;
pub(crate) mod mark;
pub(crate) mod pan;
pub(crate) mod picker;
pub(crate) mod select;
pub(crate) mod text;
pub(crate) mod transform;
pub(crate) mod wand;

use std::f64::consts::PI;

use koharu_scene::{Attributes, Content, Layer, LayerId, NewLayer, Op, Opacity, Page, Ref, Uuid};
use ui_events::keyboard::Modifiers;

/// The angle Shift turns in, as it holds Photoshop's Free Transform and its
/// Rotate View to 15° steps.
pub(crate) const TURN: f64 = PI / 12.0;

/// A new layer of `content` at the top of `holder`, or of `page`, under an id
/// the canvas picks, so it can select the layer with the edit that makes it, as
/// Photoshop and Clip Studio Paint select a layer they make.
pub(crate) fn added(page: &Page, holder: Option<&Layer>, content: Content) -> (LayerId, Op) {
    let top = holder.map_or(&page.layers, |holder| &holder.children).len();
    added_at(page, holder, top, content)
}

/// `added`, at `index` of `holder`'s layers, or `page`'s.
pub(crate) fn added_at(
    page: &Page,
    holder: Option<&Layer>,
    index: usize,
    content: Content,
) -> (LayerId, Op) {
    let id = LayerId(Uuid::now_v7());
    let op = Op::AddLayer {
        id: Some(Ref::from(id)),
        page: Ref::from(page.id),
        parent: holder.map(|holder| Ref::from(holder.id)),
        index,
        layer: Box::new(NewLayer {
            name: String::new(),
            visible: true,
            locked: false,
            opacity: Opacity::OPAQUE,
            blend: None,
            attributes: Attributes::new(),
            content,
        }),
    };
    (id, op)
}

/// Ctrl, or Command on macOS.
pub(crate) fn command(modifiers: Modifiers) -> bool {
    modifiers.ctrl() || modifiers.meta()
}
