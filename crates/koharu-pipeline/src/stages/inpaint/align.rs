//! A model's drawing moved onto the window it redrew. Qwen-Image redraws the
//! whole window a little scaled and shifted, a few pixels by the window's
//! edge, so its fill met the scan's lines with a step at the mask's contour,
//! one way on one side of the window and the other way on the other. The
//! motion is measured where the drawing should match the window, away from
//! the mask, as one affine map for the window, which held all but a few
//! tenths of a pixel of it on the windows measured, and the drawing is warped
//! by it. A drawing that already sits on the window, as FLUX.3's does, comes
//! back as it was.
//!
//! The map is fitted by Gauss-Newton steps, coarse to fine, on images
//! normalised to their local contrast so an edit's tone shift doesn't read as
//! motion, with each pixel weighted down by how badly it matches, so what the
//! model changed rather than moved doesn't pull the fit.

use image::{GrayImage, ImageBuffer, Luma, RgbImage, imageops};
use imageproc::{
    distance_transform::Norm,
    geometric_transformations::{Border, Interpolation, warp_with},
    morphology::dilate,
};

type Field = ImageBuffer<Luma<f32>, Vec<f32>>;

/// An affine displacement in pixels, `[a, b, c, d, e, f]` moving a pixel at
/// `x`, `y` by `a x + b y + c` across and `d x + e y + f` down, with `x` and
/// `y` measured from the window's centre in half its longer side.
type Motion = [f64; 6];

/// How far from the mask a pixel must be to count as one the drawing should
/// match.
const CLEAR: u8 = 8;
/// The reach of the local contrast the images are normalised to, as a
/// Gaussian's sigma.
const CONTRAST: f32 = 4.0;
/// The grey levels of spread below which a patch counts as flat, so paper's
/// noise doesn't read as detail.
const FLAT: f32 = 16.0;
/// The shorter side below which no coarser level is made.
const COARSEST: u32 = 32;
/// Gauss-Newton steps at each level, at most.
const STEPS: usize = 12;
/// A mismatch, in local contrast, past which a pixel counts as one the model
/// changed rather than moved.
const CHANGED: f32 = 1.0;
/// The share of the mismatch away from the mask a warp must remove to be
/// worth making.
const GAIN: f32 = 0.05;
/// The most a warp may move a pixel, past which the fit has locked onto
/// something else.
const FARTHEST: f64 = 24.0;

/// `drawn` warped onto `window`, as measured away from `mask`, or as it came
/// when it already sits there.
pub(super) fn aligned(window: &RgbImage, drawn: &RgbImage, mask: &GrayImage) -> RgbImage {
    let Some(motion) = measured(window, drawn, mask) else {
        return drawn.clone();
    };
    let frame = Frame::of(window.width(), window.height(), 1.0);
    warp_with(
        drawn,
        |x, y| {
            let [across, down] = frame.displacement(&motion, x, y);
            (x + across, y + down)
        },
        Interpolation::Bilinear,
        Border::Replicate,
    )
}

/// The motion taking `window`'s pixels to `drawn`'s, or `None` when moving
/// `drawn` by it wouldn't bring it closer.
fn measured(window: &RgbImage, drawn: &RgbImage, mask: &GrayImage) -> Option<Motion> {
    let (width, height) = window.dimensions();
    if width.min(height) < 4 * COARSEST {
        return None;
    }
    let near = dilate(mask, Norm::LInf, CLEAR);
    let kept = Field::from_fn(width, height, |x, y| {
        Luma([if near.get_pixel(x, y).0[0] == 0 {
            1.0
        } else {
            0.0
        }])
    });
    // From half size down: one map for the window is held as well by a
    // quarter of its pixels.
    let mut levels = vec![[
        halved(&normalized(window)),
        halved(&normalized(drawn)),
        halved(&kept),
    ]];
    loop {
        let [original, drawn, kept] = levels.last().expect("the first level is there");
        if original.width().min(original.height()) < 2 * COARSEST {
            break;
        }
        let next = [halved(original), halved(drawn), halved(kept)];
        levels.push(next);
    }
    let mut motion = Motion::default();
    for (level, [original, drawn, kept]) in levels.iter().enumerate().rev() {
        let frame = Frame::of(width, height, (2u32 << level) as f32);
        motion = refined(&frame, original, drawn, kept, motion);
    }
    let frame = Frame::of(width, height, 2.0);
    let [original, drawn, kept] = &levels[0];
    let before = mismatch(&frame, original, drawn, kept, &Motion::default());
    let after = mismatch(&frame, original, drawn, kept, &motion);
    let farthest = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
        .map(|(x, y)| {
            let [across, down] = Frame::of(width, height, 1.0).displacement(
                &motion,
                x * (width - 1) as f32,
                y * (height - 1) as f32,
            );
            f64::from(across.hypot(down))
        })
        .into_iter()
        .fold(0.0, f64::max);
    tracing::debug!(
        ?motion,
        before,
        after,
        farthest,
        "inpaint: aligning the drawing"
    );
    (before > 0.0 && after <= before * (1.0 - GAIN) && farthest <= FARTHEST).then_some(motion)
}

/// Where a level's pixels sit in the window's own: its centre, half its
/// longer side, and how many of the window's pixels each of the level's
/// spans.
struct Frame {
    centre: [f32; 2],
    half: f32,
    scale: f32,
}

impl Frame {
    fn of(width: u32, height: u32, scale: f32) -> Self {
        Self {
            centre: [(width as f32 - 1.0) / 2.0, (height as f32 - 1.0) / 2.0],
            half: width.max(height) as f32 / 2.0,
            scale,
        }
    }

    /// The level's pixel at `x`, `y` in the window's centred, scaled
    /// coordinates.
    fn place(&self, x: f32, y: f32) -> [f32; 2] {
        let window = |at: f32| (at + 0.5) * self.scale - 0.5;
        [
            (window(x) - self.centre[0]) / self.half,
            (window(y) - self.centre[1]) / self.half,
        ]
    }

    /// How far `motion` moves the level's pixel at `x`, `y`, in the level's
    /// pixels.
    fn displacement(&self, motion: &Motion, x: f32, y: f32) -> [f32; 2] {
        let [x, y] = self.place(x, y).map(f64::from);
        let [a, b, c, d, e, f] = *motion;
        [a * x + b * y + c, d * x + e * y + f].map(|pixels| (pixels / f64::from(self.scale)) as f32)
    }
}

/// `motion` refined by Gauss-Newton steps on one level's pixels `kept`.
fn refined(
    frame: &Frame,
    original: &Field,
    drawn: &Field,
    kept: &Field,
    mut motion: Motion,
) -> Motion {
    let scale = f64::from(frame.scale);
    for _ in 0..STEPS {
        let warped = warped(frame, drawn, &motion);
        let mut normal = [[0.0f64; 6]; 6];
        let mut target = [0.0f64; 6];
        for (x, y, pixel) in warped.enumerate_pixels() {
            let weight = kept.get_pixel(x, y).0[0];
            if weight == 0.0 {
                continue;
            }
            let error = pixel.0[0] - original.get_pixel(x, y).0[0];
            // The gradient both images share once aligned.
            let [ox, oy] = gradient(original, x, y);
            let [wx, wy] = gradient(&warped, x, y);
            let (gx, gy) = (0.5 * f64::from(ox + wx), 0.5 * f64::from(oy + wy));
            let [px, py] = frame.place(x as f32, y as f32).map(f64::from);
            let jacobian = [gx * px, gx * py, gx, gy * px, gy * py, gy].map(|term| term / scale);
            let weight = f64::from(weight / (1.0 + (error / CHANGED).powi(2)));
            for row in 0..6 {
                for column in 0..6 {
                    normal[row][column] += weight * jacobian[row] * jacobian[column];
                }
                target[row] -= weight * jacobian[row] * f64::from(error);
            }
        }
        // Damped toward no step, so a level with little to hold a parameter
        // leaves it as the coarser level had it.
        for (row, values) in normal.iter_mut().enumerate() {
            values[row] = values[row] * 1.01 + 1e-9;
        }
        let Some(step) = solve(normal, target) else {
            break;
        };
        for (value, step) in motion.iter_mut().zip(step) {
            *value += step;
        }
        if step.iter().all(|step| step.abs() < 0.01) {
            break;
        }
    }
    motion
}

/// The mean mismatch between `original` and `drawn` moved by `motion`, on the
/// pixels `kept`, each bounded so a changed pixel counts once.
fn mismatch(frame: &Frame, original: &Field, drawn: &Field, kept: &Field, motion: &Motion) -> f32 {
    let warped = warped(frame, drawn, motion);
    let (mut total, mut weight) = (0.0, 0.0);
    for ((original, warped), kept) in original.pixels().zip(warped.pixels()).zip(kept.pixels()) {
        let error = (warped.0[0] - original.0[0]) / CHANGED;
        total += kept.0[0] * error * error / (1.0 + error * error);
        weight += kept.0[0];
    }
    if weight > 0.0 { total / weight } else { 0.0 }
}

/// `field` read where `motion` moves each of its pixels.
fn warped(frame: &Frame, field: &Field, motion: &Motion) -> Field {
    warp_with(
        field,
        |x, y| {
            let [across, down] = frame.displacement(motion, x, y);
            (x + across, y + down)
        },
        Interpolation::Bilinear,
        Border::Replicate,
    )
}

/// `a x = b` by Gaussian elimination with partial pivoting, or `None` when
/// `a` is singular.
fn solve(mut a: [[f64; 6]; 6], mut b: [f64; 6]) -> Option<[f64; 6]> {
    for column in 0..6 {
        let pivot =
            (column..6).max_by(|&i, &j| a[i][column].abs().total_cmp(&a[j][column].abs()))?;
        if a[pivot][column].abs() < 1e-12 {
            return None;
        }
        a.swap(column, pivot);
        b.swap(column, pivot);
        for row in column + 1..6 {
            let factor = a[row][column] / a[column][column];
            for k in column..6 {
                a[row][k] -= factor * a[column][k];
            }
            b[row] -= factor * b[column];
        }
    }
    let mut x = [0.0; 6];
    for row in (0..6).rev() {
        let rest: f64 = (row + 1..6).map(|k| a[row][k] * x[k]).sum();
        x[row] = (b[row] - rest) / a[row][row];
    }
    Some(x)
}

/// The central difference at `x`, `y`, one-sided at the edges.
fn gradient(field: &Field, x: u32, y: u32) -> [f32; 2] {
    let (width, height) = field.dimensions();
    let at = |x: u32, y: u32| field.get_pixel(x, y).0[0];
    let (left, right) = (x.saturating_sub(1), (x + 1).min(width - 1));
    let (up, below) = (y.saturating_sub(1), (y + 1).min(height - 1));
    [
        (at(right, y) - at(left, y)) / (right - left).max(1) as f32,
        (at(x, below) - at(x, up)) / (below - up).max(1) as f32,
    ]
}

/// `image`'s grey levels less their local mean, over their local spread, so
/// a tone or contrast shift leaves the result as it was.
fn normalized(image: &RgbImage) -> Field {
    let grey = Field::from_fn(image.width(), image.height(), |x, y| {
        let [red, green, blue] = image.get_pixel(x, y).0.map(f32::from);
        Luma([0.299 * red + 0.587 * green + 0.114 * blue])
    });
    let mean = imageops::blur(&grey, CONTRAST);
    let deviation = Field::from_fn(grey.width(), grey.height(), |x, y| {
        Luma([(grey.get_pixel(x, y).0[0] - mean.get_pixel(x, y).0[0]).powi(2)])
    });
    let spread = imageops::blur(&deviation, CONTRAST);
    Field::from_fn(grey.width(), grey.height(), |x, y| {
        let level = grey.get_pixel(x, y).0[0] - mean.get_pixel(x, y).0[0];
        Luma([level / spread.get_pixel(x, y).0[0].sqrt().max(FLAT)])
    })
}

/// `field` at half its size, each pixel the mean of the four it covers.
fn halved(field: &Field) -> Field {
    Field::from_fn(field.width() / 2, field.height() / 2, |x, y| {
        let at = |dx: u32, dy: u32| field.get_pixel(2 * x + dx, 2 * y + dy).0[0];
        Luma([0.25 * (at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1))])
    })
}

#[cfg(test)]
mod tests {
    use image::Rgb;

    use super::*;

    /// Smooth detail seen through `scale` about the centre and moved by
    /// `shift`, as Qwen-Image redraws a window.
    fn seen(width: u32, height: u32, scale: f32, shift: [f32; 2]) -> RgbImage {
        let centre = [(width - 1) as f32 / 2.0, (height - 1) as f32 / 2.0];
        RgbImage::from_fn(width, height, |x, y| {
            let x = centre[0] + (x as f32 - centre[0]) / scale - shift[0];
            let y = centre[1] + (y as f32 - centre[1]) / scale - shift[1];
            let level = 128.0
                + 50.0 * (x * 0.21).sin() * (y * 0.13).cos()
                + 40.0 * ((x + 2.0 * y) * 0.07).sin()
                + 30.0 * (x * 0.05).sin() * (y * 0.31).sin();
            Rgb([level.clamp(0.0, 255.0) as u8; 3])
        })
    }

    /// A drawing scaled up by 1% and shifted, with its lettering redrawn
    /// flat under the mask, is measured to a twentieth of a pixel at the
    /// window's corners and centre, mask or not.
    #[test]
    fn a_scaled_and_shifted_drawing_is_measured() {
        let (width, height) = (400, 300);
        let window = seen(width, height, 1.0, [0.0, 0.0]);
        let mut drawn = seen(width, height, 1.01, [2.5, -1.5]);
        let mask = GrayImage::from_fn(width, height, |x, y| {
            Luma([if (150..250).contains(&x) && (100..200).contains(&y) {
                255
            } else {
                0
            }])
        });
        for (x, y, pixel) in drawn.enumerate_pixels_mut() {
            if mask.get_pixel(x, y).0[0] != 0 {
                *pixel = Rgb([200; 3]);
            }
        }
        let motion = measured(&window, &drawn, &mask).expect("a motion");
        let frame = Frame::of(width, height, 1.0);
        for (x, y) in [(0.0, 0.0), (399.0, 299.0), (200.0, 150.0)] {
            let [across, down] = frame.displacement(&motion, x, y);
            let want = [
                199.5 + 1.01 * (x - 199.5 + 2.5) - x,
                149.5 + 1.01 * (y - 149.5 - 1.5) - y,
            ];
            assert!(
                (across - want[0]).abs() < 0.05 && (down - want[1]).abs() < 0.05,
                "({x}, {y}): {across}, {down} against {want:?}"
            );
        }
    }
}
