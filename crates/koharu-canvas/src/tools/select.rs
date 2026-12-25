//! The select tool: a click, a drag of the selection, the marquee, and what
//! the pointer hovers.

use koharu_scene::{Edit, LayerId, Op};
use kurbo::{Affine, Point, Rect, Vec2};

use super::{
    command,
    transform::{Mode, Transform, transformed},
};
use crate::{
    Effect,
    control::{Control, Handle},
    draw::overlay::Overlay,
    gesture::{Context, Gesture, Press},
    selection::Selection,
    view::Sample,
};

/// A press on a handle resizes, turns, skews, or distorts its layer, and one
/// inside a selected layer drags the selection, even one under another
/// layer; a click selects what it hits, toggled with Shift, Ctrl, or
/// Command, and drags the selection; one that hits nothing starts a marquee.
pub(crate) fn press(cx: &Context, sample: Sample) -> Press {
    let page = sample.page;
    if let Some((control, mode)) = grip(cx, sample) {
        let transform = Transform::new(cx, mode, page, vec![control.clone()]);
        return Press::starts(Gesture::Transform(transform));
    }
    let additive = sample.modifiers.shift() || command(sample.modifiers);
    let inside = cx
        .snapshot
        .controls()
        .iter()
        .any(|control| cx.selection.contains(control.layer) && control.contains(page));
    if inside && !additive {
        return Press::starts(drag(cx, cx.selection.ids(), sample));
    }
    let Some(target) = cx.snapshot.hit(page).map(|control| control.layer) else {
        return Press::starts(Gesture::Marquee(Marquee {
            start: page,
            current: page,
            additive,
        }));
    };
    let next = match (additive, cx.selection.contains(target)) {
        (true, _) => cx.selection.toggled(target),
        (false, true) => cx.selection.ids().to_vec(),
        (false, false) => vec![target],
    };
    Press {
        gesture: next.contains(&target).then(|| drag(cx, &next, sample)),
        effects: vec![Effect::Selection(next)],
        anchors: None,
    }
}

/// What a press at `sample` on the single selected control's handles does,
/// as Photoshop's Free Transform does with Ctrl (Command on macOS): a corner
/// or a side resizes and the rotate handle turns; with Ctrl, a corner of a
/// text distorts it, Ctrl+Alt+Shift putting it in perspective, and a side,
/// caught anywhere along it, skews.
pub(crate) fn grip<'a>(cx: &Context<'a>, sample: Sample) -> Option<(&'a Control, Mode)> {
    let control = cx.snapshot.control(cx.selection.single()?)?;
    let (page, modifiers) = (sample.page, sample.modifiers);
    let command = command(modifiers);
    let handle = control.handle_at(page, cx.view);
    let corner = command.then(|| control.corner_at(page, cx.view)).flatten();
    let side = command.then(|| control.side_at(page, cx.view)).flatten();
    let mode = match (handle, corner, side) {
        (Some(Handle::Rotate), ..) => Mode::Rotate,
        (_, Some(corner), _) if modifiers.alt() && modifiers.shift() => Mode::Perspective(corner),
        (_, Some(corner), _) => Mode::Distort(corner),
        (Some(corner), ..) if corner.is_corner() => Mode::Resize(corner),
        (_, _, Some(side)) => Mode::Skew(side),
        (handle, ..) => Mode::Resize(handle?),
    };
    Some((control, mode))
}

/// The layer a click at `page` would select.
pub(crate) fn hover(cx: &Context, page: Point) -> Option<LayerId> {
    cx.snapshot.hit(page).map(|control| control.layer)
}

/// A move of `selection`'s unlocked layers from `sample`, of copies of them
/// while Alt is held, as Photoshop's Move tool copies.
fn drag(cx: &Context, selection: &[LayerId], sample: Sample) -> Gesture {
    let controls = movable(cx, selection).cloned().collect();
    let transform = Transform::new(cx, Mode::Move, sample.page, controls);
    Gesture::Transform(match sample.modifiers.alt() {
        true => transform.copying(),
        false => transform,
    })
}

/// An arrow key's move of the selection `by` page pixels, as Photoshop's
/// Move tool nudges it: the layers a drag takes, in one edit.
pub(crate) fn nudge(cx: &Context, by: Vec2) -> Vec<Effect> {
    let ops: Vec<Op> = movable(cx, cx.selection.ids())
        .map(|control| transformed(control, Affine::translate(by).into()))
        .collect();
    if ops.is_empty() {
        return Vec::new();
    }
    vec![Effect::Edit(Edit {
        label: "move".to_owned(),
        ops,
    })]
}

/// The selected layers a move takes: the unlocked ones the canvas shows.
fn movable<'a>(cx: &Context<'a>, selection: &'a [LayerId]) -> impl Iterator<Item = &'a Control> {
    cx.snapshot
        .controls()
        .iter()
        .filter(move |control| selection.contains(&control.layer) && !control.locked)
}

/// A selection rectangle, from where it started to where it is, in page
/// points.
pub(crate) struct Marquee {
    start: Point,
    current: Point,
    additive: bool,
}

impl Marquee {
    pub fn rect(&self) -> Rect {
        Rect::from_points(self.start, self.current)
    }

    pub fn moved(&mut self, samples: &[Sample]) {
        if let Some(last) = samples.last() {
            self.current = last.page;
        }
    }

    /// What lies wholly inside it, added to the selection when `additive`.
    pub fn finish(self, cx: &Context) -> Vec<Effect> {
        let rect = self.rect();
        let inside: Vec<LayerId> = cx
            .snapshot
            .controls()
            .iter()
            .filter(|control| control.picks && !control.locked && control.inside(rect))
            .map(|control| control.layer)
            .collect();
        let next = match self.additive {
            true => cx.selection.with(inside),
            false => Selection::default().with(inside),
        };
        vec![Effect::Selection(next)]
    }

    pub fn preview(&self, overlay: &mut Overlay) {
        overlay.marquee(self.rect());
    }
}
