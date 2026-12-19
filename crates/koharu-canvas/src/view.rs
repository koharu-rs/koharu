//! Where the page shows: the canvas's place in the window, its scale factor,
//! the rulers along its top and left, and the camera from page points to the
//! viewport's physical pixels, with the editor's pan and zoom and the turn
//! Photoshop's Rotate View gives the canvas. Pointer events become page points
//! here, and nowhere else.

use kurbo::{Affine, Point, Rect, Size, TranslateScale, Vec2};
use serde::Serialize;
use specta::Type;
use ui_events::{
    keyboard::Modifiers,
    pointer::{PointerInfo, PointerState, PointerType},
};

/// The smallest and largest zoom, as the editor's canvas allowed.
const ZOOM: (f64, f64) = (0.02, 16.0);

/// How much of the page stays in view, in device-independent pixels.
const OVERLAP: f64 = 100.0;

/// The rulers' breadth along the viewport's top and left, in
/// device-independent pixels.
const RULER: f64 = 16.0;

/// A pointer event's place, as the canvas uses it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sample {
    /// The page point under the pointer.
    pub page: Point,
    /// The pointer in the viewport's physical pixels, for what follows the
    /// screen rather than the page: a pan, and the brush ring.
    pub screen: Point,
    pub modifiers: Modifiers,
    /// The press's click count: 2 for a double click.
    pub clicks: u8,
    /// How much of the brush's size a stroke takes here, from 0 to 1: a
    /// pen's pressure, and all of it from a mouse or a touch.
    pub pressure: f64,
}

/// Where the page shows, for the interface over the canvas: a page point `p`
/// sits at `p * zoom + (x, y)` in device-independent pixels from the
/// viewport's corner, turned `turn` degrees clockwise about
/// `(about_x, about_y)`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
pub struct Camera {
    pub zoom: f64,
    pub x: f64,
    pub y: f64,
    pub turn: f64,
    pub about_x: f64,
    pub about_y: f64,
}

pub(crate) struct View {
    /// Where the canvas sits in the window, in physical pixels.
    viewport: Rect,
    /// Physical pixels to a device-independent one.
    scale: f64,
    camera: TranslateScale,
    /// How far the view turns the page clockwise about the middle of what
    /// shows it, in radians, over the camera, as Photoshop's Rotate View
    /// turns the canvas and not the page.
    turn: f64,
    /// Whether the camera follows the viewport's size, until the user moves
    /// it.
    fitted: bool,
    page: Size,
    /// Whether the rulers take the viewport's top and left, which the page
    /// then shows beside.
    rulers: bool,
}

impl Default for View {
    fn default() -> Self {
        Self {
            viewport: Rect::ZERO,
            scale: 1.0,
            camera: TranslateScale::default(),
            turn: 0.0,
            fitted: true,
            page: Size::ZERO,
            rulers: false,
        }
    }
}

impl View {
    /// Moves or resizes the canvas in the window; whether anything changed.
    pub fn set_viewport(&mut self, viewport: Rect, scale: f64) -> bool {
        if viewport == self.viewport && scale == self.scale {
            return false;
        }
        self.viewport = viewport;
        self.scale = scale;
        if self.fitted {
            self.fit();
        }
        true
    }

    /// The shown page's size; `refit` for another page.
    pub fn set_page(&mut self, page: Size, refit: bool) {
        self.page = page;
        if refit {
            self.fit();
        }
    }

    /// Shows or hides the rulers; a fitted page fits what they leave.
    pub fn set_rulers(&mut self, rulers: bool) {
        self.rulers = rulers;
        if self.fitted {
            self.fit();
        }
    }

    /// The rulers' breadth in physical pixels, while they show.
    pub fn ruler(&self) -> Option<f64> {
        self.rulers.then_some(RULER * self.scale)
    }

    /// Whether `screen`, in the viewport, is on a ruler.
    pub fn on_ruler(&self, screen: Point) -> bool {
        self.ruler()
            .is_some_and(|ruler| screen.x < ruler || screen.y < ruler)
    }

    pub fn camera(&self) -> TranslateScale {
        self.camera
    }

    pub fn turn(&self) -> f64 {
        self.turn
    }

    pub fn set_turn(&mut self, turn: f64) {
        self.turn = turn;
    }

    /// The camera in device-independent pixels, while the viewport shows a
    /// page.
    pub fn placement(&self) -> Option<Camera> {
        let about = self.middle();
        match self.viewport.is_zero_area() || self.page.is_zero_area() {
            true => None,
            false => Some(Camera {
                zoom: self.camera.scale / self.scale,
                x: self.camera.translation.x / self.scale,
                y: self.camera.translation.y / self.scale,
                turn: self.turn.to_degrees(),
                about_x: about.x / self.scale,
                about_y: about.y / self.scale,
            }),
        }
    }

    /// Zooms about the centre of what shows the page to `zoom`
    /// device-independent pixels a page pixel, as a zoom slider does.
    pub fn zoom_to(&mut self, zoom: f64) {
        let factor = zoom * self.scale / self.camera.scale;
        self.set_camera(self.zoomed(self.area().center(), factor));
    }

    /// Moves the camera, kept so some of the page stays in view.
    pub fn set_camera(&mut self, camera: TranslateScale) {
        self.camera = self.clamped(camera);
        self.fitted = false;
    }

    /// Moves the camera so `bounds`, on the page, sit in the middle of what
    /// shows it, unless all of them show already.
    pub fn reveal(&mut self, bounds: Rect) {
        if !self
            .area()
            .contains_rect(self.to_screen().transform_rect_bbox(bounds))
        {
            let by = self.middle() - self.camera * bounds.center();
            self.set_camera(TranslateScale::new(
                self.camera.translation + by,
                self.camera.scale,
            ));
        }
    }

    /// The page contained in what shows it and centred, kept so as the
    /// viewport changes until the camera moves.
    pub fn fit(&mut self) -> TranslateScale {
        let area = self.area();
        self.camera = match area.is_zero_area() || self.page.is_zero_area() {
            true => TranslateScale::default(),
            false => {
                let zoom = (area.width() / self.page.width)
                    .min(area.height() / self.page.height)
                    .max(f64::EPSILON);
                TranslateScale::new(
                    area.origin().to_vec2()
                        + (area.size().to_vec2() - self.page.to_vec2() * zoom) * 0.5,
                    zoom,
                )
            }
        };
        self.fitted = true;
        self.camera
    }

    /// What of the viewport shows the page, in its physical pixels: all of
    /// it but the rulers.
    fn area(&self) -> Rect {
        let (size, ruler) = (self.size(), self.ruler().unwrap_or(0.0));
        Rect::new(
            ruler.min(size.width),
            ruler.min(size.height),
            size.width,
            size.height,
        )
    }

    /// The camera zoomed by `factor` about `at` in the viewport, which
    /// stays where it is, within the zoom's range.
    pub fn zoomed(&self, at: Point, factor: f64) -> TranslateScale {
        let zoom = (self.camera.scale * factor).clamp(ZOOM.0, ZOOM.1);
        TranslateScale::from_scale_about(zoom / self.camera.scale, self.unturned(at)) * self.camera
    }

    /// The middle of what shows the page, which the view turns about.
    pub fn middle(&self) -> Point {
        self.area().center()
    }

    /// The view's turn, about its middle.
    pub fn turning(&self) -> Affine {
        Affine::rotate_about(self.turn, self.middle())
    }

    /// `by` in the viewport as the camera has it, before the view's turn.
    pub fn unturned_by(&self, by: Vec2) -> Vec2 {
        (Affine::rotate(-self.turn) * by.to_point()).to_vec2()
    }

    /// `screen` in the viewport as the camera has it, before the view's
    /// turn, where a pan and a zoom work.
    pub fn unturned(&self, screen: Point) -> Point {
        self.turning().inverse() * screen
    }

    /// A pointer's state, in window pixels, as the canvas uses it.
    pub fn sample(&self, pointer: &PointerInfo, state: &PointerState) -> Sample {
        let screen = state.physical_point() - self.viewport.origin().to_vec2();
        Sample {
            page: self.page_point(screen),
            screen,
            modifiers: state.modifiers,
            clicks: state.count,
            pressure: match pointer.pointer_type {
                PointerType::Pen => f64::from(state.pressure),
                _ => 1.0,
            },
        }
    }

    /// The page point the viewport shows at `screen`.
    pub fn page_point(&self, screen: Point) -> Point {
        self.camera.inverse() * self.unturned(screen)
    }

    /// `dip` device-independent pixels on screen, in page units.
    pub fn page_length(&self, dip: f64) -> f64 {
        dip * self.scale / self.camera.scale
    }

    /// From page points to the viewport's physical pixels.
    pub fn to_screen(&self) -> Affine {
        self.turning() * Affine::from(self.camera)
    }

    pub fn size(&self) -> Size {
        self.viewport.size()
    }

    /// Where the canvas sits in the window, in physical pixels.
    pub fn viewport(&self) -> Rect {
        self.viewport
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// `camera` kept so 100 device-independent pixels of the page stay in
    /// what shows it; a page too small for that on an axis is centred on it.
    fn clamped(&self, camera: TranslateScale) -> TranslateScale {
        let overlap = OVERLAP * self.scale;
        let axis = |offset: f64, start: f64, end: f64, page: f64| {
            let (min, max) = (start + overlap - page * camera.scale, end - overlap);
            match min <= max {
                true => offset.clamp(min, max),
                false => start + (end - start - page * camera.scale) * 0.5,
            }
        };
        let (area, page) = (self.area(), self.page);
        TranslateScale::new(
            Vec2::new(
                axis(camera.translation.x, area.x0, area.x1, page.width),
                axis(camera.translation.y, area.y0, area.y1, page.height),
            ),
            camera.scale,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zooming_keeps_the_point_under_the_cursor_still() {
        let view = View {
            camera: TranslateScale::new(Vec2::new(50.0, 30.0), 1.0),
            ..View::default()
        };
        let at = Point::new(400.0, 300.0);
        let zoomed = view.zoomed(at, 2.0);
        assert_eq!(zoomed.scale, 2.0);
        assert_eq!(zoomed.inverse() * at, view.camera.inverse() * at);
        assert_eq!(view.zoomed(at, 1e6).scale, 16.0);
        assert_eq!(view.zoomed(at, 1e-6).scale, 0.02);
    }

    #[test]
    fn a_clamped_camera_keeps_a_hundred_pixels_of_the_page_in_view() {
        let mut view = View::default();
        view.set_viewport(Rect::new(0.0, 0.0, 1000.0, 800.0), 1.5);
        view.set_page(Size::new(2000.0, 3000.0), false);
        view.set_camera(TranslateScale::new(Vec2::new(5000.0, -9000.0), 1.0));
        assert_eq!(
            view.camera().translation,
            Vec2::new(1000.0 - 150.0, 150.0 - 3000.0)
        );
    }
}
