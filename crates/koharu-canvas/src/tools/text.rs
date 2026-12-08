//! The text tool's draft: point text at a click, box text over a drag,
//! which typing then fills. The text block tool drags a box with it too.

use koharu_scene::{Bounds, Frame, LanguageIdentifier, RichText, Text, TextStyle};
use kurbo::{Affine, Point, Rect, Shape as _};

use super::transform::snapped;
use crate::{draw::overlay::Overlay, gesture::Context, view::Sample};

/// A drag shorter than this on both sides, in device-independent pixels, is a
/// click, which makes point text, as the editor's was.
const CLICK: f64 = 4.0;

/// A text frame being dragged out, in page points, its corners on the grid
/// while it snaps.
pub(crate) struct Draft {
    start: Point,
    current: Point,
}

impl Draft {
    pub fn new(cx: &Context, sample: Sample) -> Self {
        let start = snapped(cx, &sample);
        Self {
            start,
            current: start,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::from_points(self.start, self.current)
    }

    pub fn moved(&mut self, cx: &Context, samples: &[Sample]) {
        if let Some(last) = samples.last() {
            self.current = snapped(cx, last);
        }
    }

    /// Whether the drag was a click.
    pub fn clicked(&self, cx: &Context) -> bool {
        let (rect, click) = (self.rect(), cx.view.page_length(CLICK));
        rect.width() < click && rect.height() < click
    }

    /// The new text where the drag went: point text at a click, box text
    /// over a drag, empty, for typing to fill and add.
    pub fn text(&self, cx: &Context) -> Text {
        let rect = self.rect();
        let (origin, frame) = match self.clicked(cx) {
            true => (self.start, Frame::Point),
            false => (
                rect.origin(),
                Frame::Box {
                    bounds: Bounds {
                        x: 0.0,
                        y: 0.0,
                        width: rect.width(),
                        height: rect.height(),
                    },
                    fit: Default::default(),
                    anchor: Default::default(),
                },
            ),
        };
        Text {
            content: RichText::default(),
            style: TextStyle::default(),
            frame,
            direction: Default::default(),
            language: LanguageIdentifier::UNKNOWN,
            transform: Affine::translate(origin.to_vec2()).into(),
        }
    }

    pub fn preview(&self, overlay: &mut Overlay) {
        overlay.dashed(&self.rect().to_path(0.1));
    }
}
