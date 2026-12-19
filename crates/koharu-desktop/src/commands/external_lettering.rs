//! Prototype for a local white-matte round trip. The caller owns alignment and
//! explicitly selects donor areas. Detection geometry supplies ownership seeds;
//! only the canvas, not the detector rectangle, bounds a recovered stroke.

use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Area {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Area {
    fn contains(self, x: u32, y: u32) -> bool {
        x.checked_sub(self.x).is_some_and(|n| n < self.width)
            && y.checked_sub(self.y).is_some_and(|n| n < self.height)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Invalid {
    Dimensions,
    Buffer,
    Area,
    Blank,
}

/// Straight-alpha RGBA cropped to its ink bounds and positioned on the page.
/// The index refers to the caller's seed, not a newly invented scene identifier.
#[derive(Debug)]
pub(super) struct Patch {
    pub seed: usize,
    pub bounds: Area,
    pub rgba: Vec<[u8; 4]>,
}

fn pixel_count(width: u32, height: u32) -> Result<usize, Invalid> {
    let len = u64::from(width) * u64::from(height);
    if len == 0 || len > 16_777_216 {
        return Err(Invalid::Dimensions);
    }
    Ok(len as usize)
}

/// Composite a source page's RGB onto white through its existing glyph mask.
pub(super) fn white_export(
    width: u32,
    height: u32,
    source: &[[u8; 3]],
    mask: &[u8],
) -> Result<Vec<[u8; 3]>, Invalid> {
    let len = pixel_count(width, height)?;
    if source.len() != len || mask.len() != len {
        return Err(Invalid::Buffer);
    }
    Ok(source
        .iter()
        .zip(mask)
        .map(|(pixel, &opacity)| {
            pixel.map(|v| 255 - (((255 - u16::from(v)) * u16::from(opacity) + 127) / 255) as u8)
        })
        .collect())
}

fn neighbors(i: usize, width: usize, height: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (i % width, i / width);
    let range = x.saturating_sub(1)..=(x + 1).min(width - 1);
    (y.saturating_sub(1)..=(y + 1).min(height - 1))
        .flat_map(move |row| range.clone().map(move |col| row * width + col))
}

fn strength(pixel: [u8; 3]) -> u8 {
    255 - pixel.into_iter().min().unwrap_or(255)
}

/// Unmatte on white without inventing a white rectangle or forcing colored
/// pixels to gray. The minimum possible alpha makes one channel zero, while
/// compositing back over white reconstructs the input to within rounding.
fn unmatte(pixel: [u8; 3]) -> [u8; 4] {
    let alpha = strength(pixel);
    if alpha == 0 {
        return [0; 4];
    }
    let channel = |v: u8| {
        let a = u16::from(alpha);
        (((u16::from(v) + a - 255) * 255 + a / 2) / a) as u8
    };
    [
        channel(pixel[0]),
        channel(pixel[1]),
        channel(pixel[2]),
        alpha,
    ]
}

pub(super) fn recover(
    width: u32,
    height: u32,
    returned: &[[u8; 3]],
    seeds: &[Area],
) -> Result<Vec<Patch>, Invalid> {
    let len = pixel_count(width, height)?;
    if returned.len() != len {
        return Err(Invalid::Buffer);
    }
    if seeds.is_empty()
        || seeds.len() > 256
        || seeds.iter().any(|s| {
            s.width == 0
                || s.height == 0
                || s.x > width
                || s.y > height
                || s.width > width - s.x
                || s.height > height - s.y
        })
    {
        return Err(Invalid::Area);
    }
    let (w, h) = (width as usize, height as usize);
    let mut seen = vec![false; len];
    let mut owner = vec![0u16; len];
    let mut queue = VecDeque::new();
    let mut component = Vec::new();
    let mut hits = vec![0usize; seeds.len()];
    for start in 0..len {
        if seen[start] || strength(returned[start]) < 40 {
            continue;
        }
        seen[start] = true;
        queue.push_back(start);
        component.clear();
        hits.fill(0);
        while let Some(pixel) = queue.pop_front() {
            component.push(pixel);
            for next in neighbors(pixel, w, h) {
                if !seen[next] && strength(returned[next]) >= 40 {
                    seen[next] = true;
                    queue.push_back(next);
                }
            }
        }
        if component.len() < 2 {
            continue;
        }
        let (left, top, right, bottom) = bounds_of(component.iter().copied(), w);
        for (index, seed) in seeds.iter().enumerate() {
            if left >= seed.x + seed.width
                || right < seed.x
                || top >= seed.y + seed.height
                || bottom < seed.y
            {
                continue;
            }
            hits[index] = component
                .iter()
                .filter(|&&pixel| seed.contains((pixel % w) as u32, (pixel / w) as u32))
                .count();
        }
        let best = hits.iter().copied().max().unwrap_or(0);
        // Ambiguous components are left out for manual review, rather than pasted twice.
        if best == 0 || best.saturating_mul(8) < component.len() {
            continue;
        }
        let mut winners = hits.iter().enumerate().filter(|&(_, &n)| n == best);
        let Some((winner, _)) = winners.next() else {
            continue;
        };
        if winners.next().is_some() {
            continue;
        }
        for &pixel in &component {
            owner[pixel] = (winner + 1) as u16;
        }
    }
    // Keep a weak fringe from the original return, but don't let it connect
    // neighbouring labels into one component or leak between ambiguous layers.
    let mut owned = vec![Vec::new(); seeds.len()];
    for (pixel, &label) in owner.iter().enumerate() {
        let label = if label != 0 {
            label
        } else if (8..40).contains(&strength(returned[pixel])) {
            let mut adjacent = neighbors(pixel, w, h).map(|j| owner[j]).filter(|&n| n != 0);
            match adjacent.next() {
                Some(candidate) if adjacent.all(|n| n == candidate) => candidate,
                _ => 0,
            }
        } else {
            0
        };
        if label != 0 {
            owned[usize::from(label - 1)].push(pixel);
        }
    }

    let mut patches = Vec::new();
    let mut total = 0usize;
    for (seed, pixels) in owned.into_iter().enumerate().filter(|(_, p)| !p.is_empty()) {
        let (x, y, right, bottom) = bounds_of(pixels.iter().copied(), w);
        let bounds = Area {
            x,
            y,
            width: right - x + 1,
            height: bottom - y + 1,
        };
        let patch_len = pixel_count(bounds.width, bounds.height)?;
        total += patch_len;
        if total > len.saturating_mul(2) {
            return Err(Invalid::Dimensions);
        }
        let mut rgba = vec![[0; 4]; patch_len];
        for pixel in pixels {
            let col = pixel % w - x as usize;
            let row = pixel / w - y as usize;
            rgba[row * bounds.width as usize + col] = unmatte(returned[pixel]);
        }
        patches.push(Patch { seed, bounds, rgba });
    }
    if patches.is_empty() {
        Err(Invalid::Blank)
    } else {
        Ok(patches)
    }
}

fn bounds_of(pixels: impl Iterator<Item = usize>, width: usize) -> (u32, u32, u32, u32) {
    pixels.fold(
        (u32::MAX, u32::MAX, 0, 0),
        |(left, top, right, bottom), i| {
            let (x, y) = ((i % width) as u32, (i / width) as u32);
            (left.min(x), top.min(y), right.max(x), bottom.max(y))
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(x: u32, y: u32, width: u32, height: u32) -> Area {
        Area {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn export_masks_art_without_moving_ink() {
        let src = [[10, 20, 30], [7, 60, 230], [0; 3]];
        assert_eq!(
            white_export(3, 1, &src, &[0, 255, 128]).unwrap(),
            [[255; 3], src[1], [127; 3]]
        );
    }

    #[test]
    fn recovered_ink_can_cross_detector_and_touch_canvas_edge() {
        let mut page = [[255; 3]; 64];
        for x in 0..6 {
            page[16 + x] = [18, 88, 190];
        }
        page[22] = [231, 245, 246];
        let patches = recover(8, 8, &page, &[area(2, 2, 2, 2)]).unwrap();
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].bounds, area(0, 2, 7, 1));
        assert_eq!(patches[0].rgba[0][3], 237);
        assert_eq!(patches[0].rgba[6][3], 24);
    }

    #[test]
    fn overlapping_seeds_do_not_duplicate_ink() {
        let mut page = [[255; 3]; 64];
        page[9..13].fill([0; 3]);
        let a = area(1, 1, 4, 2);
        let b = area(3, 1, 4, 2);
        let patches = recover(8, 8, &page, &[a, b]).unwrap();
        assert_eq!(patches.len(), 1);
        assert_eq!(patches[0].seed, 0);
        assert_eq!(recover(8, 8, &page, &[a, a]).unwrap_err(), Invalid::Blank);
    }

    #[test]
    fn white_pixels_and_disconnected_foreign_mark_are_not_pasted() {
        let mut page = [[255; 3]; 64];
        page[9..11].fill([25; 3]);
        page[29..31].fill([0; 3]);
        page[41..43].fill([25; 3]);
        let patches = recover(8, 8, &page, &[area(0, 1, 4, 5)]).unwrap();
        assert_eq!(patches[0].bounds, area(1, 1, 2, 5));
        assert_eq!(patches[0].rgba[4], [0; 4]);
    }

    #[test]
    fn rejects_bad_geometry_and_blank_returns() {
        let page = [[255; 3]; 16];
        assert_eq!(
            recover(4, 4, &page, &[area(0, 0, 4, 4)]).unwrap_err(),
            Invalid::Blank
        );
        assert_eq!(
            recover(4, 4, &page, &[area(u32::MAX, 0, 2, 2)]).unwrap_err(),
            Invalid::Area
        );
        assert_eq!(
            recover(4, 5, &page, &[area(0, 0, 4, 4)]).unwrap_err(),
            Invalid::Buffer
        );
        assert_eq!(
            recover(u32::MAX, u32::MAX, &page, &[]).unwrap_err(),
            Invalid::Dimensions
        );
    }

    #[test]
    fn unmatting_preserves_colored_ink_over_white() {
        let original = [180, 34, 190];
        let rgba = unmatte(original);
        for i in 0..3 {
            let alpha = u16::from(rgba[3]);
            let mixed = ((u16::from(rgba[i]) * alpha + 127) / 255 + 255 - alpha) as u8;
            assert!(mixed.abs_diff(original[i]) <= 1);
        }
    }
}
