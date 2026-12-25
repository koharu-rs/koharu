//! Values that layers hold: geometry, paths, blending, and text frames.

use kurbo::{BezPath, PathEl};
use nalgebra::{Matrix3, SMatrix, SVector, Vector3};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::Rgba;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Offset {
    pub x: i32,
    pub y: i32,
}

impl From<Offset> for kurbo::Vec2 {
    fn from(offset: Offset) -> Self {
        Self::new(f64::from(offset.x), f64::from(offset.y))
    }
}

/// A pixel rectangle, for pixel writes and reads.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    /// The pixels `rect` touches on a `width` by `height` page; `None` when
    /// it touches none.
    #[must_use]
    pub fn covering(rect: kurbo::Rect, width: u32, height: u32) -> Option<Self> {
        let x0 = rect.x0.floor().max(0.0) as u32;
        let y0 = rect.y0.floor().max(0.0) as u32;
        let x1 = (rect.x1.ceil().max(0.0) as u32).min(width);
        let y1 = (rect.y1.ceil().max(0.0) as u32).min(height);
        (x1 > x0 && y1 > y0).then(|| Self {
            x: x0 as i32,
            y: y0 as i32,
            width: x1 - x0,
            height: y1 - y0,
        })
    }

    /// Page pixels in the own coordinates of a layer at `offset`.
    #[must_use]
    pub fn within(self, offset: Offset) -> Self {
        Self {
            x: self.x - offset.x,
            y: self.y - offset.y,
            ..self
        }
    }
}

impl From<Rect> for kurbo::Rect {
    fn from(rect: Rect) -> Self {
        Self::from_origin_size(
            (f64::from(rect.x), f64::from(rect.y)),
            (f64::from(rect.width), f64::from(rect.height)),
        )
    }
}

/// A rectangle in page pixels, for text frames.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl From<Bounds> for kurbo::Rect {
    fn from(bounds: Bounds) -> Self {
        Self::new(
            bounds.x,
            bounds.y,
            bounds.x + bounds.width,
            bounds.y + bounds.height,
        )
    }
}

/// A 2D affine `[[a, b, c], [d, e, f]]`, mapping `(x, y)` to
/// `(a x + b y + c, d x + e y + f)`, like Figma's `relativeTransform`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(transparent)]
pub struct Transform(pub [[f64; 3]; 2]);

impl Default for Transform {
    fn default() -> Self {
        Self([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]])
    }
}

impl From<Transform> for kurbo::Affine {
    fn from(Transform([[a, b, c], [d, e, f]]): Transform) -> Self {
        Self::new([a, d, b, e, c, f])
    }
}

impl From<kurbo::Affine> for Transform {
    fn from(affine: kurbo::Affine) -> Self {
        let [a, b, c, d, e, f] = affine.as_coeffs();
        Self([[a, c, e], [b, d, f]])
    }
}

/// A text's map onto the page: an affine, as `Transform`, or one with
/// Skia's perspective row `[g, h, i]` after it.
// It takes `(x, y)` to `((a x + b y + c) / w, (d x + e y + f) / w)` with
// `w = g x + h y + i`; where `w` isn't positive lies past its horizon and
// draws nothing. The doc stays short: agents' tools carry it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(try_from = "Vec<[f64; 3]>", into = "Vec<[f64; 3]>")]
#[specta(type = Vec<[f64; 3]>)]
pub struct Projection(Matrix3<f64>);

impl Projection {
    /// It, or why a layer can't hold it: its values are finite, and its
    /// last row isn't zero, which would put everything past its horizon.
    pub(crate) fn checked(self) -> Result<Self, String> {
        let m = &self.0;
        if !m.iter().all(|value| value.is_finite()) {
            return Err("a map's values aren't all finite".to_owned());
        }
        if m[(2, 0)] == 0.0 && m[(2, 1)] == 0.0 && m[(2, 2)] == 0.0 {
            return Err("a map whose last row is zero puts everything past its horizon".to_owned());
        }
        Ok(self)
    }

    /// It as an affine; `None` with a perspective.
    #[must_use]
    pub fn affine(&self) -> Option<kurbo::Affine> {
        let m = &self.0;
        (m[(2, 0)] == 0.0 && m[(2, 1)] == 0.0).then(|| {
            kurbo::Affine::new([
                m[(0, 0)],
                m[(1, 0)],
                m[(0, 1)],
                m[(1, 1)],
                m[(0, 2)],
                m[(1, 2)],
            ])
        })
    }

    /// `w` at `point`: positive in front of the horizon.
    #[must_use]
    pub fn w(&self, point: kurbo::Point) -> f64 {
        let m = &self.0;
        m[(2, 0)] * point.x + m[(2, 1)] * point.y + m[(2, 2)]
    }

    /// Where `point` lands; `None` at or past the horizon.
    #[must_use]
    pub fn map(&self, point: kurbo::Point) -> Option<kurbo::Point> {
        let mapped = self.0 * Vector3::new(point.x, point.y, 1.0);
        (mapped.z > f64::EPSILON)
            .then(|| kurbo::Point::new(mapped.x / mapped.z, mapped.y / mapped.z))
    }

    /// The box of `rect`'s corners mapped, which holds all of `rect` when
    /// they're in front, as a projective map keeps lines straight; `None`
    /// when one reaches the horizon.
    #[must_use]
    pub fn map_rect(&self, rect: kurbo::Rect) -> Option<kurbo::Rect> {
        let [first, rest @ ..] = [
            (rect.x0, rect.y0),
            (rect.x1, rect.y0),
            (rect.x1, rect.y1),
            (rect.x0, rect.y1),
        ]
        .map(|corner| self.map(corner.into()));
        let first = first?;
        rest.into_iter()
            .try_fold(kurbo::Rect::from_points(first, first), |bounds, corner| {
                Some(bounds.union_pt(corner?))
            })
    }

    /// `path` mapped: an affine maps it exactly, and a perspective maps it
    /// flattened to `tolerance` in its own units, as lines bend under one.
    /// `None` when any of it reaches the horizon.
    #[must_use]
    pub fn map_path(&self, path: &BezPath, tolerance: f64) -> Option<BezPath> {
        if let Some(affine) = self.affine() {
            return Some(affine * path.clone());
        }
        let mut mapped = BezPath::new();
        let mut inside = true;
        kurbo::flatten(path.iter(), tolerance, |element| {
            let element = match element {
                PathEl::MoveTo(point) => self.map(point).map(PathEl::MoveTo),
                PathEl::LineTo(point) => self.map(point).map(PathEl::LineTo),
                PathEl::ClosePath => Some(PathEl::ClosePath),
                _ => None,
            };
            match element {
                Some(element) => mapped.push(element),
                None => inside = false,
            }
        });
        inside.then_some(mapped)
    }

    /// Its inverse; `None` when it has none.
    #[must_use]
    pub fn inverse(&self) -> Option<Self> {
        self.0.try_inverse().map(|inverse| Self(canonical(inverse)))
    }

    /// The map that takes `rect`'s corners, clockwise from its top left, onto
    /// `quad`'s, with the whole of `rect` in front of the horizon; `None` for
    /// a quad that isn't convex, or one too thin to solve.
    #[must_use]
    pub fn rect_onto(rect: kurbo::Rect, quad: [kurbo::Point; 4]) -> Option<Self> {
        if rect.width() <= 0.0 || rect.height() <= 0.0 || !convex(quad) {
            return None;
        }
        // Solved from the unit square, whose top left takes `i = 1`, so a
        // rect far from its own origin solves as well as one at it: each
        // corner `(x, y)` onto `(u, v)` gives `a x + b y + c - g x u - h y u
        // = u`, and the same for `v`.
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let (mut rows, mut targets) = (Vec::with_capacity(8), Vec::with_capacity(8));
        for ((x, y), to) in square.into_iter().zip(quad) {
            let (u, v) = (to.x, to.y);
            rows.extend([
                [x, y, 1.0, 0.0, 0.0, 0.0, -x * u, -y * u],
                [0.0, 0.0, 0.0, x, y, 1.0, -x * v, -y * v],
            ]);
            targets.extend([u, v]);
        }
        let solved = SMatrix::<f64, 8, 8>::from_row_iterator(rows.into_iter().flatten())
            .lu()
            .solve(&SVector::<f64, 8>::from_iterator(targets))?;
        let [a, b, c, d, e, f, g, h] = solved.into();
        let onto = Self(Matrix3::new(a, b, c, d, e, f, g, h, 1.0));
        let square = kurbo::Affine::scale_non_uniform(1.0 / rect.width(), 1.0 / rect.height())
            * kurbo::Affine::translate(-rect.origin().to_vec2());
        let projection = onto * Self::from(square);
        projection.map_rect(rect).map(|_| projection)
    }
}

/// `matrix` scaled to its canonical form: an affine's last row `[0, 0, 1]`,
/// a perspective's `i` at ±1 where it isn't 0. Only an affine's scale may
/// be negative: it has no horizon to keep the front of.
fn canonical(matrix: Matrix3<f64>) -> Matrix3<f64> {
    let (g, h, i) = (matrix[(2, 0)], matrix[(2, 1)], matrix[(2, 2)]);
    let scale = match (g == 0.0 && h == 0.0, i) {
        (_, 0.0) => 1.0,
        (true, i) => i,
        (false, i) => i.abs(),
    };
    matrix / scale
}

/// Whether `quad` turns the same way at every corner.
fn convex(quad: [kurbo::Point; 4]) -> bool {
    let turns = [0, 1, 2, 3].map(|index| {
        let [a, b, c] = [0, 1, 2].map(|step| quad[(index + step) % 4]);
        (b - a).cross(c - b)
    });
    turns.iter().all(|&turn| turn > 0.0) || turns.iter().all(|&turn| turn < 0.0)
}

impl Default for Projection {
    fn default() -> Self {
        Self(Matrix3::identity())
    }
}

impl TryFrom<Vec<[f64; 3]>> for Projection {
    type Error = String;

    fn try_from(rows: Vec<[f64; 3]>) -> Result<Self, String> {
        let [[a, b, c], [d, e, f], [g, h, i]] = match rows[..] {
            [first, second] => [first, second, [0.0, 0.0, 1.0]],
            [first, second, third] => [first, second, third],
            _ => return Err(format!("a map has 2 or 3 rows, not {}", rows.len())),
        };
        Self(canonical(Matrix3::new(a, b, c, d, e, f, g, h, i))).checked()
    }
}

/// An affine's two rows, or all three with a perspective.
impl From<Projection> for Vec<[f64; 3]> {
    fn from(Projection(m): Projection) -> Self {
        let row = |row: usize| [m[(row, 0)], m[(row, 1)], m[(row, 2)]];
        match m[(2, 0)] == 0.0 && m[(2, 1)] == 0.0 {
            true => vec![row(0), row(1)],
            false => vec![row(0), row(1), row(2)],
        }
    }
}

impl From<kurbo::Affine> for Projection {
    fn from(affine: kurbo::Affine) -> Self {
        let [a, b, c, d, e, f] = affine.as_coeffs();
        Self(Matrix3::new(a, c, e, b, d, f, 0.0, 0.0, 1.0))
    }
}

impl From<Transform> for Projection {
    fn from(transform: Transform) -> Self {
        Self::from(kurbo::Affine::from(transform))
    }
}

/// `self` after `other`, as `Affine`'s product composes.
impl std::ops::Mul for Projection {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self(canonical(self.0 * other.0))
    }
}

/// SVG path data.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(try_from = "String")]
#[specta(type = String)]
pub struct Path(String);

impl TryFrom<String> for Path {
    type Error = String;

    fn try_from(s: String) -> Result<Self, String> {
        kurbo::BezPath::from_svg(&s).map_err(|e| format!("invalid path data: {e}"))?;
        Ok(Self(s))
    }
}

impl Path {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&Path> for kurbo::BezPath {
    fn from(path: &Path) -> Self {
        Self::from_svg(&path.0).expect("a path parses, as it did when it was made")
    }
}

/// An opacity, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(try_from = "f32", into = "f32")]
#[specta(transparent)]
pub struct Opacity(f32);

impl Opacity {
    pub const OPAQUE: Self = Self(1.0);
}

impl Default for Opacity {
    fn default() -> Self {
        Self::OPAQUE
    }
}

impl TryFrom<f32> for Opacity {
    type Error = String;

    fn try_from(opacity: f32) -> Result<Self, String> {
        if (0.0..=1.0).contains(&opacity) {
            Ok(Self(opacity))
        } else {
            Err(format!("an opacity of {opacity} isn't between 0 and 1"))
        }
    }
}

impl From<Opacity> for f32 {
    fn from(opacity: Opacity) -> Self {
        opacity.0
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Blend {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Hue,
    Saturation,
    Color,
    Luminosity,
    /// Containers only: children blend with what is below the container.
    PassThrough,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FillRule {
    #[default]
    NonZero,
    EvenOdd,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
    Justify,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MaskMode {
    #[default]
    Add,
    Subtract,
    Intersect,
}

/// How a box's text meets the box.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    /// Text that would overflow shrinks just enough to fit, down to half its
    /// size.
    #[default]
    Shrink,
    /// The set size always.
    None,
    /// The box keeps its inline size, and its block size follows the text,
    /// growing away from its anchor.
    Grow,
    /// Text grows or shrinks to the largest size the box holds, as
    /// Publisher's Best Fit fills its text box: it shrinks as `Shrink` does
    /// down to half its size, and then on until it fits.
    Best,
}

/// How a path's text meets the path: as a box's, but a path never grows.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PathFit {
    #[default]
    Shrink,
    None,
    Best,
}

/// Where the lines sit along a frame's block axis, which follows the writing
/// direction.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    #[default]
    Start,
    Center,
    End,
}

/// Where a text lays out. Externally tagged, so a merge patch switches
/// variants by clearing the old one: `{"frame": {"path": {...}, "box": null}}`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Frame {
    /// Point text: the line grows as it is typed.
    #[default]
    Point,
    /// Paragraph text wrapping inside a box, in the text's own coordinates.
    Box {
        bounds: Bounds,
        #[serde(default)]
        fit: Fit,
        #[serde(default)]
        anchor: Anchor,
    },
    /// Text filling a closed path, in the text's own coordinates.
    Path {
        path: Path,
        #[serde(default)]
        fit: PathFit,
        #[serde(default)]
        anchor: Anchor,
        /// The air between the text and the path in ems, as CSS's
        /// `shape-padding: 1em`, so it shrinks with the text.
        #[serde(default = "one_em", deserialize_with = "inset")]
        #[specta(type = f64)]
        inset: f64,
    },
}

impl Frame {
    /// A path frame's inset unless one is given: Comicraft's letter width of
    /// air.
    pub const DEFAULT_INSET: f64 = 1.0;
}

fn one_em() -> f64 {
    Frame::DEFAULT_INSET
}

/// An inset, which as CSS's `shape-padding` can't be negative.
fn inset<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
    let inset = f64::deserialize(deserializer)?;
    if inset >= 0.0 {
        Ok(inset)
    } else {
        Err(serde::de::Error::custom(format!(
            "an inset of {inset} is negative"
        )))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stroke {
    pub color: Rgba,
    pub width: f64,
}
