//! A layer as the canvas handles it: the frame it's hit and outlined by, the
//! handles it offers, and the resize, turn, skew, and distort they make, all
//! in page space.

use cursor_icon::CursorIcon;
use koharu_scene::{LayerId, Projection};
use kurbo::{Affine, BezPath, Line, ParamCurveNearest as _, Point, Rect, Shape as _, Vec2};

use crate::view::View;

/// A handle's reach, in device-independent pixels, as the editor's handles
/// took a 14-pixel square.
pub(crate) const REACH: f64 = 7.0;

/// How far the rotate handle stands above the top, in device-independent
/// pixels.
const ROTATE: f64 = 16.0;

/// A selected layer's handles, clockwise from the top left, and the rotate
/// handle above its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Handle {
    NorthWest,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    Rotate,
}

impl Handle {
    /// The pointer's shape over it, in CSS's names.
    pub fn cursor(self) -> CursorIcon {
        match self {
            Self::NorthWest => CursorIcon::NwResize,
            Self::North => CursorIcon::NResize,
            Self::NorthEast => CursorIcon::NeResize,
            Self::East => CursorIcon::EResize,
            Self::SouthEast => CursorIcon::SeResize,
            Self::South => CursorIcon::SResize,
            Self::SouthWest => CursorIcon::SwResize,
            Self::West => CursorIcon::WResize,
            Self::Rotate => CursorIcon::Alias,
        }
    }

    pub fn is_corner(self) -> bool {
        self.corner().is_some()
    }

    /// Its place among the corners, clockwise from the top left, as
    /// `Control::corners` lists them; `None` for a side or the rotate
    /// handle.
    fn corner(self) -> Option<usize> {
        CORNERS.iter().position(|&corner| corner == self)
    }

    /// Which way it moves its sides: -1 the near one, 1 the far one.
    fn sides(self) -> (i8, i8) {
        match self {
            Self::NorthWest => (-1, -1),
            Self::North => (0, -1),
            Self::NorthEast => (1, -1),
            Self::East => (1, 0),
            Self::SouthEast => (1, 1),
            Self::South => (0, 1),
            Self::SouthWest => (-1, 1),
            Self::West => (-1, 0),
            Self::Rotate => (0, 0),
        }
    }
}

/// Which handles resize a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Resize {
    All,
    /// The corners, and the sides along their length, as a text's frame
    /// resized in the editor; a corner resizes both ways, as one of
    /// Photoshop's paragraph type box does.
    Edges,
    None,
}

/// A layer as the canvas hits, outlines, and transforms it: `local` in the
/// layer's own coordinates, put on the page by `transform`. A block's is its
/// translation's, or its source's without one; its clean-up has its own.
#[derive(Clone, Debug)]
pub(crate) struct Control {
    pub layer: LayerId,
    pub resize: Resize,
    pub rotates: bool,
    pub locked: bool,
    /// Whether a click or a marquee on the canvas picks it; a block's
    /// clean-up is picked only by its button in Layers.
    pub picks: bool,
    /// Whether its text runs past its frame, which its outline marks.
    pub overflows: bool,
    /// Whether Ctrl on a corner distorts it, as only a text can take a
    /// perspective.
    pub distorts: bool,
    local: Rect,
    transform: Projection,
    /// Whether all of `local` lies in front of the horizon, as a frame that
    /// grew past it doesn't; only then does it offer handles.
    whole: bool,
    /// `local` on the page, and its bounds, kept since every pointer move
    /// hit-tests them.
    outline: BezPath,
    bounds: Rect,
}

impl Control {
    pub fn new(
        layer: LayerId,
        local: Rect,
        transform: Projection,
        resize: Resize,
        rotates: bool,
        locked: bool,
    ) -> Self {
        let outline = outline(local, transform);
        Self {
            layer,
            resize,
            rotates,
            locked,
            picks: true,
            overflows: false,
            distorts: false,
            local,
            transform,
            whole: transform.map_rect(local).is_some(),
            bounds: outline.bounding_box(),
            outline,
        }
    }

    pub fn local(&self) -> Rect {
        self.local
    }

    pub fn transform(&self) -> Projection {
        self.transform
    }

    /// Its frame on the page.
    pub fn outline(&self) -> &BezPath {
        &self.outline
    }

    pub fn contains(&self, page: Point) -> bool {
        let Rect { x0, y0, x1, y1 } = self.bounds;
        (x0..=x1).contains(&page.x) && (y0..=y1).contains(&page.y) && self.outline.contains(page)
    }

    /// Picked only from Layers, never by the canvas.
    pub fn unpicked(mut self) -> Self {
        self.picks = false;
        self
    }

    /// `local` on the page; a point past the horizon, of a frame that grew
    /// past it, at the middle of what shows.
    fn page(&self, local: Point) -> Point {
        self.transform
            .map(local)
            .unwrap_or_else(|| self.bounds.center())
    }

    /// Its corners on the page, clockwise from the top left.
    pub fn corners(&self) -> [Point; 4] {
        corners(self.local).map(|corner| self.page(corner))
    }

    /// Whether it lies wholly inside the page rect `rect`.
    pub fn inside(&self, rect: Rect) -> bool {
        rect.contains_rect(self.bounds)
    }

    /// The handles it offers, the rotate handle first.
    pub fn handles(&self) -> Vec<Handle> {
        if self.locked || !self.whole {
            return Vec::new();
        }
        let mut handles = Vec::new();
        if self.rotates {
            handles.push(Handle::Rotate);
        }
        // Corners first, so one is caught before the sides that meet there.
        if self.resize != Resize::None {
            handles.extend([
                Handle::NorthWest,
                Handle::NorthEast,
                Handle::SouthEast,
                Handle::SouthWest,
                Handle::North,
                Handle::East,
                Handle::South,
                Handle::West,
            ]);
        }
        handles
    }

    /// Where `handle` is on the page; the rotate handle stands a fixed
    /// distance on screen above the top.
    pub fn handle_point(&self, handle: Handle, view: &View) -> Point {
        let Rect { x0, y0, x1, y1 } = self.local;
        let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let local = match handle {
            Handle::NorthWest => (x0, y0),
            Handle::North | Handle::Rotate => (cx, y0),
            Handle::NorthEast => (x1, y0),
            Handle::East => (x1, cy),
            Handle::SouthEast => (x1, y1),
            Handle::South => (cx, y1),
            Handle::SouthWest => (x0, y1),
            Handle::West => (x0, cy),
        };
        let point = self.page(local.into());
        if handle != Handle::Rotate {
            return point;
        }
        // Away from the bottom's middle, which a perspective may lean.
        let up = point - self.page(Point::new(cx, y1));
        match up.hypot() > 0.0 {
            true => point + up.normalize() * view.page_length(ROTATE),
            false => point,
        }
    }

    /// The handle at the page point `at`. A side of a control resizing by
    /// its edges is caught along its length.
    pub fn handle_at(&self, at: Point, view: &View) -> Option<Handle> {
        let reach = view.page_length(REACH);
        let [nw, ne, se, sw] = self.corners();
        self.handles().into_iter().find(|&handle| {
            let side = match handle {
                Handle::North => Some(Line::new(nw, ne)),
                Handle::East => Some(Line::new(ne, se)),
                Handle::South => Some(Line::new(se, sw)),
                Handle::West => Some(Line::new(sw, nw)),
                _ => None,
            };
            match (self.resize, side) {
                (Resize::Edges, Some(side)) => side.nearest(at, 1e-6).distance_sq <= reach * reach,
                _ => self.handle_point(handle, view).distance(at) <= reach,
            }
        })
    }

    /// The corner within reach of the page point `at` of a control that
    /// distorts, for a distort or a perspective; the nearer where two are.
    pub fn corner_at(&self, at: Point, view: &View) -> Option<Handle> {
        let Self {
            locked: false,
            whole: true,
            distorts: true,
            ..
        } = self
        else {
            return None;
        };
        let reach = view.page_length(REACH);
        CORNERS
            .into_iter()
            .zip(self.corners())
            .map(|(corner, point)| (corner, point.distance(at)))
            .filter(|&(_, distance)| distance <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(corner, _)| corner)
    }

    /// The side within reach of the page point `at`, anywhere along it, of
    /// a control that turns, for a skew; where two meet, the nearer.
    pub fn side_at(&self, at: Point, view: &View) -> Option<Handle> {
        let Self {
            locked: false,
            whole: true,
            rotates: true,
            ..
        } = self
        else {
            return None;
        };
        let reach = view.page_length(REACH);
        let [nw, ne, se, sw] = self.corners();
        [
            (Handle::North, Line::new(nw, ne)),
            (Handle::East, Line::new(ne, se)),
            (Handle::South, Line::new(se, sw)),
            (Handle::West, Line::new(sw, nw)),
        ]
        .into_iter()
        .map(|(side, line)| (side, line.nearest(at, 1e-6).distance_sq))
        .filter(|&(_, distance)| distance <= reach * reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(side, _)| side)
    }

    /// The page point `page` in its own coordinates; `None` where the map
    /// has no inverse, or past what the horizon leaves of the page.
    fn local_of(&self, page: Point) -> Option<Point> {
        self.transform.inverse()?.map(page)
    }

    /// The page-space skew that drags `side` along itself as the pointer
    /// goes from `from` to `to`, the opposite side staying, as Photoshop's
    /// Free Transform skews from a side: only the drag's part along the
    /// side counts. Nothing for a side that has no length.
    pub fn skew(&self, side: Handle, from: Point, to: Point) -> Projection {
        let Some(inverse) = self.transform.inverse() else {
            return Projection::default();
        };
        let (Some(from), Some(to)) = (inverse.map(from), inverse.map(to)) else {
            return Projection::default();
        };
        let by = to - from;
        let Rect { x0, y0, x1, y1 } = self.local;
        // A shear about the side that stays, taking the dragged one along.
        let (shear, stays) = match side {
            Handle::North => (Affine::skew(by.x / (y0 - y1), 0.0), Vec2::new(0.0, y1)),
            Handle::South => (Affine::skew(by.x / (y1 - y0), 0.0), Vec2::new(0.0, y0)),
            Handle::West => (Affine::skew(0.0, by.y / (x0 - x1)), Vec2::new(x1, 0.0)),
            Handle::East => (Affine::skew(0.0, by.y / (x1 - x0)), Vec2::new(x0, 0.0)),
            _ => return Projection::default(),
        };
        // Nothing, exactly, for no drag: the map and its inverse would leave
        // a click rounding error to write.
        let local = Affine::translate(stays) * shear * Affine::translate(-stays);
        match local.is_finite() && local != Affine::IDENTITY {
            true => self.transform * local.into() * inverse,
            false => Projection::default(),
        }
    }

    /// The page-space map that takes it onto `quad`, its corners clockwise
    /// from the top left on the page, as a distort or a perspective puts
    /// them. `None` for a quad turned inside out, or one with a corner
    /// nearer the line between its neighbours than `reach`, or than it is
    /// now if it's nearer already: a corner that near is all but on a side
    /// or on another corner, too close to grab apart, and the map onto so
    /// flat a quad crushes the text toward one side.
    pub fn onto(&self, quad: [Point; 4], reach: f64) -> Option<Projection> {
        let now = offsets(self.corners());
        let turn = now[0].signum();
        let margin = now
            .iter()
            .fold(reach, |margin, &offset| margin.min(offset * turn));
        if !offsets(quad).iter().all(|&offset| offset * turn >= margin) {
            return None;
        }
        Some(Projection::rect_onto(self.local, quad)? * self.transform.inverse()?)
    }

    /// Its corners on the page with `corner` dragged `by`, as Photoshop's
    /// Distort drags one alone.
    pub fn distorted(&self, corner: Handle, by: Vec2) -> [Point; 4] {
        let mut corners = self.corners();
        if let Some(index) = corner.corner() {
            corners[index] += by;
        }
        corners
    }

    /// The corner a perspective from `corner` moves the mirror way: the
    /// other end of the side that meets there that the drag `by` runs more
    /// along.
    pub fn mirror(&self, corner: Handle, by: Vec2) -> Option<Handle> {
        let index = corner.corner()?;
        let corners = self.corners();
        let run = |other: usize| along(corners[other] - corners[index], by).hypot();
        let [next, previous] = [(index + 1) % 4, (index + 3) % 4];
        let other = match run(next) >= run(previous) {
            true => next,
            false => previous,
        };
        Some(CORNERS[other])
    }

    /// Its corners on the page with `corner` dragged `by` along its side to
    /// `mirror`, which goes the mirror way, as Photoshop's Perspective drags
    /// one: the side narrows or widens about its middle.
    pub fn in_perspective(&self, corner: Handle, mirror: Handle, by: Vec2) -> [Point; 4] {
        let mut corners = self.corners();
        let (Some(index), Some(other)) = (corner.corner(), mirror.corner()) else {
            return corners;
        };
        let part = along(corners[other] - corners[index], by);
        corners[index] += part;
        corners[other] -= part;
        corners
    }

    /// The frame a resize from `handle` gives it with the pointer at the
    /// page point `to`: the opposite side or corner stays, as the editor's
    /// `resizeFrame` kept it, and no side gets shorter than `minimum`.
    pub fn resize_to(&self, handle: Handle, to: Point, minimum: f64) -> Rect {
        let Some(at) = self.local_of(to) else {
            return self.local;
        };
        let Rect {
            mut x0,
            mut y0,
            mut x1,
            mut y1,
        } = self.local;
        let (dx, dy) = handle.sides();
        match dx {
            1 => x1 = at.x.max(x0 + minimum),
            -1 => x0 = at.x.min(x1 - minimum),
            _ => {}
        }
        match dy {
            1 => y1 = at.y.max(y0 + minimum),
            -1 => y0 = at.y.min(y1 - minimum),
            _ => {}
        }
        Rect::new(x0, y0, x1, y1)
    }

    /// The turn about its centre that takes the pointer from `from` to `to`,
    /// as the editor's `rotateFrame` turned.
    pub fn turn(&self, from: Point, to: Point) -> Affine {
        self.angle(from, to).map_or(Affine::IDENTITY, |angle| {
            Affine::rotate_about(angle, self.center())
        })
    }

    /// The pointer at `to` moved about its centre so the turn from `from`
    /// leaves its top side at a multiple of `step` radians on the page, and
    /// a text set at a slant turns back level.
    pub fn turned_to_step(&self, from: Point, to: Point, step: f64) -> Point {
        let Some(angle) = self.angle(from, to) else {
            return to;
        };
        let [nw, ne, ..] = self.corners();
        let top = (ne - nw).atan2();
        let stepped = ((top + angle) / step).round() * step - top;
        Affine::rotate_about(stepped, self.center()) * from
    }

    /// Its centre on the page.
    fn center(&self) -> Point {
        self.page(self.local.center())
    }

    /// The angle about its centre from `from` to `to`; `None` when either is
    /// on the centre, which gives no direction.
    fn angle(&self, from: Point, to: Point) -> Option<f64> {
        let center = self.center();
        let (from, to) = (from - center, to - center);
        (from.hypot() > 1e-6 && to.hypot() > 1e-6).then(|| from.cross(to).atan2(from.dot(to)))
    }

    /// Whether its sides run along the page's axes: it isn't skewed or
    /// distorted, and it's level or turned a quarter.
    pub fn upright(&self) -> bool {
        self.transform.affine().is_some_and(|affine| {
            let [a, b, c, d, ..] = affine.as_coeffs();
            let level = |value: f64| value.abs() < 1e-9;
            (level(b) && level(c)) || (level(a) && level(d))
        })
    }

    /// It carried along the page-space map `by`.
    pub fn moved(&self, by: Projection) -> Self {
        self.rebuilt(self.local, by * self.transform)
    }

    /// It with the frame `local`.
    pub fn with_local(&self, local: Rect) -> Self {
        self.rebuilt(local, self.transform)
    }

    fn rebuilt(&self, local: Rect, transform: Projection) -> Self {
        let rebuilt = Self::new(
            self.layer,
            local,
            transform,
            self.resize,
            self.rotates,
            self.locked,
        );
        Self {
            picks: self.picks,
            overflows: self.overflows,
            distorts: self.distorts,
            ..rebuilt
        }
    }
}

/// The corners, clockwise from the top left, as `Control::corners` lists
/// them.
const CORNERS: [Handle; 4] = [
    Handle::NorthWest,
    Handle::NorthEast,
    Handle::SouthEast,
    Handle::SouthWest,
];

/// `local`'s outline on the page through `map`: a polygon, as a projective
/// map keeps lines straight, of its corners however foreshortened, or for
/// a frame that grew past the horizon, of what's in front, cut first where
/// it crosses.
fn outline(local: Rect, map: Projection) -> BezPath {
    if let Some(affine) = map.affine() {
        return affine * local.to_path(0.1);
    }
    let corners = corners(local);
    let ws = corners.map(|corner| map.w(corner));
    // A corner's `w` only says how foreshortened it is until one crosses:
    // then the cut stops short of the horizon, which lies at infinity on the
    // page.
    let floor = match ws.iter().all(|&w| w > f64::EPSILON) {
        true => 0.0,
        false => ws.iter().copied().fold(0.0, f64::max) * 1e-3,
    };
    let mut kept = Vec::new();
    for index in 0..4 {
        let next = (index + 1) % 4;
        let (a, b, wa, wb) = (corners[index], corners[next], ws[index], ws[next]);
        if wa >= floor {
            kept.push(a);
        }
        if (wa >= floor) != (wb >= floor) {
            kept.push(a.lerp(b, (floor - wa) / (wb - wa)));
        }
    }
    let mut points = kept.into_iter().filter_map(|point| map.map(point));
    let mut path = BezPath::new();
    if let Some(first) = points.next() {
        path.move_to(first);
        points.for_each(|point| path.line_to(point));
        path.close_path();
    }
    path
}

/// The part of `by` along `side`; none along a side with no length.
fn along(side: Vec2, by: Vec2) -> Vec2 {
    match side.hypot2() > 0.0 {
        true => side * (by.dot(side) / side.hypot2()),
        false => Vec2::ZERO,
    }
}

/// How far each of `quad`'s corners stands off the line between its
/// neighbours, signed by the way the quad turns there: all one sign for a
/// convex quad, and not a number where the neighbours meet.
fn offsets(quad: [Point; 4]) -> [f64; 4] {
    [0, 1, 2, 3].map(|index| {
        let (previous, next) = (quad[(index + 3) % 4], quad[(index + 1) % 4]);
        let across = next - previous;
        across.cross(quad[index] - previous) / across.hypot()
    })
}

/// `rect`'s corners, clockwise from the top left.
fn corners(rect: Rect) -> [Point; 4] {
    let Rect { x0, y0, x1, y1 } = rect;
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(Point::from)
}
