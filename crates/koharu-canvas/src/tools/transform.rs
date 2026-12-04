//! Moving, resizing, turning, skewing, and distorting selected layers: the
//! drag, its preview, and the ops it leaves. `transform_layer` moves each
//! kind of layer by its own values, and a text's frame resizes as the
//! scene's own `Frame`.

use cursor_icon::CursorIcon;
use koharu_renderer::Frame;
use koharu_scene::{
    Bounds, Content, Edit, Frame as TextFrame, LayerId, Op, Path, Projection, Ref, Text,
};
use kurbo::{Affine, BezPath, Point, Rect, Vec2};
use serde_json::{Value, json};

use crate::{
    Effect,
    control::{Control, Handle, REACH},
    draw::overlay::Overlay,
    gesture::Context,
    snapshot::Snapshot,
    view::Sample,
};

/// The shortest side a resize leaves, in a layer's own units: a page pixel
/// for every layer the canvas resizes but a scaled image.
const MINIMUM: f64 = 1.0;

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
/// `current` in page points.
pub(crate) struct Transform {
    mode: Mode,
    start: Point,
    current: Point,
    controls: Vec<Control>,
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
        Self {
            mode,
            start,
            current: start,
            controls,
            shaped: Projection::default(),
            mirror: None,
            reach: cx.view.page_length(REACH),
            lifted,
            under,
            drawn,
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

    pub fn moved(&mut self, samples: &[Sample]) {
        let Some(last) = samples.last() else {
            return;
        };
        self.current = last.page;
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
        self.mode.cursor()
    }

    /// The edit the drag leaves, if it changed anything.
    pub fn finish(self, cx: &Context) -> Vec<Effect> {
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
