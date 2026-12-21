//! Assigns complete translated ink components to editable regions.
//!
//! The input is a transparent lettering layer, in page coordinates. Detection
//! boxes are hints for ownership, never clipping masks. The caller can composite
//! unassigned nontransparent pixels as a free lettering layer or assign them a
//! hand-drawn region. This module never modifies or discards pixels.

use std::{cmp::Ordering, collections::HashMap};

use image::RgbaImage;
use kurbo::Rect;

/// One entry per input pixel in row-major order. A transparent pixel and
/// free lettering both have no owner; the source alpha distinguishes them.
pub(crate) struct LetteringOwnership {
    pub(crate) owners: Vec<Option<usize>>,
}

#[derive(Clone, Copy)]
struct Bounds {
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
}

impl Bounds {
    fn from_rect(rect: Rect, width: u32, height: u32) -> Option<Self> {
        if ![rect.x0, rect.x1, rect.y0, rect.y1]
            .into_iter()
            .all(f64::is_finite)
            || rect.x0 >= rect.x1
            || rect.y0 >= rect.y1
        {
            return None;
        }
        // Convert to the range of pixel centers in the half-open rectangle.
        let sample = |v: f64, limit| (v - 0.5).ceil().clamp(0.0, f64::from(limit)) as u32;
        let bounds = Self {
            x0: sample(rect.x0, width),
            y0: sample(rect.y0, height),
            x1: sample(rect.x1, width),
            y1: sample(rect.y1, height),
        };
        (bounds.x0 < bounds.x1 && bounds.y0 < bounds.y1).then_some(bounds)
    }

    fn intersect(self, other: Self) -> bool {
        self.x0 < other.x1 && other.x0 < self.x1 && self.y0 < other.y1 && other.y0 < self.y1
    }

    fn area(self) -> u64 {
        u64::from(self.x1 - self.x0) * u64::from(self.y1 - self.y0)
    }

    fn add(&mut self, run: Run) {
        self.x0 = self.x0.min(run.start);
        self.y0 = self.y0.min(run.y);
        self.x1 = self.x1.max(run.end);
        self.y1 = self.y1.max(run.y + 1);
    }

    fn center_distance2(self, other: Self) -> f64 {
        let dx =
            f64::from(self.x0) + f64::from(self.x1) - f64::from(other.x0) - f64::from(other.x1);
        let dy =
            f64::from(self.y0) + f64::from(self.y1) - f64::from(other.y0) - f64::from(other.y1);
        dx * dx + dy * dy
    }
}

#[derive(Clone, Copy)]
struct Run {
    y: u32,
    start: u32,
    end: u32,
}

impl Run {
    fn overlap(self, rect: Bounds) -> u32 {
        if (rect.y0..rect.y1).contains(&self.y) {
            self.end
                .min(rect.x1)
                .saturating_sub(self.start.max(rect.x0))
        } else {
            0
        }
    }
}

fn root(parents: &mut [usize], mut id: usize) -> usize {
    while parents[id] != id {
        parents[id] = parents[parents[id]];
        id = parents[id];
    }
    id
}

/// Selects exactly one region for each 8-connected alpha component. The score
/// is actual ink overlap, not the component's bounding-box overlap. Ties go to
/// tighter frames, then closer centers, then the first region in supplied order.
pub(crate) fn assign_lettering_regions(layer: &RgbaImage, regions: &[Rect]) -> LetteringOwnership {
    let (width, height) = layer.dimensions();
    let mut owners = vec![None; layer.as_raw().len() / 4];
    let candidates: Vec<_> = regions
        .iter()
        .copied()
        .enumerate()
        .filter_map(|(index, rect)| Bounds::from_rect(rect, width, height).map(|b| (index, b)))
        .collect();
    if candidates.is_empty() {
        return LetteringOwnership { owners };
    }

    // Scan the alpha channel once. Connect runs in adjacent rows rather than
    // maintaining a queue or a label for every pixel on an ordinary sparse page.
    let mut runs: Vec<Run> = Vec::new();
    let mut parents: Vec<usize> = Vec::new();
    let mut rank: Vec<u8> = Vec::new();
    let mut previous = 0..0;
    for (y, row) in layer.as_raw().chunks_exact(width as usize * 4).enumerate() {
        let first = runs.len();
        let mut above = previous.start;
        let mut pixels = row[3..].iter().step_by(4).enumerate().peekable();
        while let Some((x, alpha)) = pixels.next() {
            if *alpha == 0 {
                continue;
            }
            let mut end = x as u32 + 1;
            while pixels.next_if(|(_, a)| **a != 0).is_some() {
                end += 1;
            }
            let start = x as u32;
            let id = runs.len();
            runs.push(Run {
                y: y as u32,
                start,
                end,
            });
            parents.push(id);
            rank.push(0);

            // Endpoints touch for an 8-neighbor diagonal, even when the
            // half-open horizontal ranges do not strictly intersect.
            while above < previous.end && runs[above].end < start {
                above += 1;
            }
            let mut candidate = above;
            while candidate < previous.end && runs[candidate].start <= end {
                let a = root(&mut parents, id);
                let b = root(&mut parents, candidate);
                if a != b {
                    match rank[a].cmp(&rank[b]) {
                        Ordering::Less => parents[a] = b,
                        Ordering::Greater => parents[b] = a,
                        Ordering::Equal => {
                            parents[b] = a;
                            rank[a] += 1;
                        }
                    }
                }
                candidate += 1;
            }
        }
        previous = first..runs.len();
    }

    struct Component {
        bounds: Bounds,
        runs: Vec<Run>,
    }
    let mut components = HashMap::new();
    for (index, run) in runs.into_iter().enumerate() {
        let component = components
            .entry(root(&mut parents, index))
            .or_insert_with(|| Component {
                bounds: Bounds {
                    x0: run.start,
                    x1: run.end,
                    y0: run.y,
                    y1: run.y + 1,
                },
                runs: Vec::new(),
            });
        component.bounds.add(run);
        component.runs.push(run);
    }
    for Component { bounds, runs } in components.into_values() {
        let w = bounds.x1 - bounds.x0;
        let h = bounds.y1 - bounds.y0;
        // Page-spanning hairlines and large, near-solid coverage (return-image
        // edges or residual paper) do not travel with an individual text box.
        // This is deliberately conservative and leaves every such pixel intact
        // in the free layer. Ordinary short punctuation is not a hairline.
        let hairline =
            (w >= (width / 5).max(96) && h <= 4) || (h >= (height / 5).max(96) && w <= 4);
        let broad_fill = w >= width.saturating_sub(width / 4)
            && h >= height.saturating_sub(height / 4)
            && runs.iter().map(|r| u64::from(r.end - r.start)).sum::<u64>() > bounds.area() / 2;
        if hairline || broad_fill {
            continue;
        }
        let best = candidates
            .iter()
            .filter(|(_, rect)| bounds.intersect(*rect))
            .map(|&(idx, rect)| {
                let count: u64 = runs.iter().map(|r| u64::from(r.overlap(rect))).sum();
                (idx, count, rect.area(), rect.center_distance2(bounds))
            })
            .filter(|&(_, count, _, _)| count != 0)
            .max_by(|a, b| {
                a.1.cmp(&b.1)
                    .then_with(|| b.2.cmp(&a.2))
                    .then_with(|| b.3.total_cmp(&a.3))
                    .then_with(|| b.0.cmp(&a.0))
            });
        if let Some((index, _, _, _)) = best {
            for run in runs {
                let base = run.y as usize * width as usize;
                owners[base + run.start as usize..base + run.end as usize].fill(Some(index));
            }
        }
    }
    LetteringOwnership { owners }
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    fn ink(layer: &mut RgbaImage, x: u32, y: u32, alpha: u8) {
        layer.put_pixel(x, y, Rgba([14, 37, 195, alpha]));
    }

    #[test]
    fn a_glyph_that_leaves_and_reenters_overlapping_frames_is_assigned_once() {
        let mut layer = RgbaImage::new(128, 96);
        // Diagonal antialias pixels are part of the same glyph.
        for i in 0..20 {
            ink(&mut layer, i + 10, i + 20, if i == 19 { 1 } else { 255 });
        }
        let result = assign_lettering_regions(
            &layer,
            &[
                Rect::new(0.0, 18.0, 26.0, 34.0),
                Rect::new(12.0, 29.0, 27.0, 35.0),
            ],
        );
        assert_eq!(result.owners.iter().filter(|x| **x == Some(0)).count(), 20);
        assert_eq!(result.owners.iter().filter(|x| x.is_some()).count(), 20);
        assert_eq!(layer.get_pixel(29, 39)[3], 1);
    }

    #[test]
    fn separates_one_component_from_overlapping_neighbor_without_duplicate_ink() {
        let mut layer = RgbaImage::new(128, 96);
        for x in 6..14 {
            ink(&mut layer, x, 10, 255);
        }
        for x in 17..27 {
            ink(&mut layer, x, 10, 255);
        }
        let boxes = [
            Rect::new(4.0, 6.0, 22.0, 20.0),
            Rect::new(7.0, 6.0, 31.0, 20.0),
        ];
        let map = assign_lettering_regions(&layer, &boxes).owners;
        assert_eq!(map.iter().filter(|x| **x == Some(0)).count(), 8);
        assert_eq!(map.iter().filter(|x| **x == Some(1)).count(), 10);
    }

    #[test]
    fn tie_prefers_smallest_frame_then_stable_index() {
        let mut layer = RgbaImage::new(64, 64);
        ink(&mut layer, 10, 20, 255);
        let best = Rect::new(5.0, 15.0, 15.0, 25.0);
        let map =
            assign_lettering_regions(&layer, &[Rect::new(0.0, 0.0, 40.0, 40.0), best, best]).owners;
        assert_eq!(map[20 * 64 + 10], Some(1));
    }

    #[test]
    fn a_wide_border_and_free_lettering_keep_their_original_pixels() {
        let mut layer = RgbaImage::new(320, 220);
        for x in 0..320 {
            ink(&mut layer, x, 24, 255);
        }
        ink(&mut layer, 72, 40, 255);
        ink(&mut layer, 280, 120, 255);
        let result = assign_lettering_regions(&layer, &[Rect::new(0.0, 0.0, 100.0, 70.0)]);
        assert_eq!(result.owners[40 * 320 + 72], Some(0));
        assert_eq!(result.owners[24 * 320 + 20], None);
        assert_eq!(result.owners[120 * 320 + 280], None);
        assert_eq!(layer.get_pixel(20, 24)[3], 255);
        assert_eq!(layer.get_pixel(280, 120)[3], 255);
    }

    #[test]
    fn handles_empty_and_invalid_frames_without_losing_unassigned_ink() {
        let mut layer = RgbaImage::new(50, 48);
        ink(&mut layer, 0, 0, 255);
        let result = assign_lettering_regions(
            &layer,
            &[
                Rect::new(f64::NAN, 0.0, 50.0, 48.0),
                Rect::new(20.0, 20.0, 10.0, 10.0),
            ],
        );
        assert!(result.owners.iter().all(Option::is_none));
        let layer = RgbaImage::new(0, 0);
        assert!(assign_lettering_regions(&layer, &[]).owners.is_empty());
    }
}
