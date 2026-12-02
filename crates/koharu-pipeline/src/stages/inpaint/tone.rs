//! A drawing's colours matched to the window it redrew. FLUX.3 and Qwen-Image
//! redraw the whole window and drift its tone, lifting or crushing its blacks
//! and whites by more than its middle, so the drawing is mapped onto the
//! original where both should agree, away from the mask: a curve for each
//! channel taking the drawing's levels to the original's, as Photoshop's
//! Curves remap levels, and the original's local differences from that,
//! spread across the mask, each fitted in turn on what the other leaves.
//! Without it a fill pasted under a mask showed its seam; one affine colour
//! map for the window, which the curves replaced, met the middle tones and
//! left paper a dozen levels off.

use image::{GrayImage, ImageBuffer, Luma, RgbImage, imageops};
use imageproc::{distance_transform::Norm, morphology::dilate};

/// How far from the mask a pixel must be to count as one the drawing should
/// have kept.
const CLEAR: u8 = 8;
/// How far a kept pixel's channels may stand from the original, as drawn or
/// as fitted. Past it the drawing changed what's there, as it erases
/// lettering the mask leaves out, and matching that tinted the window and
/// smeared the fill.
const DRIFT: f32 = 32.0;
/// Rounds of fitting the curves and the local differences in turn.
const ROUNDS: usize = 8;
/// How far the local differences spread, as a Gaussian's sigma.
const SPREAD: f32 = 24.0;
/// How many levels on either side a curve is averaged over, so a level few
/// pixels hold doesn't bend it.
const SMOOTH: usize = 3;

type Field = ImageBuffer<Luma<f32>, Vec<f32>>;

/// A channel's levels in the drawing mapped to the original's.
type Curve = [f32; 256];

/// `edited` with its colours matched to `original` outside `mask`.
pub(super) fn matched(original: &RgbImage, edited: &RgbImage, mask: &GrayImage) -> RgbImage {
    let near = dilate(mask, Norm::LInf, CLEAR);
    let away: Vec<bool> = near.pixels().map(|pixel| pixel.0[0] == 0).collect();
    if !away.contains(&true) {
        return edited.clone();
    }
    let (width, height) = edited.dimensions();
    let channels = |image: &RgbImage| -> [Vec<u8>; 3] {
        std::array::from_fn(|channel| image.pixels().map(|pixel| pixel.0[channel]).collect())
    };
    let (source, drawn) = (channels(original), channels(edited));
    // The curves and the local differences explain each other's leftovers,
    // so each is fitted in turn on what the other leaves: a shift every pixel
    // at a level shares goes into the curves, and one that differs across the
    // window into the local differences.
    let mut curves: [Curve; 3] = [std::array::from_fn(|level| level as f32); 3];
    let mut local: [Vec<f32>; 3] = std::array::from_fn(|_| vec![0.0; away.len()]);
    for _ in 0..ROUNDS {
        curves = std::array::from_fn(|channel| {
            curve(
                away.iter()
                    .enumerate()
                    .filter(|(_, away)| **away)
                    .map(|(at, _)| {
                        (
                            drawn[channel][at],
                            f32::from(source[channel][at]) - local[channel][at],
                        )
                    }),
            )
        });
        let global: [Vec<f32>; 3] = std::array::from_fn(|channel| {
            drawn[channel]
                .iter()
                .map(|&level| curves[channel][usize::from(level)])
                .collect()
        });
        // Kept where the drawing is close to the original either as drawn or
        // as fitted so far; past both it changed what's there.
        let close = |at: usize, fitted: &dyn Fn(usize) -> f32| {
            (0..3).all(|channel| (f32::from(source[channel][at]) - fitted(channel)).abs() <= DRIFT)
        };
        let kept: Vec<f32> = (0..away.len())
            .map(|at| {
                let kept = away[at]
                    && (close(at, &|channel| f32::from(drawn[channel][at]))
                        || close(at, &|channel| global[channel][at] + local[channel][at]));
                if kept { 1.0 } else { 0.0 }
            })
            .collect();
        let weight = blurred(width, height, kept.clone());
        local = std::array::from_fn(|channel| {
            let differences = (0..away.len())
                .map(|at| kept[at] * (f32::from(source[channel][at]) - global[channel][at]))
                .collect();
            blurred(width, height, differences)
                .iter()
                .zip(&weight)
                .map(|(spread, weight)| spread / weight.max(1e-3))
                .collect()
        });
    }
    let pixels = (0..away.len())
        .flat_map(|at| {
            let curves = &curves;
            let (drawn, local) = (&drawn, &local);
            (0..3).map(move |channel| {
                byte(curves[channel][usize::from(drawn[channel][at])] + local[channel][at])
            })
        })
        .collect();
    RgbImage::from_raw(width, height, pixels).expect("three channels a pixel")
}

/// The curve taking each drawn level to the levels `pairs` stood at in the
/// original: each level's median, made to rise with the level by pooling
/// adjacent levels that don't, joined linearly across levels no pixel holds
/// and continued at one level for one past the ends.
fn curve(pairs: impl Iterator<Item = (u8, f32)>) -> Curve {
    let mut counts = vec![[0u32; 256]; 256];
    for (drawn, original) in pairs {
        counts[usize::from(drawn)][usize::from(byte(original))] += 1;
    }
    // Each level's median, and how many pixels hold it.
    let medians: Vec<(usize, f32, f32)> = counts
        .iter()
        .enumerate()
        .filter_map(|(level, row)| {
            let total: u32 = row.iter().sum();
            let half = total.div_ceil(2);
            let mut seen = 0;
            let median = row.iter().position(|&count| {
                seen += count;
                total > 0 && seen >= half
            })?;
            Some((level, median as f32, total as f32))
        })
        .collect();
    if medians.is_empty() {
        return std::array::from_fn(|level| level as f32);
    }
    // Pool adjacent violators: blocks of levels, each at its pixels' mean,
    // merged while one stands above the next.
    let mut blocks: Vec<(f32, f32, Vec<usize>)> = Vec::new();
    for (level, median, weight) in medians {
        blocks.push((median, weight, vec![level]));
        while blocks.len() > 1 && blocks[blocks.len() - 2].0 > blocks[blocks.len() - 1].0 {
            let (value, weight, levels) = blocks.pop().expect("two blocks");
            let last = blocks.last_mut().expect("two blocks");
            last.0 = (last.0 * last.1 + value * weight) / (last.1 + weight);
            last.1 += weight;
            last.2.extend(levels);
        }
    }
    let known: Vec<(usize, f32)> = blocks
        .iter()
        .flat_map(|(value, _, levels)| levels.iter().map(move |&level| (level, *value)))
        .collect();
    let (first, last) = (known[0], known[known.len() - 1]);
    let mut curve: Curve = std::array::from_fn(|level| {
        if level <= first.0 {
            return first.1 - (first.0 - level) as f32;
        }
        if level >= last.0 {
            return last.1 + (level - last.0) as f32;
        }
        let after = known.partition_point(|&(known, _)| known < level);
        let ((low, below), (high, above)) = (known[after - 1], known[after]);
        if high == level {
            return above;
        }
        below + (above - below) * (level - low) as f32 / (high - low) as f32
    });
    let raw = curve;
    for (level, value) in curve.iter_mut().enumerate() {
        let span = level.saturating_sub(SMOOTH)..(level + SMOOTH + 1).min(256);
        *value = raw[span.clone()].iter().sum::<f32>() / span.len() as f32;
    }
    curve
}

/// `values`, a `width` by `height` field, blurred by `SPREAD`, worked at a
/// quarter of its size, which the blur leaves nothing finer than.
fn blurred(width: u32, height: u32, values: Vec<f32>) -> Vec<f32> {
    let field = Field::from_raw(width, height, values).expect("a value a pixel");
    let small = Field::from_fn(width.div_ceil(4), height.div_ceil(4), |x, y| {
        let (mut total, mut count) = (0.0, 0.0);
        for y in 4 * y..(4 * y + 4).min(height) {
            for x in 4 * x..(4 * x + 4).min(width) {
                total += field.get_pixel(x, y).0[0];
                count += 1.0;
            }
        }
        Luma([total / count])
    });
    let small = imageops::blur(&small, SPREAD / 4.0);
    let (last_x, last_y) = ((small.width() - 1) as f32, (small.height() - 1) as f32);
    let at = |x: u32, y: u32| small.get_pixel(x, y).0[0];
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| {
            let x = ((x as f32 + 0.5) / 4.0 - 0.5).clamp(0.0, last_x);
            let y = ((y as f32 + 0.5) / 4.0 - 0.5).clamp(0.0, last_y);
            let (x0, y0) = (x.floor() as u32, y.floor() as u32);
            let (x1, y1) = (
                (x0 + 1).min(small.width() - 1),
                (y0 + 1).min(small.height() - 1),
            );
            let (fx, fy) = (x - x0 as f32, y - y0 as f32);
            let top = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
            let bottom = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
            top * (1.0 - fy) + bottom * fy
        })
        .collect()
}

fn byte(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use image::Rgb;

    use super::*;

    /// An edit that darkened one side of the window and brightened the other,
    /// which one colour transform can't undo, comes back to the original's
    /// colours under a mask on each side, and a black bar it erased by the
    /// left one leaves no smear there.
    #[test]
    fn a_tone_shift_that_varies_is_undone_under_the_mask() {
        let paper = |y: u32| 64 + 2 * y as u8;
        let original = RgbImage::from_fn(256, 64, |x, y| {
            Rgb([if (52..60).contains(&x) { 0 } else { paper(y) }; 3])
        });
        let edited = RgbImage::from_fn(256, 64, |x, y| {
            let shade = if x < 128 {
                paper(y) - 20
            } else {
                paper(y) + 20
            };
            Rgb([shade; 3])
        });
        let mask = GrayImage::from_fn(256, 64, |x, y| {
            Luma([
                if ((24..40).contains(&x) || (216..232).contains(&x)) && (24..40).contains(&y) {
                    255
                } else {
                    0
                },
            ])
        });
        let matched = matched(&original, &edited, &mask);
        for x in [32, 224] {
            let got = matched.get_pixel(x, 32).0;
            assert!(
                got.iter().all(|got| got.abs_diff(paper(32)) <= 2),
                "{x}: {got:?}"
            );
        }
    }

    /// An edit that brightened the whole window comes back to the original's
    /// colours, inside the mask as well as out.
    #[test]
    fn a_tone_shift_is_undone_under_the_mask() {
        let original = RgbImage::from_fn(64, 64, |x, y| Rgb([(x * 3) as u8, (y * 3) as u8, 90]));
        let edited = RgbImage::from_fn(64, 64, |x, y| {
            let pixel = original.get_pixel(x, y).0;
            Rgb(pixel.map(|channel| channel.saturating_add(20)))
        });
        let mask = GrayImage::from_fn(64, 64, |x, y| {
            Luma([if (24..40).contains(&x) && (24..40).contains(&y) {
                255
            } else {
                0
            }])
        });
        let matched = matched(&original, &edited, &mask);
        for (x, y) in [(32, 32), (5, 5)] {
            let (got, want) = (matched.get_pixel(x, y).0, original.get_pixel(x, y).0);
            for channel in 0..3 {
                assert!(
                    got[channel].abs_diff(want[channel]) <= 2,
                    "{x},{y}: {got:?} vs {want:?}"
                );
            }
        }
    }

    /// An edit that dimmed the paper far more than the middle tones, as FLUX.3
    /// and Qwen-Image do, comes back to the original's paper under the mask,
    /// where one colour transform for the window met the middle tones and
    /// left the paper as the edit had it.
    #[test]
    fn paper_dimmed_past_the_middle_tones_comes_back() {
        let original = RgbImage::from_fn(160, 96, |x, _| {
            Rgb([if x < 112 { 40 + x as u8 } else { 250 }; 3])
        });
        let edited = RgbImage::from_fn(160, 96, |x, y| {
            let level = original.get_pixel(x, y).0[0];
            Rgb([if level == 250 { 205 } else { level }; 3])
        });
        let mask = GrayImage::from_fn(160, 96, |x, y| {
            Luma([if (128..148).contains(&x) && (32..64).contains(&y) {
                255
            } else {
                0
            }])
        });
        let got = matched(&original, &edited, &mask).get_pixel(138, 48).0;
        assert!(got.iter().all(|got| got.abs_diff(250) <= 2), "{got:?}");
    }
}
