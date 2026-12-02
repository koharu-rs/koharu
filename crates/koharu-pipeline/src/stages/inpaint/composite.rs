//! Where a redrawn window meets the artwork around it: how far it has to move
//! to sit right, and how to blend it in instead of cutting it out.
//!
//! A window is pasted back through its mask, which is binary, so every pixel
//! of placement error becomes a one-pixel step exactly on the contour. Two
//! things help, and neither needs a model or a new dependency:
//!
//! * [`register_shift`] measures how far the window has to move, by asking the
//!   artwork *outside* the mask what the pixels just *inside* it should be.
//!   Three pixels outside along each axis are extrapolated quadratically, so a
//!   window that continues the artwork scores zero and is left alone.
//! * [`feather`] blends through a blurred mask, so the same error is spread
//!   over a pixel or two instead of drawn as a step.
//!
//! Both work on the window alone; nothing here knows about pages or layers.

use image::{GrayImage, Luma, Rgb, RgbImage};

/// Pixels outside the contour the extrapolation reads.
const OUTSIDE: i32 = 3;

/// A contour pixel, and the grey level the artwork outside the mask predicts
/// for it.
struct Sample {
    x: i32,
    y: i32,
    target: f32,
}

/// Mean grey-level step across `mask`'s contour between `base` and `comp`.
///
/// The inside value is compared against a quadratic extrapolation from three
/// pixels outside the mask, so a window that continues the artwork scores ~0.
/// Comparing against a neighbour `k` pixels away instead would bias the
/// optimum towards a shift of exactly `k`.
pub(super) fn seam_energy(base: &RgbImage, comp: &RgbImage, mask: &GrayImage) -> f64 {
    let base = grey(base);
    let comp = grey(comp);
    step_at(&comp, &samples(&base, mask), 0.0, 0.0)
}

/// The shift that puts `comp` where `base` is: `(dx, dy, gain)` in pixels, or
/// `None` when moving it does not improve the seam by `min_gain`.
///
/// `radius` bounds the integer search; the result is refined to sub-pixel from
/// the parabola through the best sample and its neighbours. A window that is
/// already aligned produces `None`, so its page is left exactly as it was.
pub(super) fn register_shift(
    base: &RgbImage,
    comp: &RgbImage,
    mask: &GrayImage,
    radius: i32,
    min_gain: f64,
) -> Option<(f32, f32, f64)> {
    let before = seam_energy(base, comp, mask);
    if before <= f64::EPSILON {
        return None;
    }
    let base = grey(base);
    let comp = grey(comp);
    let samples = samples(&base, mask);
    // A contour too short to judge is left alone rather than guessed at.
    if samples.len() < 16 {
        return None;
    }
    let mut best = (0, 0);
    let mut least = before;
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let energy = step_at(&comp, &samples, dx as f32, dy as f32);
            // Ties, which a window with no detail along one axis produces,
            // go to the smaller move: an unnecessary shift is never an
            // improvement.
            let nearer = dx * dx + dy * dy < best.0 * best.0 + best.1 * best.1;
            if energy < least - 1e-9 || (energy <= least + 1e-9 && nearer) {
                least = least.min(energy);
                best = (dx, dy);
            }
        }
    }
    let (x, y) = best;
    let center = step_at(&comp, &samples, x as f32, y as f32);
    let across = offset(
        step_at(&comp, &samples, (x - 1) as f32, y as f32),
        center,
        step_at(&comp, &samples, (x + 1) as f32, y as f32),
    );
    let down = offset(
        step_at(&comp, &samples, x as f32, (y - 1) as f32),
        center,
        step_at(&comp, &samples, x as f32, (y + 1) as f32),
    );
    let gain = (before - center) / before;
    (gain >= min_gain).then_some((x as f32 + across, y as f32 + down, gain))
}

/// `image` moved by `dx`, `dy` pixels, sampled bilinearly so a sub-pixel
/// correction does not snap back to the grid.
pub(super) fn shift_rgb(image: &RgbImage, dx: f32, dy: f32) -> RgbImage {
    if dx == 0.0 && dy == 0.0 {
        return image.clone();
    }
    RgbImage::from_fn(image.width(), image.height(), |x, y| {
        rgb_at(image, x as f32 - dx, y as f32 - dy)
    })
}

/// `patch` laid over `base` through `mask`, blurred by `sigma` pixels, so the
/// contour is a blend rather than a cut.
pub(super) fn feather(base: &RgbImage, patch: &RgbImage, mask: &GrayImage, sigma: f32) -> RgbImage {
    let alpha = blurred(mask, sigma);
    RgbImage::from_fn(base.width(), base.height(), |x, y| {
        let weight = f32::from(alpha.get_pixel(x, y).0[0]) / 255.0;
        let under = base.get_pixel(x, y).0;
        let over = patch.get_pixel(x, y).0;
        let mix = |channel: usize| {
            let level =
                (1.0 - weight) * f32::from(under[channel]) + weight * f32::from(over[channel]);
            level.round().clamp(0.0, 255.0) as u8
        };
        Rgb([mix(0), mix(1), mix(2)])
    })
}

/// The contour of `mask` over `base`, with what the artwork outside it says
/// each contour pixel should be.
fn samples(base: &GrayImage, mask: &GrayImage) -> Vec<Sample> {
    let (width, height) = mask.dimensions();
    let mut samples = Vec::new();
    // Along each row, and then each column: entering and leaving the mask are
    // the two places the contour crosses a scanline.
    for y in 0..height {
        let mut was = false;
        for x in 0..width {
            let inside = mask.get_pixel(x, y).0[0] != 0;
            if inside != was {
                let (x, y) = (x as i32, y as i32);
                let edge = if inside { x } else { x - 1 };
                let step = if inside { -1 } else { 1 };
                if let Some(target) = extrapolate(base, edge, y, step, 0) {
                    samples.push(Sample { x: edge, y, target });
                }
                was = inside;
            }
        }
    }
    for x in 0..width {
        let mut was = false;
        for y in 0..height {
            let inside = mask.get_pixel(x, y).0[0] != 0;
            if inside != was {
                let (x, y) = (x as i32, y as i32);
                let edge = if inside { y } else { y - 1 };
                let step = if inside { -1 } else { 1 };
                if let Some(target) = extrapolate(base, x, edge, 0, step) {
                    samples.push(Sample { x, y: edge, target });
                }
                was = inside;
            }
        }
    }
    samples
}

/// What the three pixels outside `(x, y)` along `(dx, dy)` say the pixel at
/// `(x, y)` should be, as the quadratic through them.
fn extrapolate(base: &GrayImage, x: i32, y: i32, dx: i32, dy: i32) -> Option<f32> {
    let level = |k: i32| {
        let (x, y) = (x + dx * k, y + dy * k);
        if x < 0 || y < 0 || x >= base.width() as i32 || y >= base.height() as i32 {
            return None;
        }
        Some(f32::from(base.get_pixel(x as u32, y as u32).0[0]))
    };
    let (one, two, three) = (level(1)?, level(2)?, level(OUTSIDE)?);
    Some((3.0 * one - 3.0 * two + three).clamp(0.0, 255.0))
}

/// Mean step when `comp` is read `dx`, `dy` pixels from where it lies.
fn step_at(comp: &GrayImage, samples: &[Sample], dx: f32, dy: f32) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let total: f64 = samples
        .iter()
        .map(|sample| {
            let level = grey_at(comp, sample.x as f32 - dx, sample.y as f32 - dy);
            f64::from((level - sample.target).abs())
        })
        .sum();
    total / samples.len() as f64
}

/// The sub-pixel position of the minimum of the parabola through `left`,
/// `center` and `right`, within the pixel it belongs to.
fn offset(left: f64, center: f64, right: f64) -> f32 {
    let curvature = left - 2.0 * center + right;
    if curvature.abs() < 1e-9 {
        return 0.0;
    }
    ((0.5 * (left - right) / curvature) as f32).clamp(-0.5, 0.5)
}

fn grey(image: &RgbImage) -> GrayImage {
    GrayImage::from_fn(image.width(), image.height(), |x, y| {
        let [r, g, b] = image.get_pixel(x, y).0;
        let level = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
        Luma([level.round().clamp(0.0, 255.0) as u8])
    })
}

fn grey_at(image: &GrayImage, x: f32, y: f32) -> f32 {
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let at = |x: i32, y: i32| {
        let x = x.clamp(0, image.width() as i32 - 1) as u32;
        let y = y.clamp(0, image.height() as i32 - 1) as u32;
        f32::from(image.get_pixel(x, y).0[0])
    };
    let top = at(x0, y0) * (1.0 - fx) + at(x0 + 1, y0) * fx;
    let bottom = at(x0, y0 + 1) * (1.0 - fx) + at(x0 + 1, y0 + 1) * fx;
    top * (1.0 - fy) + bottom * fy
}

fn rgb_at(image: &RgbImage, x: f32, y: f32) -> Rgb<u8> {
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let at = |x: i32, y: i32, channel: usize| {
        let x = x.clamp(0, image.width() as i32 - 1) as u32;
        let y = y.clamp(0, image.height() as i32 - 1) as u32;
        f32::from(image.get_pixel(x, y).0[channel])
    };
    let mix = |channel: usize| {
        let top = at(x0, y0, channel) * (1.0 - fx) + at(x0 + 1, y0, channel) * fx;
        let bottom = at(x0, y0 + 1, channel) * (1.0 - fx) + at(x0 + 1, y0 + 1, channel) * fx;
        (top * (1.0 - fy) + bottom * fy).round().clamp(0.0, 255.0) as u8
    };
    Rgb([mix(0), mix(1), mix(2)])
}

/// `mask` blurred by `sigma`, as the alpha to blend a patch in with.
fn blurred(mask: &GrayImage, sigma: f32) -> GrayImage {
    let (width, height) = mask.dimensions();
    if sigma <= 0.0 || width == 0 || height == 0 {
        return mask.clone();
    }
    let reach = (sigma * 3.0).ceil().max(1.0) as i32;
    let mut kernel: Vec<f32> = (-reach..=reach)
        .map(|i| (-((i * i) as f32) / (2.0 * sigma * sigma)).exp())
        .collect();
    let total: f32 = kernel.iter().sum();
    for weight in &mut kernel {
        *weight /= total;
    }
    // Separable: across every row first, then down every column.
    let mut across = vec![0.0f32; (width * height) as usize];
    for y in 0..height {
        for x in 0..width {
            let mut level = 0.0;
            for (i, weight) in kernel.iter().enumerate() {
                let x = (x as i32 + i as i32 - reach).clamp(0, width as i32 - 1) as u32;
                level += weight * f32::from(mask.get_pixel(x, y).0[0]);
            }
            across[(y * width + x) as usize] = level;
        }
    }
    GrayImage::from_fn(width, height, |x, y| {
        let mut level = 0.0;
        for (i, weight) in kernel.iter().enumerate() {
            let y = (y as i32 + i as i32 - reach).clamp(0, height as i32 - 1) as u32;
            level += weight * across[(y * width + x) as usize];
        }
        Luma([level.round().clamp(0.0, 255.0) as u8])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Four grey levels per pixel across, so a one-pixel shift is worth four
    /// levels of seam.
    fn ramp(width: u32, height: u32) -> RgbImage {
        RgbImage::from_fn(width, height, |x, _| {
            let level = (x * 4).min(255) as u8;
            Rgb([level, level, level])
        })
    }

    fn band(width: u32, height: u32, from: u32, to: u32) -> GrayImage {
        GrayImage::from_fn(width, height, |x, _| {
            Luma([if x >= from && x < to { 255 } else { 0 }])
        })
    }

    #[test]
    fn an_aligned_window_scores_nothing() {
        let base = ramp(64, 16);
        let mask = band(64, 16, 20, 30);
        assert!(seam_energy(&base, &base, &mask) < 0.01);
    }

    #[test]
    fn a_shifted_window_scores_its_offset() {
        let base = ramp(64, 16);
        let mask = band(64, 16, 20, 30);
        let comp = shift_rgb(&base, 2.0, 0.0);
        let energy = seam_energy(&base, &comp, &mask);
        assert!((energy - 8.0).abs() < 0.5, "energy {energy}");
    }

    #[test]
    fn the_known_shift_is_recovered() {
        let base = ramp(64, 16);
        let mask = band(64, 16, 20, 30);
        let comp = shift_rgb(&base, 2.0, 0.0);
        let (dx, dy, gain) = register_shift(&base, &comp, &mask, 4, 0.10).expect("a shift");
        assert!((dx + 2.0).abs() < 0.5, "dx {dx}");
        assert!(dy.abs() < 0.5, "dy {dy}");
        assert!(gain > 0.5, "gain {gain}");
    }

    #[test]
    fn an_aligned_window_is_left_alone() {
        let base = ramp(64, 16);
        let mask = band(64, 16, 20, 30);
        assert!(register_shift(&base, &base, &mask, 4, 0.10).is_none());
    }

    #[test]
    fn feather_stays_inside_the_mask() {
        let base = RgbImage::from_pixel(64, 64, Rgb([0, 0, 0]));
        let patch = RgbImage::from_pixel(64, 64, Rgb([255, 255, 255]));
        let mask = GrayImage::from_fn(64, 64, |x, y| {
            let inside = (20..44).contains(&x) && (20..44).contains(&y);
            Luma([if inside { 255 } else { 0 }])
        });
        let out = feather(&base, &patch, &mask, 1.5);
        assert_eq!(out.get_pixel(32, 32).0, [255, 255, 255]);
        assert_eq!(out.get_pixel(0, 0).0, [0, 0, 0]);
        // The contour is a blend: neither the cut nor the original.
        let edge = out.get_pixel(19, 32).0[0];
        assert!(edge > 0 && edge < 255, "edge {edge}");
    }
}
