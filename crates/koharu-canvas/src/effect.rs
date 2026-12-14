//! What the canvas answers a pointer event with, for the host to carry out
//! or reflect. Pointer input arrives as `ui-events`' W3C pointer events,
//! which the desktop builds from CEF's and the example from winit's.

use koharu_scene::{Edit, LayerId, PageId, Rgba};
use kurbo::TranslateScale;
use serde::Serialize;
use specta::Type;

use crate::Tool;

/// What a gesture did, for the host to act on.
#[derive(Clone, Debug)]
pub enum Effect {
    /// One undo step for the host to apply. A layer it makes comes selected
    /// in the `Selection` that follows it.
    Edit(Edit),
    Selection(Vec<LayerId>),
    Camera(TranslateScale),
    /// The view's turn the rotate view tool asks for, in radians clockwise,
    /// which the canvas applies as it does a camera.
    Turn(f64),
    /// The colour picked, opaque.
    Color(Rgba),
    /// An area to run inpainting on, its pixels and their 8-bit coverage, and
    /// the raster or clean-up the result goes onto.
    Inpaint {
        page: PageId,
        layer: LayerId,
        rect: koharu_scene::Rect,
        mask: Vec<u8>,
    },
    /// The box the text block tool drew, in page pixels, for the host to run
    /// detection in, and the other stages on the blocks it adds there.
    Detect {
        page: PageId,
        rect: koharu_scene::Rect,
    },
    /// The brush diameter Alt and the wheel ask for, in page pixels; the
    /// host owns the brush, and sets it with `Canvas::set_brush`.
    BrushDiameter(f64),
    /// The tool the canvas picked, as a double click on a text with the
    /// select tool picks the type tool; the host shows it, and setting it
    /// back with `Canvas::set_tool` changes nothing.
    Tool(Tool),
    Notice(Notice),
    /// Text for the host's clipboard, copied or cut while typing.
    Copy(String),
    /// Paste while typing: the host gives its clipboard's text to
    /// `Canvas::insert`.
    Paste,
}

/// Why a gesture did nothing, for the app to say in the user's language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum Notice {
    EraserNeedsRaster,
    /// The clone stamp has no source until an Alt-click sets one.
    CloneNeedsSource,
    /// The clone stamp paints only a selected raster, clean-up, or block.
    CloneNeedsLayer,
}
