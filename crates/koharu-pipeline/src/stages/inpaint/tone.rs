//! A drawing's colours matched to the window it redrew. FLUX.3 and Qwen-Image
//! redraw the whole window and drift its tone, lifting or crushing its blacks
//! and whites by more than its middle, so the drawing is mapped onto the
//! original where both should agree, away from the mask: a curve taking the
//! drawing's luminance to the original's, moving each pixel's channels
//! together as Photoshop's Curves in Luminosity mode does, and the original's
//! local differences from that in each channel, taken where the two differ in
//! tone rather than in what's drawn and spread across the mask, each fitted in
//! turn on what the other leaves. Without it a fill pasted under a mask
//! showed its seam; one affine colour map for the window met the middle tones
//! and left paper a dozen levels off, and a curve for each channel let the
//! channels disagree where the drawing changed what's there, and tinted a
//! grey page.

use image::{GrayImage, ImageBuffer, Luma, RgbImage, imageops};
use imageproc::{distance_transform::Norm, morphology::dilate};

/// How far from the mask a pixel must be to count as one the drawing should
/// have kept.
const CLEAR: u8 = 8;
/// How far a pixel's channels may stand from the original, as drawn or as
/// fitted, for the curve to read a level from it. Past it the drawing changed
/// what's there, as it erases lettering the mask leaves out.
const DRIFT: f32 = 32.0;
/// Rounds of fitting the curves and the local differences in turn.
const ROUNDS: usize = 12;
/// How far the local differences spread, as a Gaussian's sigma.
const SPREAD: f32 = 24.0;
/// How many levels on either side a curve is averaged over, so a level few
/// pixels hold doesn't bend it.
const SMOOTH: usize = 3;
/// The blur, as a Gaussian's sigma, past which a screentone's dots read as
/// their tone, and the wider one a tone is compared against: a difference
/// that changes across the narrower one more than `STRUCTURE` is something
/// the drawing drew differently, as lettering it erased or a line it moved,
/// and one past `TONE` more than a drifted tone.
const FINE: f32 = 3.0;
const COARSE: f32 = 12.0;
const STRUCTURE: f32 = 16.0;
const TONE: f32 = 96.0;
/// How far around what the drawing drew differently is left out with it.
const AROUND: u8 = 6;

type Field = ImageBuffer<Luma<f32>, Vec<f32>>;

/// Luminance levels in the drawing mapped to the original's.
type Curve = [f32; 256];

/// `edited` with its colours matched to `original` outside `mask`.
pub(super) fn matched(original: &RgbImage, edited: &RgbImage, mask: &GrayImage) -> RgbImage {
    let near = dilate(mask, Norm::LInf, CLEAR);
    let away: Vec<bool> = near.pixels().map(|pixel| pixel.0[0] == 0).collect();
    if !away.contains(&true) {
        return edited.clone();
    }
    let (width, height) = edited.dimensions();
    let channels = |image: &RgbImage| -> [Vec<f32>; 3] {
        std::array::from_fn(|channel| {
            image
                .pixels()
                .map(|pixel| f32::from(pixel.0[channel]))
                .collect()
        })
    };
    let (source, drawn) = (channels(original), channels(edited));
    let luminance = |levels: [f32; 3]| 0.299 * levels[0] + 0.587 * levels[1] + 0.114 * levels[2];
    let level = |channels: &[Vec<f32>; 3], at: usize| {
        luminance(channels.each_ref().map(|channel| channel[at]))
    };
    let target: Vec<f32> = (0..away.len()).map(|at| level(&source, at)).collect();
    let lightness: Vec<u8> = (0..away.len()).map(|at| byte(level(&drawn, at))).collect();
    // Where the drawing's tone, not what it drew, stands apart from the
    // original: the difference seen past screentone dots changes smoothly and
    // stays within a drifted tone. A pixel compared alone took a screentone's
    // white dots for kept and its black ones for changed, and carried a
    // lighter tone into the mask than the screentone around it.
    let difference: Vec<f32> = (0..away.len())
        .map(|at| match away[at] {
            true => target[at] - f32::from(lightness[at]),
            false => 0.0,
        })
        .collect();
    let presence: Vec<f32> = away.iter().map(|&away| f32::from(u8::from(away))).collect();
    let (fine, coarse) = (
        smoothed(width, height, &difference, &presence, FINE),
        smoothed(width, height, &difference, &presence, COARSE),
    );
    let redrawn = GrayImage::from_fn(width, height, |x, y| {
        let at = (y * width + x) as usize;
        Luma([
            match (fine[at] - coarse[at]).abs() > STRUCTURE || fine[at].abs() > TONE {
                true => 255,
                false => 0,
            },
        ])
    });
    let redrawn = dilate(&redrawn, Norm::LInf, AROUND);
    let tonal: Vec<bool> = away
        .iter()
        .zip(redrawn.pixels())
        .map(|(&away, redrawn)| away && redrawn.0[0] == 0)
        .collect();
    let weight = blurred(
        width,
        height,
        tonal
            .iter()
            .map(|&tonal| f32::from(u8::from(tonal)))
            .collect(),
    );
    // The curve and the local differences explain each other's leftovers, so
    // each is fitted in turn on what the other leaves: a shift every pixel at
    // a level shares goes into the curve, and one that differs across the
    // window, or in colour, into the local differences. The curve is fitted on
    // the pixels the drawing kept, those close to the original as drawn or as
    // fitted so far; past both it changed what's there, as where it erased
    // lettering the mask left out or redrew a gradient, which at levels few
    // kept pixels hold outnumbered them and bent the curve.
    let mut shift = vec![0.0; away.len()];
    let mut local: [Vec<f32>; 3] = std::array::from_fn(|_| vec![0.0; away.len()]);
    for _ in 0..ROUNDS {
        let kept: Vec<bool> = (0..away.len())
            .map(|at| {
                let (mut as_drawn, mut as_fitted) = (true, true);
                for channel in 0..3 {
                    let off = source[channel][at] - drawn[channel][at];
                    as_drawn &= off.abs() <= DRIFT;
                    as_fitted &= (off - shift[at] - local[channel][at]).abs() <= DRIFT;
                }
                away[at] && (as_drawn || as_fitted)
            })
            .collect();
        let curve = curve(
            kept.iter()
                .enumerate()
                .filter(|(_, kept)| **kept)
                .map(|(at, _)| (lightness[at], target[at] - level(&local, at))),
        );
        // Every channel of a pixel moves as its luminance does, as Curves in
        // Luminosity mode moves them, so a grey pixel stays grey.
        shift = lightness
            .iter()
            .map(|&lightness| curve[usize::from(lightness)] - f32::from(lightness))
            .collect();
        local = std::array::from_fn(|channel| {
            let differences = (0..away.len())
                .map(|at| match tonal[at] {
                    true => source[channel][at] - drawn[channel][at] - shift[at],
                    false => 0.0,
                })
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
            let (drawn, shift, local) = (&drawn, &shift, &local);
            (0..3).map(move |channel| byte(drawn[channel][at] + shift[at] + local[channel][at]))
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
    let (width, height) = (width as usize, height as usize);
    let (across, down) = (width.div_ceil(4), height.div_ceil(4));
    let mut small = vec![0.0f32; across * down];
    let mut counts = vec![0.0f32; across * down];
    for (y, row) in values.chunks_exact(width).enumerate() {
        let cells = &mut small[y / 4 * across..][..across];
        let tallies = &mut counts[y / 4 * across..][..across];
        for (x, value) in row.iter().enumerate() {
            cells[x / 4] += value;
            tallies[x / 4] += 1.0;
        }
    }
    for (cell, count) in small.iter_mut().zip(&counts) {
        *cell /= count;
    }
    let small = imageops::blur(
        &Field::from_raw(across as u32, down as u32, small).expect("a value a cell"),
        SPREAD / 4.0,
    )
    .into_raw();
    // Each pixel's two cells and its weight between them, along each axis.
    let between = |length: usize, cells: usize| -> Vec<(usize, usize, f32)> {
        (0..length)
            .map(|at| {
                let place = ((at as f32 + 0.5) / 4.0 - 0.5).clamp(0.0, (cells - 1) as f32);
                let low = place.floor() as usize;
                (low, (low + 1).min(cells - 1), place - low as f32)
            })
            .collect()
    };
    let (columns, rows) = (between(width, across), between(height, down));
    let mut out = Vec::with_capacity(width * height);
    for &(top, bottom, fy) in &rows {
        let (top, bottom) = (
            &small[top * across..][..across],
            &small[bottom * across..][..across],
        );
        out.extend(columns.iter().map(|&(left, right, fx)| {
            let upper = top[left] + (top[right] - top[left]) * fx;
            let lower = bottom[left] + (bottom[right] - bottom[left]) * fx;
            upper + (lower - upper) * fy
        }));
    }
    out
}

/// `values` where `presence` holds them, a `width` by `height` field, blurred
/// by `sigma` over those alone.
fn smoothed(width: u32, height: u32, values: &[f32], presence: &[f32], sigma: f32) -> Vec<f32> {
    let field = |values: &[f32]| {
        imageops::blur(
            &Field::from_raw(width, height, values.to_vec()).expect("a value a pixel"),
            sigma,
        )
        .into_raw()
    };
    let (total, weight) = (field(values), field(presence));
    total
        .iter()
        .zip(&weight)
        .map(|(total, weight)| total / weight.max(1e-3))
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

    /// An edit that dimmed the paper further than the middle tones, as FLUX.3
    /// and Qwen-Image do, comes back to the original's paper under the mask:
    /// one colour transform for the window met the middle tones, and the local
    /// differences, spread over paper and middle tones alike, left the paper
    /// short.
    #[test]
    fn paper_dimmed_past_the_middle_tones_comes_back() {
        let original = RgbImage::from_fn(160, 96, |x, _| {
            Rgb([if x % 8 < 4 { 40 + x as u8 } else { 250 }; 3])
        });
        let edited = RgbImage::from_fn(160, 96, |x, y| {
            let level = original.get_pixel(x, y).0[0];
            Rgb([if level == 250 { 225 } else { level }; 3])
        });
        let mask = GrayImage::from_fn(160, 96, |x, y| {
            Luma([if (64..96).contains(&x) && (32..64).contains(&y) {
                255
            } else {
                0
            }])
        });
        let got = matched(&original, &edited, &mask).get_pixel(84, 48).0;
        assert!(got.iter().all(|got| got.abs_diff(250) <= 2), "{got:?}");
    }

    /// A drawing whose channels stray a level apart, one way where the edit
    /// erased lettering the mask left out and the other way on the paper, as
    /// a decoder's rounding leaves them, keeps a grey fill grey under a mask
    /// too large for the local differences to reach: a curve for each channel
    /// took the erased lettering for the paper in one channel and not another,
    /// and tinted a grey page pink.
    #[test]
    fn a_grey_fill_stays_grey() {
        let original = RgbImage::from_fn(400, 300, |x, y| {
            Rgb([if x < 60 && y % 8 < 4 { 0 } else { 250 }; 3])
        });
        let mask = GrayImage::from_fn(400, 300, |x, y| {
            Luma([if (100..300).contains(&x) && (50..250).contains(&y) {
                255
            } else {
                0
            }])
        });
        let edited = RgbImage::from_fn(400, 300, |x, y| {
            Rgb(
                match (mask.get_pixel(x, y).0[0], original.get_pixel(x, y).0[0]) {
                    (255, _) => [250; 3],
                    (_, 0) => [251, 250, 249],
                    _ => [249, 250, 251],
                },
            )
        });
        let got = matched(&original, &edited, &mask).get_pixel(200, 150).0;
        assert!(got.iter().all(|&channel| channel == got[0]), "{got:?}");
    }
}
