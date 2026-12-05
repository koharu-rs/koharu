//! The canvas's own drawing over the page, in viewport pixels: the grid,
//! outlines, handles, the marquee, what gestures preview, and the rulers.
//! Callers give page geometry; lines and handles keep their size on screen at
//! any zoom.

use std::{
    collections::{HashMap, hash_map::Entry},
    f64::consts::FRAC_PI_2,
};

use koharu_renderer::{Drawing, Frame, Label};
use koharu_scene::{Projection, Rgba};
use kurbo::{Affine, BezPath, Circle, Line, Point, Rect, RoundedRect, Shape, Stroke, Vec2};
use vello_gpu::peniko::{BlendMode, Color, Compose, Fill, Mix};

use crate::{
    Colors, Grid,
    control::{Control, Handle, Resize},
    draw::color,
    view::View,
};

/// A handle's side, in device-independent pixels.
const HANDLE: f64 = 6.0;

/// How close a level of the grid's lines may come, in device-independent
/// pixels, before it isn't drawn, so the grid never washes the page grey.
const DENSEST: f64 = 8.0;

/// The least distance between a ruler's numbers, in device-independent
/// pixels.
const LABELLED: f64 = 50.0;

/// A ruler number's height, in device-independent pixels.
const MARK: f64 = 9.0;

/// How many ruler numbers stay laid out before they're laid out afresh.
const MARKS: usize = 512;

/// A Story number's height, in device-independent pixels, as the Story
/// panel's.
const NUMBER: f64 = 16.0;

/// How finely a curve is flattened, in viewport pixels.
const TOLERANCE: f64 = 0.1;

pub(crate) struct Overlay<'a, 'g> {
    drawing: &'a mut Drawing<'g>,
    view: &'a View,
    colors: Colors,
}

impl<'a, 'g> Overlay<'a, 'g> {
    pub fn new(drawing: &'a mut Drawing<'g>, view: &'a View, colors: Colors) -> Self {
        Self {
            drawing,
            view,
            colors,
        }
    }

    /// `shape` filled in `color` through `transform`.
    fn filled(&mut self, transform: Affine, color: Color, shape: &impl Shape) {
        let scene = &mut self.drawing.scene;
        scene.set_transform(transform);
        scene.set_fill_rule(Fill::NonZero);
        scene.set_paint(color);
        scene.fill_path(&shape.to_path(TOLERANCE));
    }

    /// `shape`, in viewport pixels, stroked by `stroke` in `color`.
    fn stroked(&mut self, stroke: Stroke, color: Color, shape: &impl Shape) {
        let scene = &mut self.drawing.scene;
        scene.set_transform(Affine::IDENTITY);
        scene.set_stroke(stroke);
        scene.set_paint(color);
        scene.stroke_path(&shape.to_path(TOLERANCE));
    }

    /// A page path outlined a device pixel wide.
    pub fn outline(&mut self, path: &BezPath) {
        let path = self.view.to_screen() * path.clone();
        let selection = color(self.colors.selection);
        self.stroked(Stroke::new(self.view.scale()), selection, &path);
    }

    pub fn control(&mut self, control: &Control) {
        self.outline(control.outline());
    }

    /// When `control`'s text runs past its frame, the overflow mark on the
    /// frame's top-left corner, where Photoshop marks paragraph type that
    /// overflows its box on the lower-right one. Koharu still draws the text
    /// that runs past, so no line goes missing from an export.
    pub fn overflow(&mut self, control: &Control) {
        if control.overflows {
            let at = self.view.to_screen() * control.handle_point(Handle::NorthWest, self.view);
            self.overflow_mark(at);
        }
    }

    /// Photoshop's overflow mark, a plus in a hollow square, centred on `at`
    /// in the viewport.
    fn overflow_mark(&mut self, at: Point) {
        let scale = self.view.scale();
        let side = (HANDLE + 4.0) * scale;
        let square = Rect::from_center_size(at, (side, side));
        let selection = color(self.colors.selection);
        let line = Stroke::new(scale);
        self.filled(Affine::IDENTITY, Color::WHITE, &square);
        self.stroked(line.clone(), selection, &square);
        let arm = side * 0.3;
        let across = Vec2::new(arm, 0.0);
        let down = Vec2::new(0.0, arm);
        self.stroked(
            line.clone(),
            selection,
            &Line::new(at - across, at + across),
        );
        self.stroked(line, selection, &Line::new(at - down, at + down));
    }

    /// What's selected while typing: the selection's colour, faint, over
    /// each of `rects`, which `map` takes from the text to the viewport,
    /// under the glyphs.
    pub fn highlight(&mut self, rects: &[Rect], map: Projection) {
        let tint = color(self.colors.selection).with_alpha(0.3);
        for rect in rects {
            if let Some(quad) = map.map_path(&rect.to_path(TOLERANCE), TOLERANCE) {
                self.filled(Affine::IDENTITY, tint, &quad);
            }
        }
    }

    /// A line of a text being typed, its caret or a baseline: `line`, which
    /// `map` takes to the viewport, a device-independent pixel wide.
    pub fn line(&mut self, line: Line, map: Projection) {
        let selection = color(self.colors.selection);
        if let Some(line) = mapped(line, map) {
            self.stroked(Stroke::new(self.view.scale()), selection, &line);
        }
    }

    /// The input method's composition underlined, as an editor shows it:
    /// under horizontal text and right of a vertical column, a tenth of the
    /// line in from its box, clear of the box's own outline, and thicker
    /// where the input method has selected.
    pub fn composing(&mut self, rects: &[(Rect, bool)], map: Projection, vertical: bool) {
        let selection = color(self.colors.selection);
        for &(rect, selected) in rects {
            let edge = match vertical {
                true => {
                    let x = rect.x1 - rect.width() * 0.1;
                    Line::new((x, rect.y0), (x, rect.y1))
                }
                false => {
                    let y = rect.y1 - rect.height() * 0.1;
                    Line::new((rect.x0, y), (rect.x1, y))
                }
            };
            let width = if selected { 2.0 } else { 1.0 } * self.view.scale();
            if let Some(edge) = mapped(edge, map) {
                self.stroked(Stroke::new(width), selection, &edge);
            }
        }
    }

    /// The page under `tint`, but where `clear` draws, which shows through:
    /// a selected mask or clean-up seen on its own, as Photoshop shows a mask
    /// in its rubylith overlay.
    pub fn isolate(
        &mut self,
        page: Rect,
        tint: Color,
        clear: Option<&Frame>,
    ) -> anyhow::Result<()> {
        let to_screen = self.view.to_screen();
        let area = to_screen * page.to_path(TOLERANCE);
        let viewport = self.view.size().to_rect();
        let scene = &mut self.drawing.scene;
        scene.set_transform(Affine::IDENTITY);
        scene.push_layer(Some(&area), None, None, None, None);
        scene.set_fill_rule(Fill::NonZero);
        scene.set_paint(tint);
        scene.fill_path(&area);
        if let Some(clear) = clear {
            let cut = BlendMode::new(Mix::Normal, Compose::DestOut);
            scene.push_layer(Some(&area), Some(cut), None, None, None);
            clear.paint(to_screen, viewport, self.drawing)?;
            self.drawing.scene.pop_layer();
        }
        self.drawing.scene.pop_layer();
        Ok(())
    }

    /// A text's frame while Story shows: faint, or full and wider when its
    /// entry is pointed at.
    pub fn story_frame(&mut self, control: &Control, pointed: bool) {
        let path = self.view.to_screen() * control.outline().clone();
        let selection = color(self.colors.selection);
        let (width, alpha) = match pointed {
            true => (2.0, 1.0),
            false => (1.0, 0.5),
        };
        let stroke = Stroke::new(width * self.view.scale());
        self.stroked(stroke, selection.with_alpha(alpha), &path);
    }

    /// `control`'s place in reading order in a pill centred on its frame's
    /// top-left corner: filled for dialogue and outlined for a sound effect,
    /// as Story's numbers are, and the overflow mark beside it, where the
    /// pill would hide it, when its text runs past its frame. `label` is the
    /// number laid out in the colour that shows on the pill.
    pub fn story_number(
        &mut self,
        control: &Control,
        label: &Label,
        sfx: bool,
    ) -> anyhow::Result<()> {
        let scale = self.view.scale();
        let corner = self.view.to_screen() * control.corners()[0];
        let text = label.bounds();
        let height = NUMBER * scale;
        let width = ((text.width() + 8.0) * scale).max(height);
        let pill = RoundedRect::from_rect(
            Rect::from_center_size(corner, (width, height)),
            height * 0.5,
        );
        let selection = color(self.colors.selection);
        match sfx {
            true => {
                self.filled(Affine::IDENTITY, Color::WHITE, &pill);
                self.stroked(Stroke::new(scale), selection, &pill);
            }
            false => self.filled(Affine::IDENTITY, selection, &pill),
        }
        let middle = pill.rect().center().to_vec2();
        let at = Affine::translate(middle)
            * Affine::scale(scale)
            * Affine::translate(-text.center().to_vec2());
        label.draw(self.drawing, at)?;
        if control.overflows {
            let side = (HANDLE + 4.0) * scale;
            let beside = Point::new(pill.rect().x1 + 2.0 * scale + side * 0.5, corner.y);
            self.overflow_mark(beside);
        }
        Ok(())
    }

    /// The corner squares of a control resizing by them, and the rotate
    /// handle on its stem; a control resizing by its edges catches them
    /// along its sides, which draw nothing more, as the editor's did.
    pub fn handles(&mut self, control: &Control) {
        let to_screen = self.view.to_screen();
        let selection = color(self.colors.selection);
        let side = HANDLE * self.view.scale();
        let line = Stroke::new(self.view.scale());
        for handle in control.handles() {
            let at = to_screen * control.handle_point(handle, self.view);
            let corner = !matches!(
                handle,
                Handle::North | Handle::East | Handle::South | Handle::West | Handle::Rotate
            );
            if handle == Handle::Rotate {
                let top = to_screen * control.handle_point(Handle::North, self.view);
                self.stroked(line.clone(), selection, &Line::new(top, at));
            } else if !corner && control.resize != Resize::All {
                continue;
            }
            let square = Rect::from_center_size(at, (side, side));
            self.filled(Affine::IDENTITY, selection, &square);
            self.stroked(line.clone(), Color::WHITE, &square);
        }
    }

    /// A frame's page `outline` and its `anchors`, as Photoshop draws a
    /// path's: hollow squares, and the `picked` ones filled.
    pub fn anchors(&mut self, outline: &BezPath, anchors: &[Point], picked: &[usize]) {
        self.outline(outline);
        let to_screen = self.view.to_screen();
        let selection = color(self.colors.selection);
        let side = (HANDLE - 1.0) * self.view.scale();
        let line = Stroke::new(self.view.scale());
        for (index, &anchor) in anchors.iter().enumerate() {
            let square = Rect::from_center_size(to_screen * anchor, (side, side));
            let fill = match picked.contains(&index) {
                true => selection,
                false => Color::WHITE,
            };
            self.filled(Affine::IDENTITY, fill, &square);
            self.stroked(line.clone(), selection, &square);
        }
    }

    /// A selection rectangle over the page, turned with the view.
    pub fn marquee(&mut self, rect: Rect) {
        let path = self.view.to_screen() * rect.to_path(0.1);
        let selection = color(self.colors.selection);
        self.filled(Affine::IDENTITY, selection.with_alpha(0.1), &path);
        self.stroked(Stroke::new(self.view.scale()), selection, &path);
    }

    /// A page path as marching ants, as Photoshop draws a selection's edge:
    /// black dashes over white, a device pixel wide, so it shows on any page.
    pub fn ants(&mut self, path: &BezPath) {
        let path = self.view.to_screen() * path.clone();
        let scale = self.view.scale();
        let dashed = Stroke::new(scale).with_dashes(0.0, [4.0 * scale, 4.0 * scale]);
        self.stroked(Stroke::new(scale), Color::WHITE, &path);
        self.stroked(dashed, Color::BLACK, &path);
    }

    /// A page path outlined in dashes, as a frame being dragged out, and as
    /// Photoshop outlines a paragraph type's box while it's typed.
    pub fn dashed(&mut self, path: &BezPath) {
        let path = self.view.to_screen() * path.clone();
        let scale = self.view.scale();
        let dashed = Stroke::new(scale).with_dashes(0.0, [4.0 * scale, 3.0 * scale]);
        let selection = color(self.colors.selection);
        self.stroked(dashed, selection, &path);
    }

    /// A page path filled through the camera.
    pub fn fill(&mut self, path: &BezPath, tint: Rgba) {
        self.filled(self.view.to_screen(), color(tint), path);
    }

    /// The brush's ring at `at` in the viewport, `diameter` page pixels
    /// across: white on a black ring, so it shows on any page.
    pub fn ring(&mut self, at: Point, diameter: f64) {
        let scale = self.view.scale();
        let radius = diameter * self.view.camera().scale * 0.5;
        let ring = Stroke::new(scale);
        self.stroked(ring.clone(), Color::BLACK, &Circle::new(at, radius + scale));
        self.stroked(ring, Color::WHITE, &Circle::new(at, radius));
    }

    /// `frame` moved by `by` page pixels, showing only through the page path
    /// `clip`, as a clone stamp's stroke shows what it copies.
    pub fn through(&mut self, clip: &BezPath, frame: &Frame, by: Vec2) -> anyhow::Result<()> {
        let to_screen = self.view.to_screen();
        let clip = to_screen * clip.clone();
        let scene = &mut self.drawing.scene;
        scene.set_transform(Affine::IDENTITY);
        scene.set_fill_rule(Fill::NonZero);
        scene.push_layer(Some(&clip), None, None, None, None);
        let viewport = self.view.size().to_rect();
        frame.paint(to_screen * Affine::translate(by), viewport, self.drawing)?;
        self.drawing.scene.pop_layer();
        Ok(())
    }

    /// A cross at the page point `at`, as Photoshop marks the point its
    /// clone stamp copies: white on black, so it shows on any page.
    pub fn crosshair(&mut self, at: Point) {
        let at = self.view.to_screen() * at;
        let (scale, arm) = (self.view.scale(), HANDLE * self.view.scale());
        let mut cross = BezPath::new();
        cross.move_to(at - Vec2::new(arm, 0.0));
        cross.line_to(at + Vec2::new(arm, 0.0));
        cross.move_to(at - Vec2::new(0.0, arm));
        cross.line_to(at + Vec2::new(0.0, arm));
        self.stroked(Stroke::new(3.0 * scale), Color::BLACK, &cross);
        self.stroked(Stroke::new(scale), Color::WHITE, &cross);
    }

    /// `frame` painted through the camera, over what the viewport shows.
    pub fn frame(&mut self, frame: &Frame) -> anyhow::Result<()> {
        frame.paint(
            self.view.to_screen(),
            self.view.size().to_rect(),
            self.drawing,
        )
    }

    /// Photoshop's grid over `page`: a hairline every subdivision, in a grey
    /// that shows on a page in either theme, fainter but at a gridline. A
    /// level whose lines would come closer than `DENSEST` isn't drawn.
    pub fn grid(&mut self, page: Rect, grid: &Grid) {
        let Some(step) = grid.step() else {
            return;
        };
        // Laid out on the camera's axes, before the view's turn, which
        // turns them as it does the page.
        let (camera, turning) = (self.view.camera(), self.view.turning());
        let unturned = turning
            .inverse()
            .transform_rect_bbox(self.view.size().to_rect());
        let shown = page.intersect(camera.inverse() * unturned);
        let densest = DENSEST * self.view.scale();
        if shown.width() <= 0.0
            || shown.height() <= 0.0
            || step * f64::from(grid.subdivisions) * camera.scale < densest
        {
            return;
        }
        let (screen, width) = (camera * shown, hairline(self.view.scale()));
        let Vec2 { x: left, y: top } = camera.translation;
        let across = lines((screen.x0, screen.x1), left, camera.scale, step, width)
            .map(|(index, x)| (index, Rect::new(x, screen.y0, x + width, screen.y1)));
        let down = lines((screen.y0, screen.y1), top, camera.scale, step, width)
            .map(|(index, y)| (index, Rect::new(screen.x0, y, screen.x1, y + width)));
        let every = i64::from(grid.subdivisions);
        let (gridlines, subdivisions): (Vec<_>, Vec<_>) = across
            .chain(down)
            .partition(|(index, _)| index.rem_euclid(every) == 0);
        if step * camera.scale >= densest {
            let faint = Color::from_rgba8(128, 128, 128, 64);
            self.filled(
                turning,
                faint,
                &rects(subdivisions.into_iter().map(|(_, line)| line)),
            );
        }
        let grey = Color::from_rgba8(128, 128, 128, 128);
        self.filled(
            turning,
            grey,
            &rects(gridlines.into_iter().map(|(_, line)| line)),
        );
    }

    /// Photoshop's rulers, `breadth` across, along the viewport's top and
    /// left, in page pixels from the page's top left. A number stands at the
    /// least step of 1, 2, or 5 × 10ⁿ pixels that puts numbers `LABELLED`
    /// apart, with ten ticks to a step, the middle one longer. The left
    /// ruler's numbers read up it. A marker on each follows `pointer`.
    /// `marks` keeps the numbers laid out.
    pub fn rulers(
        &mut self,
        breadth: f64,
        marks: &mut HashMap<i64, Label>,
        pointer: Option<Point>,
    ) -> anyhow::Result<()> {
        let (scale, size, camera) = (self.view.scale(), self.view.size(), self.view.camera());
        let (ink, width) = (color(self.colors.ruler_ink), hairline(scale));
        let grounds = [
            Rect::new(0.0, 0.0, size.width, breadth),
            Rect::new(0.0, 0.0, breadth, size.height),
        ];
        self.filled(Affine::IDENTITY, color(self.colors.ruler), &rects(grounds));
        let edges = [
            Rect::new(0.0, breadth - width, size.width, breadth),
            Rect::new(breadth - width, 0.0, breadth, size.height),
        ];
        self.filled(Affine::IDENTITY, ink.with_alpha(0.3), &rects(edges));
        let step = numbered(LABELLED * scale / camera.scale);
        let (mut ticks, mut numbers) = (Vec::new(), Vec::new());
        for (up, extent, offset) in [
            (false, size.width, camera.translation.x),
            (true, size.height, camera.translation.y),
        ] {
            let tenths = lines((breadth, extent), offset, camera.scale, step / 10.0, width);
            for (index, at) in tenths.filter(|&(_, at)| at >= breadth) {
                let length = match index.rem_euclid(10) {
                    0 => breadth,
                    5 => breadth * 0.5,
                    _ => breadth * 0.25,
                };
                ticks.push(match up {
                    false => Rect::new(at, breadth - length, at + width, breadth),
                    true => Rect::new(breadth - length, at, breadth, at + width),
                });
                if index.rem_euclid(10) == 0 {
                    numbers.push((index / 10 * step as i64, at, up));
                }
            }
        }
        self.filled(Affine::IDENTITY, ink, &rects(ticks));
        if marks.len() > MARKS {
            marks.clear();
        }
        for (value, at, up) in numbers {
            let label = match marks.entry(value) {
                Entry::Occupied(laid) => laid.into_mut(),
                Entry::Vacant(place) => {
                    match Label::new(&value.to_string(), MARK, 400, self.colors.ruler_ink)? {
                        Some(label) => place.insert(label),
                        None => continue,
                    }
                }
            };
            // A device-independent pixel off the ruler's edge, and two past
            // its tick.
            let text = label.bounds();
            let place = match up {
                false => {
                    Affine::translate((at + scale * (2.0 - text.x0), scale * (1.0 - text.y0)))
                        * Affine::scale(scale)
                }
                true => {
                    Affine::translate((scale * (1.0 - text.y0), at + scale * (2.0 + text.x1)))
                        * Affine::scale(scale)
                        * Affine::rotate(-FRAC_PI_2)
                }
            };
            label.draw(self.drawing, place)?;
        }
        if let Some(pointer) = pointer {
            let (x, y) = (crisp(pointer.x, width), crisp(pointer.y, width));
            let markers = [
                (x >= breadth).then(|| Rect::new(x, 0.0, x + width, breadth)),
                (y >= breadth).then(|| Rect::new(0.0, y, breadth, y + width)),
            ];
            let selection = color(self.colors.selection);
            self.filled(
                Affine::IDENTITY,
                selection,
                &rects(markers.into_iter().flatten()),
            );
        }
        Ok(())
    }
}

/// `rects` as one path, to fill at once.
fn rects(rects: impl IntoIterator<Item = Rect>) -> BezPath {
    rects
        .into_iter()
        .flat_map(|rect| rect.path_elements(0.0))
        .collect()
}

/// The lines `step` page pixels apart on one of the viewport's axes, from
/// `span.0` to `span.1` on it, where the page's origin is at `offset` and a
/// page pixel is `zoom` physical ones: each line's index from the origin, and
/// where a hairline `width` wide on it starts.
fn lines(
    span: (f64, f64),
    offset: f64,
    zoom: f64,
    step: f64,
    width: f64,
) -> impl Iterator<Item = (i64, f64)> {
    let index = |at: f64| (at - offset) / (zoom * step);
    (index(span.0).ceil() as i64..=index(span.1).floor() as i64)
        .map(move |index| (index, crisp(index as f64 * step * zoom + offset, width)))
}

/// A hairline's width in whole physical pixels, a device-independent pixel
/// rounded, so it lands on the pixel grid sharp.
fn hairline(scale: f64) -> f64 {
    scale.round().max(1.0)
}

/// Where a hairline `width` wide centred on `at` starts, on a whole pixel.
fn crisp(at: f64, width: f64) -> f64 {
    (at - width * 0.5).round()
}

/// The least of 1, 2, or 5 × 10ⁿ whole page pixels at least `least` long.
fn numbered(least: f64) -> f64 {
    let least = least.max(1.0);
    let power = 10f64.powi(least.log10().floor() as i32);
    [1.0, 2.0, 5.0]
        .into_iter()
        .map(|digit| digit * power)
        .find(|&step| step >= least)
        .unwrap_or(10.0 * power)
}

/// `line` through `map`, which keeps it a line; `None` when an end reaches
/// the horizon.
fn mapped(line: Line, map: Projection) -> Option<Line> {
    Some(Line::new(map.map(line.p0)?, map.map(line.p1)?))
}
