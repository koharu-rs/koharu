//! Moving, resizing, turning, skewing, and distorting selected layers: the
//! drag, its preview, and the ops it leaves. `transform_layer` moves each
//! kind of layer by its own values, and a text's frame resizes as the
//! scene's own `Frame`. A move and a resize snap to the grid, and Shift
//! turns in steps.

use std::f64::consts::PI;

use cursor_icon::CursorIcon;
use koharu_renderer::Frame;
use koharu_scene::{
    Bounds, Content, Edit, Frame as TextFrame, LayerId, Op, Path, Projection, Ref, Text, Uuid,
};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _, Vec2};
use serde_json::{Value, json};

use crate::{
    Effect,
    control::{Control, Handle, REACH},
    draw::overlay::Overlay,
    gesture::Context,
    snapshot::Snapshot,
    tools::command,
    view::Sample,
};

/// The shortest side a resize leaves, in a layer's own units: a page pixel
/// for every layer the canvas resizes but a scaled image.
pub(crate) const MINIMUM: f64 = 1.0;

/// How near a gridline a drag snaps to it, in device-independent pixels, as
/// Photoshop snaps within 8 pixels.
const SNAP: f64 = 8.0;

/// The angle Shift turns a layer in, as it holds Photoshop's Free Transform
/// to 15° steps.
const TURN: f64 = PI / 12.0;

/// What a drag on selected layers does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Move,
    Resize(Handle),
    Rotate,
    /// A side dragged along itself.
    Skew(Handle),
    /// A corner dragged on its own.
    Distort(Handle),
    /// A corner dragged along a side, the side's other corner going the
    /// mirror way.
    Perspective(Handle),
}

impl Mode {
    /// The pointer's shape while it runs, or over the handle that starts
    /// it: a skew's runs along its side, and a distort's or a perspective's
    /// moves, as CSS has no cursor of either.
    pub fn cursor(self) -> CursorIcon {
        match self {
            Self::Move => CursorIcon::Default,
            Self::Resize(handle) => handle.cursor(),
            Self::Rotate => Handle::Rotate.cursor(),
            Self::Skew(Handle::North | Handle::South) => CursorIcon::EwResize,
            Self::Skew(_) => CursorIcon::NsResize,
            Self::Distort(_) | Self::Perspective(_) => CursorIcon::Move,
        }
    }

    /// The history's name for the edit it leaves.
    fn label(self) -> &'static str {
        match self {
            Self::Move => "move",
            Self::Resize(_) => "resize",
            Self::Rotate => "rotate",
            Self::Skew(_) => "skew",
            Self::Distort(_) => "distort",
            Self::Perspective(_) => "perspective",
        }
    }
}

/// Selected layers dragged, by their body or one's handle, from `start` to
/// `current` in page points: the pointer, or where snapping or Shift's steps
/// put it.
pub(crate) struct Transform {
    mode: Mode,
    start: Point,
    current: Point,
    controls: Vec<Control>,
    /// The controls' bounds on the page when the drag started, whose sides
    /// and middle a move snaps to the grid.
    bounds: Rect,
    /// What a distort or a perspective does to its one control so far: the
    /// last drag that left its corners a quad `Control::onto` takes.
    shaped: Projection,
    /// The corner a perspective moves the mirror way, once the drag has
    /// gone past `reach`: it holds for the rest of the drag, so the quad
    /// doesn't jump from one side's trapezoid to the other's.
    mirror: Option<Handle>,
    /// A handle's reach on the page when the drag started.
    reach: f64,
    /// What a drag but a resize lifts out of the page, made once when it
    /// starts: the layers, the frame without them, and each one's own
    /// drawing beside the control it follows.
    lifted: Vec<LayerId>,
    under: Option<Frame>,
    drawn: Vec<(usize, Frame)>,
    /// Whether the move copies its layers, as Alt held at its press does
    /// with Photoshop's Move tool: the originals stay where they are.
    copies: bool,
}

impl Transform {
    pub fn new(cx: &Context, mode: Mode, start: Point, controls: Vec<Control>) -> Self {
        let frame = cx.snapshot.frame();
        let drawn: Vec<(usize, Frame)> = match mode {
            Mode::Resize(_) => Vec::new(),
            _ => controls
                .iter()
                .enumerate()
                .filter_map(|(index, control)| {
                    // A block draws only its translation, so one without has
                    // nothing to lift; a clean-up isn't in the layer tree.
                    let content = cx.snapshot.layer(control.layer).map(|layer| &layer.content);
                    let drawn = match content {
                        Some(Content::Block(_)) => frame.translation(control.layer),
                        _ => frame.layer(control.layer),
                    };
                    drawn.map(|drawn| (index, drawn.cropped()))
                })
                .collect(),
        };
        let lifted: Vec<LayerId> = drawn
            .iter()
            .map(|(index, _)| controls[*index].layer)
            .collect();
        let under = (!lifted.is_empty()).then(|| frame.without(&lifted));
        let bounds = controls
            .iter()
            .map(|control| control.outline().bounding_box())
            .reduce(|all, bounds| all.union(bounds))
            .unwrap_or_default();
        Self {
            mode,
            start,
            current: start,
            controls,
            bounds,
            shaped: Projection::default(),
            mirror: None,
            reach: cx.view.page_length(REACH),
            lifted,
            under,
            drawn,
            copies: false,
        }
    }

    /// The move as a copy, which leaves the originals on the page.
    pub fn copying(self) -> Self {
        Self {
            copies: true,
            under: None,
            ..self
        }
    }

    pub fn current(&self) -> Point {
        self.current
    }

    pub fn lifted(&self) -> &[LayerId] {
        &self.lifted
    }

    pub fn under(&self) -> Option<&Frame> {
        self.under.as_ref()
    }

    pub fn moved(&mut self, cx: &Context, samples: &[Sample]) {
        let Some(last) = samples.last() else {
            return;
        };
        let snap = Snap::of(cx, last);
        let first = self.controls.first();
        self.current = match (self.mode, snap) {
            (Mode::Move, _) => carried(cx, self.bounds, self.start, last),
            // A side a resize drags goes where the pointer goes, on the
            // page's axes while the layer's sides run along them.
            (Mode::Resize(_), Some(snap)) if first.is_some_and(Control::upright) => {
                snap.point(last.page)
            }
            (Mode::Rotate, _) if last.modifiers.shift() => first.map_or(last.page, |control| {
                control.turned_to_step(self.start, last.page, TURN)
            }),
            _ => last.page,
        };
        let by = self.current - self.start;
        // Nothing, exactly, back where the drag started: the corners solved
        // again would leave a click rounding error to write.
        if by == Vec2::ZERO {
            self.shaped = Projection::default();
            return;
        }
        let Some(control) = self.controls.first() else {
            return;
        };
        let quad = match self.mode {
            Mode::Distort(corner) => control.distorted(corner, by),
            Mode::Perspective(corner) => {
                let Some(mirror) = self.mirror.or_else(|| control.mirror(corner, by)) else {
                    return;
                };
                if by.hypot() > self.reach {
                    self.mirror = Some(mirror);
                }
                control.in_perspective(corner, mirror, by)
            }
            _ => return,
        };
        if let Some(shaped) = control.onto(quad, self.reach) {
            self.shaped = shaped;
        }
    }

    pub fn cursor(&self) -> CursorIcon {
        match self.copies {
            true => CursorIcon::Copy,
            false => self.mode.cursor(),
        }
    }

    /// The edit the drag leaves, if it changed anything.
    pub fn finish(self, cx: &Context) -> Vec<Effect> {
        if self.copies {
            return self.copied();
        }
        let ops: Vec<Op> = match self.mode {
            Mode::Resize(handle) => self
                .controls
                .iter()
                .filter_map(|control| {
                    let local = control.resize_to(handle, self.current, MINIMUM);
                    (local != control.local())
                        .then(|| resized(cx.snapshot, control, local))
                        .flatten()
                })
                .collect(),
            _ => self
                .controls
                .iter()
                .filter_map(|control| {
                    let by = self.by(control);
                    (by != Projection::default()).then(|| transformed(control, by))
                })
                .collect(),
        };
        if ops.is_empty() {
            return Vec::new();
        }
        vec![Effect::Edit(Edit {
            label: self.mode.label().to_owned(),
            ops,
        })]
    }

    /// The edit a copying move leaves: each layer duplicated above itself and
    /// the copy carried where the drag went, the copies selected, as
    /// Photoshop's Move tool leaves them; nothing for a click.
    fn copied(&self) -> Vec<Effect> {
        if self.current == self.start {
            return Vec::new();
        }
        let mut ops = Vec::new();
        let mut copies = Vec::new();
        for control in &self.controls {
            let mut copy = control.clone();
            copy.layer = LayerId(Uuid::now_v7());
            ops.push(Op::DuplicateLayer {
                layer: Ref::from(control.layer),
                id: Some(Ref::from(copy.layer)),
                index: None,
            });
            ops.push(transformed(&copy, self.by(control)));
            copies.push(copy.layer);
        }
        vec![
            Effect::Edit(Edit {
                label: "duplicate_layers".to_owned(),
                ops,
            }),
            Effect::Selection(copies),
        ]
    }

    /// The controls, where the drag puts them.
    pub fn dragged(&self) -> Vec<Control> {
        self.controls
            .iter()
            .map(|control| match self.mode {
                Mode::Resize(handle) => {
                    control.with_local(control.resize_to(handle, self.current, MINIMUM))
                }
                _ => control.moved(self.by(control)),
            })
            .collect()
    }

    /// Each lifted layer's own drawing, where the drag takes it.
    pub fn preview(&self, overlay: &mut Overlay) -> anyhow::Result<()> {
        for (index, own) in &self.drawn {
            overlay.frame(&own.transformed(self.by(&self.controls[*index])))?;
        }
        Ok(())
    }

    /// What the drag does to `control` so far, in page space; nothing for a
    /// resize, which changes its frame instead.
    fn by(&self, control: &Control) -> Projection {
        match self.mode {
            Mode::Move => Affine::translate(self.current - self.start).into(),
            Mode::Rotate => control.turn(self.start, self.current).into(),
            Mode::Skew(side) => control.skew(side, self.start, self.current),
            Mode::Distort(_) | Mode::Perspective(_) => self.shaped,
            Mode::Resize(_) => Projection::default(),
        }
    }
}

/// The grid's lines a drag snaps to: one every `step` page pixels from the
/// page's top left, caught within `reach`.
#[derive(Clone, Copy, Debug)]
struct Snap {
    step: f64,
    reach: f64,
}

impl Snap {
    /// While the grid shows and snaps, but not while `sample` holds Ctrl or
    /// Command, as Photoshop's Move tool lets go of snapping while Ctrl is.
    fn of(cx: &Context, sample: &Sample) -> Option<Self> {
        let grid = cx.grid;
        if !grid.shown || !grid.snap || command(sample.modifiers) {
            return None;
        }
        Some(Self {
            step: grid.step()?,
            reach: cx.view.page_length(SNAP),
        })
    }

    /// The least shift on one axis that puts one of `values` on a line
    /// within reach; none without one.
    fn by(self, values: &[f64]) -> f64 {
        values
            .iter()
            .map(|&value| (value / self.step).round() * self.step - value)
            .filter(|shift| shift.abs() <= self.reach)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(0.0)
    }

    /// `point` with each axis on its nearest line within reach.
    fn point(self, point: Point) -> Point {
        Point::new(point.x + self.by(&[point.x]), point.y + self.by(&[point.y]))
    }
}

/// Where a move of `bounds` pressed at `start` takes `sample`'s page point:
/// along the nearest axis or diagonal while Shift is held, as Photoshop's
/// moves keep to 45° steps; otherwise the moved bounds' nearest side or
/// middle on each axis on the grid's lines while it snaps.
pub(crate) fn carried(cx: &Context, bounds: Rect, start: Point, sample: &Sample) -> Point {
    if sample.modifiers.shift() {
        return start + stepped(sample.page - start);
    }
    let Some(snap) = Snap::of(cx, sample) else {
        return sample.page;
    };
    let moved = bounds + (sample.page - start);
    let Point { x, y } = moved.center();
    sample.page
        + Vec2::new(
            snap.by(&[moved.x0, x, moved.x1]),
            snap.by(&[moved.y0, y, moved.y1]),
        )
}

/// `by` along the nearest of the axes and the diagonals: an axis within
/// 22.5° of it, a diagonal otherwise, half its two sides along each.
fn stepped(by: Vec2) -> Vec2 {
    let (across, down) = (by.x.abs(), by.y.abs());
    let tan = std::f64::consts::FRAC_PI_8.tan();
    if down <= across * tan {
        Vec2::new(by.x, 0.0)
    } else if across <= down * tan {
        Vec2::new(0.0, by.y)
    } else {
        let along = (across + down) / 2.0;
        Vec2::new(along.copysign(by.x), along.copysign(by.y))
    }
}

/// `sample`'s page point, on the grid's nearest lines while it snaps.
pub(crate) fn snapped(cx: &Context, sample: &Sample) -> Point {
    Snap::of(cx, sample).map_or(sample.page, |snap| snap.point(sample.page))
}

/// The op that carries `control`'s layer along `by`, a page-space map. A
/// picture, which can't turn, moves by whole pixels, as the scene takes it.
pub(crate) fn transformed(control: &Control, by: Projection) -> Op {
    let by = match (control.rotates, by.affine()) {
        (false, Some(affine)) => Affine::translate(affine.translation().round()).into(),
        _ => by,
    };
    Op::TransformLayer {
        layer: Ref::from(control.layer),
        transform: by,
    }
}

/// The op that gives `control` the frame `local` in its own coordinates,
/// for a resize; `None` for what doesn't resize. Text resizes its frame
/// without scaling its type, as Photoshop resizes a paragraph's box; an
/// image or a shape is stretched.
pub(crate) fn resized(snapshot: &Snapshot, control: &Control, local: Rect) -> Option<Op> {
    let stretch = map(control.local(), local);
    let layer = Ref::from(control.layer);
    let content = &snapshot.layer(control.layer)?.content;
    if let Content::Image(_) | Content::Shape(_) = content {
        let page = control.transform() * stretch.into() * control.transform().inverse()?;
        return Some(Op::TransformLayer {
            layer,
            transform: page,
        });
    }
    let (lettering, text) = Lettering::of(content)?;
    Some(Op::UpdateLayer {
        layer,
        patch: lettering.patch(frame(text, local, stretch)?),
    })
}

/// Where a layer's drawn text lives among its values: a text layer's own, a
/// block's translation, or a block's source while it has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lettering {
    Text,
    Translation,
    Source,
}

impl Lettering {
    pub fn of(content: &Content) -> Option<(Self, &Text)> {
        match content {
            Content::Text(text) => Some((Self::Text, text)),
            Content::Block(block) => Some(match &block.translation {
                Some(text) => (Self::Translation, text),
                None => (Self::Source, &block.source),
            }),
            _ => None,
        }
    }

    /// The layer's patch giving that text `frame`.
    pub fn patch(self, frame: Value) -> Value {
        match self {
            Self::Text => json!({"frame": frame}),
            Self::Translation => json!({"translation": {"frame": frame}}),
            Self::Source => json!({"source": {"frame": frame}}),
        }
    }
}

/// `text`'s frame resized to `local`: a box takes it as its bounds, and a
/// path is stretched onto it.
fn frame(text: &Text, local: Rect, stretch: Affine) -> Option<Value> {
    let mut frame = text.frame.clone();
    match &mut frame {
        TextFrame::Box { bounds, .. } => {
            *bounds = Bounds {
                x: local.x0,
                y: local.y0,
                width: local.width(),
                height: local.height(),
            };
        }
        TextFrame::Path { path, .. } => {
            let mut outline = BezPath::from_svg(path.as_str()).ok()?;
            outline.apply_affine(stretch);
            *path = Path::try_from(outline.to_svg()).ok()?;
        }
        TextFrame::Point => return None,
    }
    serde_json::to_value(frame).ok()
}

/// The affine taking `from` onto `to`.
fn map(from: Rect, to: Rect) -> Affine {
    Affine::translate(to.origin().to_vec2())
        * Affine::scale_non_uniform(to.width() / from.width(), to.height() / from.height())
        * Affine::translate(-from.origin().to_vec2())
}
