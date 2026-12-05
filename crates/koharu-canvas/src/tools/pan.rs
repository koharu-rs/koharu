//! Moving the view: the pan gesture, the wheel, pinch, and the view's turn.
//! Each answers the camera or the turn it wants, which the canvas applies.

use std::f64::consts::{PI, TAU};

use kurbo::{Point, TranslateScale, Vec2};
use ui_events::ScrollDelta;

use super::command;
use crate::{
    Effect,
    gesture::Context,
    view::{Sample, View},
};

/// The angle Shift turns the view in, as it holds Photoshop's Rotate View
/// to 15° steps.
const TURN: f64 = PI / 12.0;

/// How far Alt and a notch of the wheel change the brush, in page pixels,
/// as the editor's did.
const BRUSH_STEP: f64 = 4.0;

/// How far a device-independent pixel of wheel zooms, as the editor's
/// canvas zoomed: `exp(-Δy × 0.0015)`.
const WHEEL_ZOOM: f64 = 0.0015;

/// A wheel's line, in device-independent pixels, as browsers count it.
const LINE: f64 = 100.0;

/// The camera dragged from where it was when the pointer was at `from` in
/// the viewport, which moves with the camera; both before the view's turn.
pub(crate) struct Pan {
    from: Point,
    camera: TranslateScale,
}

impl Pan {
    pub fn new(sample: Sample, view: &View) -> Self {
        Self {
            from: view.unturned(sample.screen),
            camera: view.camera(),
        }
    }

    pub fn moved(&self, view: &View, samples: &[Sample]) -> Vec<Effect> {
        samples
            .last()
            .map(|last| Effect::Camera(self.camera + (view.unturned(last.screen) - self.from)))
            .into_iter()
            .collect()
    }
}

/// The view turned as the pointer goes round its middle, from the turn it
/// had at the press, as Photoshop's Rotate View turns the canvas; Shift keeps
/// it to 15° steps.
pub(crate) struct Turn {
    middle: Point,
    /// The pointer's angle about the middle at the press.
    from: f64,
    turn: f64,
}

impl Turn {
    pub fn new(sample: Sample, view: &View) -> Self {
        let middle = view.middle();
        Self {
            middle,
            from: (sample.screen - middle).atan2(),
            turn: view.turn(),
        }
    }

    pub fn moved(&self, samples: &[Sample]) -> Vec<Effect> {
        let Some(last) = samples.last() else {
            return Vec::new();
        };
        let turn = self.turn + (last.screen - self.middle).atan2() - self.from;
        let turn = match last.modifiers.shift() {
            true => (turn / TURN).round() * TURN,
            false => turn,
        };
        // Within half a turn either way, so a full one comes back to 0.
        vec![Effect::Turn((turn + PI).rem_euclid(TAU) - PI)]
    }
}

/// The wheel pans, by a line or a page as a browser scrolls one; with Ctrl
/// or Command it zooms about the pointer, and with Alt and a brush tool it
/// steps the brush.
pub(crate) fn wheel(cx: &Context, sample: Sample, delta: ScrollDelta) -> Vec<Effect> {
    let line = LINE * cx.view.scale();
    let page = cx.view.size();
    let pixels = delta.to_pixel_delta((line, line).into(), (page.width, page.height).into());
    let delta = Vec2::new(pixels.x, pixels.y);
    let modifiers = sample.modifiers;
    if modifiers.alt() && cx.tool.is_brush() {
        if delta.y == 0.0 {
            return Vec::new();
        }
        let size = cx.snapshot.size();
        let step = if delta.y < 0.0 {
            BRUSH_STEP
        } else {
            -BRUSH_STEP
        };
        let diameter = (cx.brush.diameter + step).clamp(1.0, size.width.max(size.height).max(1.0));
        return vec![Effect::BrushDiameter(diameter)];
    }
    let camera = match command(modifiers) {
        true => cx.view.zoomed(
            sample.screen,
            (-delta.y / cx.view.scale() * WHEEL_ZOOM).exp(),
        ),
        false => {
            let delta = match modifiers.shift() && delta.x == 0.0 {
                true => Vec2::new(delta.y, 0.0),
                false => delta,
            };
            cx.view.camera() - cx.view.unturned_by(delta)
        }
    };
    vec![Effect::Camera(camera)]
}

/// A pinch zooms by `1 + delta` about where it is.
pub(crate) fn pinch(cx: &Context, sample: Sample, delta: f32) -> Vec<Effect> {
    vec![Effect::Camera(
        cx.view.zoomed(sample.screen, 1.0 + f64::from(delta)),
    )]
}
