//! Registration of sparse white/transparent translation sheets without markers.
//! Different languages need not share characters: only independent, well-spread
//! text locations can vote for a small page-wide scale and translation.
use image::{Rgba, RgbaImage, imageops};
use kurbo::Rect;

const PROBE: u32 = 256;
const TOLERANCE: f64 = 2.6;
const MAX_SHIFT: f64 = 14.0;
const MAX_ZOOM: f64 = 0.09;

#[derive(Clone, Copy, Debug)]
struct Point(f64, f64);
#[derive(Clone, Copy, Debug)]
struct Transform {
    scale: f64,
    x: f64,
    y: f64,
}
impl Transform {
    const IDENTITY: Self = Self {
        scale: 1.0,
        x: 0.0,
        y: 0.0,
    };
    fn between(a: (Point, Point), b: (Point, Point)) -> Option<Self> {
        let (x, y) = (b.0.0 - a.0.0, b.0.1 - a.0.1);
        let norm = x * x + y * y;
        if norm < 55.0 * 55.0 {
            return None;
        }
        let scale = (x * (b.1.0 - a.1.0) + y * (b.1.1 - a.1.1)) / norm;
        Self::through(scale, a.0, a.1)
    }
    fn through(scale: f64, reference: Point, observed: Point) -> Option<Self> {
        let x = observed.0 - scale * reference.0;
        let y = observed.1 - scale * reference.1;
        let middle = f64::from(PROBE) / 2.0;
        ((scale - 1.0).abs() <= MAX_ZOOM
            && (x + (scale - 1.0) * middle).abs() <= MAX_SHIFT
            && (y + (scale - 1.0) * middle).abs() <= MAX_SHIFT)
            .then_some(Self { scale, x, y })
    }
    fn error(self, (ref_pos, obs): (Point, Point)) -> f64 {
        (obs.0 - self.x - self.scale * ref_pos.0).hypot(obs.1 - self.y - self.scale * ref_pos.1)
    }
}

fn ink(p: Rgba<u8>) -> bool {
    let rgb = u32::from(p.0[..3].into_iter().copied().min().unwrap_or(255));
    (255 - rgb) * u32::from(p[3]) > 55 * 255
}

fn samples(image: &RgbaImage, anchors: &[Rect]) -> Vec<(Point, Point)> {
    let probe = imageops::resize(image, PROBE, PROBE, imageops::FilterType::Triangle);
    let fraction = probe.pixels().filter(|&p| ink(*p)).count() as f64 / f64::from(PROBE * PROBE);
    // Illustrated pages and blank pages do not belong to the sheet solver.
    if !(0.0015..=0.22).contains(&fraction) {
        return vec![];
    }
    let sx = f64::from(PROBE) / f64::from(image.width());
    let sy = f64::from(PROBE) / f64::from(image.height());
    let boxes: Vec<_> = anchors
        .iter()
        .take(512)
        .map(|a| Rect::new(a.x0 * sx, a.y0 * sy, a.x1 * sx, a.y1 * sy))
        .collect();
    let windows: Vec<_> = boxes
        .iter()
        .map(|a| Rect::new(a.x0 - 18.0, a.y0 - 18.0, a.x1 + 18.0, a.y1 + 18.0))
        .collect();
    let limit = f64::from(PROBE);
    let mut pairs = Vec::new();
    for (i, a) in boxes.iter().enumerate() {
        if !(2.0..=92.0).contains(&a.width()) || !(2.0..=90.0).contains(&a.height()) {
            continue;
        }
        let win = windows[i];
        let neighbors: Vec<_> = windows
            .iter()
            .enumerate()
            .filter(|(j, w)| *j != i && win.intersect(**w).area() > 0.0)
            .map(|(j, _)| boxes[j])
            .collect();
        // Expanded search neighborhoods can overlap on real pages. Compare
        // distances to the original rectangles, not the overlapping windows.
        // At ambiguous boundaries neither region gets that pixel as evidence.
        let distance = |r: Rect, x: f64, y: f64| {
            0.0f64
                .max(r.x0 - x)
                .max(x - r.x1)
                .hypot(0.0f64.max(r.y0 - y).max(y - r.y1))
        };
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for y in win.y0.max(0.0).floor() as u32..win.y1.min(limit).ceil() as u32 {
            for x in win.x0.max(0.0).floor() as u32..win.x1.min(limit).ceil() as u32 {
                if ink(*probe.get_pixel(x, y)) {
                    let (xx, yy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
                    let own = distance(*a, xx, yy);
                    if neighbors
                        .iter()
                        .any(|&other| distance(other, xx, yy) < own + 0.8)
                    {
                        continue;
                    }
                    xs.push(x);
                    ys.push(y);
                }
            }
        }
        let n = xs.len();
        if n < 7 || n as f64 > win.area() * 0.28 {
            continue;
        }
        xs.sort_unstable();
        ys.sort_unstable();
        let inner = |v: &[u32]| (f64::from(v[n / 10]) + f64::from(v[n - 1 - n / 10]) + 1.0) / 2.0;
        let (x, y) = (inner(&xs), inner(&ys));
        let (dx, dy) = (
            f64::from(xs[n - 1 - n / 10] - xs[n / 10] + 1),
            f64::from(ys[n - 1 - n / 10] - ys[n / 10] + 1),
        );
        // A large frame/artifact or two separate neighborhoods is not a glyph observation.
        if dx > a.width() * 1.55 + 4.0
            || dy > a.height() * 1.55 + 4.0
            || x < win.x0 + 4.0
            || x > win.x1 - 4.0
            || y < win.y0 + 4.0
            || y > win.y1 - 4.0
        {
            continue;
        }
        let center = a.center();
        pairs.push((Point(center.x, center.y), Point(x, y)));
    }
    pairs
}

fn votes(t: Transform, pairs: &[(Point, Point)]) -> (usize, u32, f64) {
    let mut mask = 0_u32;
    let mut sum = 0.0;
    let mut count = 0;
    for &pair in pairs {
        let e = t.error(pair);
        if e <= TOLERANCE {
            count += 1;
            sum += e;
            let p = pair.0;
            mask |= 1 << (usize::from(p.0 >= 128.0) + 2 * usize::from(p.1 >= 128.0));
        }
    }
    (count, mask.count_ones(), sum)
}

fn find(pairs: &[(Point, Point)]) -> Option<Transform> {
    if pairs.len() < 5 {
        return None;
    }
    let qualified = |t| {
        let (count, quadrants, _) = votes(t, pairs);
        count >= 4 && quadrants >= 3 && count * 3 >= pairs.len() * 2
    };
    let mut best = None;
    let mut rank = (0, 0, -f64::INFINITY);
    let mut alternates = Vec::new();
    for (i, &a) in pairs.iter().enumerate() {
        for t in std::iter::once(Transform::through(1.0, a.0, a.1))
            .chain(pairs[..i].iter().map(|&b| Transform::between(a, b)))
            .flatten()
        {
            let (n, q, error) = votes(t, pairs);
            if !qualified(t) {
                continue;
            }
            if (n, q, -error) > rank {
                best = Some(t);
                rank = (n, q, -error);
            }
            alternates.push((t, n, q, error));
        }
    }
    let init = best?;
    // If two materially different transforms have essentially the same evidence, use neither.
    if alternates.iter().any(|&(t, n, q, err)| {
        n == rank.0
            && q == rank.1
            && err <= -rank.2 + 0.35
            && ((t.x - init.x).abs().max((t.y - init.y).abs())
                + 128.0 * (t.scale - init.scale).abs())
                > 3.5
    }) {
        return None;
    }
    let mut source = Point(0.0, 0.0);
    let mut returned = Point(0.0, 0.0);
    let inliers: Vec<_> = pairs
        .iter()
        .copied()
        .filter(|&pair| init.error(pair) <= TOLERANCE)
        .collect();
    for &(a, b) in &inliers {
        source.0 += a.0;
        source.1 += a.1;
        returned.0 += b.0;
        returned.1 += b.1;
    }
    let n = inliers.len() as f64;
    source.0 /= n;
    source.1 /= n;
    returned.0 /= n;
    returned.1 /= n;
    let (mut dot, mut norm) = (0.0, 0.0);
    for &(a, b) in &inliers {
        let (x, y) = (a.0 - source.0, a.1 - source.1);
        norm += x * x + y * y;
        dot += x * (b.0 - returned.0) + y * (b.1 - returned.1);
    }
    let span = |axis: fn(Point) -> f64| {
        let (lo, hi) = inliers
            .iter()
            .map(|pair| axis(pair.0))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            });
        hi - lo
    };
    if norm < 1500.0 || !norm.is_finite() || span(|p| p.0) < 55.0 || span(|p| p.1) < 65.0 {
        return None;
    }
    let mut scale = dot / norm;
    if (scale - 1.0).abs() < 0.008 {
        scale = 1.0;
    }
    let refined = Transform::through(scale, source, returned)?;
    let before: f64 = inliers
        .iter()
        .map(|&p| Transform::IDENTITY.error(p))
        .sum::<f64>()
        / n;
    let after: f64 = inliers.iter().map(|&p| refined.error(p)).sum::<f64>() / n;
    (qualified(refined) && before >= 2.6 && before - after >= 1.9 && after <= before * 0.45)
        .then_some(refined)
}

pub(super) fn register_sparse_sheet(fitted: &RgbaImage, anchors: &[Rect]) -> Option<RgbaImage> {
    if fitted.width().min(fitted.height()) < 100 || anchors.len() < 5 {
        return None;
    }
    let t = find(&samples(fitted, anchors))?;
    let (w, h) = fitted.dimensions();
    let x = (t.x * f64::from(w) / f64::from(PROBE)).round() as i64;
    let y = (t.y * f64::from(h) / f64::from(PROBE)).round() as i64;
    let matte = if [
        fitted[(0, 0)],
        fitted[(0, h - 1)],
        fitted[(w - 1, 0)],
        fitted[(w - 1, h - 1)],
    ]
    .iter()
    .any(|p| p[3] < 128)
    {
        Rgba([0; 4])
    } else {
        Rgba([255; 4])
    };
    // Crop in donor coordinates, preserving its alpha and pixels. Existing
    // glyph ownership is assigned later and never clipped to an anchor.
    let (crop_w, crop_h) = (
        (f64::from(w) * t.scale).round() as u32,
        (f64::from(h) * t.scale).round() as u32,
    );
    let mut crop = RgbaImage::from_pixel(crop_w, crop_h, matte);
    imageops::replace(&mut crop, fitted, -x, -y);
    Some(if crop.dimensions() == (w, h) {
        crop
    } else {
        imageops::resize(&crop, w, h, imageops::FilterType::Lanczos3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTERS: [(u32, u32); 6] = [
        (43, 44),
        (123, 52),
        (203, 43),
        (51, 172),
        (137, 202),
        (203, 185),
    ];
    const BLACK: Rgba<u8> = Rgba([18, 18, 18, 255]);
    const WHITE: Rgba<u8> = Rgba([255; 4]);
    fn anchors() -> Vec<Rect> {
        CENTERS
            .iter()
            .map(|&(x, y)| {
                Rect::new(
                    f64::from(x - 8),
                    f64::from(y - 11),
                    f64::from(x + 8),
                    f64::from(y + 11),
                )
            })
            .collect()
    }
    fn blocks(points: &[(u32, u32)], paper: Rgba<u8>) -> RgbaImage {
        let mut image = RgbaImage::from_pixel(256, 256, paper);
        for (i, &(x, y)) in points.iter().enumerate() {
            for yy in y - 6..y + 6 {
                for xx in x - 4..x + 4 {
                    if i % 2 == 0 || (xx as i32 - x as i32).abs() < 2 || yy % 4 < 2 {
                        image.put_pixel(xx, yy, BLACK);
                    }
                }
            }
        }
        image
    }

    #[test]
    fn sparse_changed_letters_align_by_independent_locations_without_markers() {
        let returned: Vec<_> = CENTERS.into_iter().map(|(x, y)| (x + 8, y - 6)).collect();
        let output = register_sparse_sheet(&blocks(&returned, WHITE), &anchors()).unwrap();
        for (x, y) in CENTERS {
            assert!(ink(output[(x, y)]));
            assert_eq!(output[(x + 9, y - 6)], WHITE);
        }
    }
    #[test]
    fn uniform_resize_and_offset_are_combined() {
        let returned: Vec<_> = CENTERS
            .iter()
            .map(|&(x, y)| {
                (
                    (f64::from(x) * 0.94 + 13.0).round() as u32,
                    (f64::from(y) * 0.94 + 3.0).round() as u32,
                )
            })
            .collect();
        let output = register_sparse_sheet(&blocks(&returned, WHITE), &anchors()).unwrap();
        for (x, y) in CENTERS {
            assert!(ink(output[(x, y)]));
        }
    }
    #[test]
    fn transparent_sheet_keeps_empty_alpha() {
        let returned: Vec<_> = CENTERS.iter().map(|&(x, y)| (x - 8, y + 6)).collect();
        let output = register_sparse_sheet(&blocks(&returned, Rgba([0; 4])), &anchors()).unwrap();
        assert_eq!(output[(0, 0)][3], 0);
        for (x, y) in CENTERS {
            assert!(ink(output[(x, y)]));
        }
    }
    #[test]
    fn aligned_blank_or_dense_input_has_no_automatic_transform() {
        assert!(register_sparse_sheet(&blocks(&CENTERS, WHITE), &anchors()).is_none());
        assert!(
            register_sparse_sheet(&RgbaImage::from_pixel(256, 256, WHITE), &anchors()).is_none()
        );
        assert!(
            register_sparse_sheet(&RgbaImage::from_pixel(256, 256, BLACK), &anchors()).is_none()
        );
    }
    #[test]
    fn one_moved_balloon_or_mixed_movement_does_not_shift_page() {
        let mut points = CENTERS;
        points[0].0 += 10;
        assert!(register_sparse_sheet(&blocks(&points, WHITE), &anchors()).is_none());
        for (i, (x, y)) in points.iter_mut().enumerate() {
            if i % 2 == 0 {
                *x += 5;
                *y += 7;
            } else {
                *x -= 9;
                *y -= 7;
            }
        }
        assert!(register_sparse_sheet(&blocks(&points, WHITE), &anchors()).is_none());
    }
    #[test]
    fn too_few_or_concentrated_correspondences_are_rejected() {
        let mut pairs: Vec<_> = CENTERS[..4]
            .iter()
            .map(|&(x, y)| {
                (
                    Point(x as f64, y as f64),
                    Point(x as f64 + 7.0, y as f64 + 5.0),
                )
            })
            .collect();
        assert!(find(&pairs).is_none());
        pairs = (0..7)
            .map(|i| {
                (
                    Point(3.0 + 9.0 * i as f64, 40.0),
                    Point(9.0 + 9.0 * i as f64, 46.0),
                )
            })
            .collect();
        assert!(find(&pairs).is_none());
    }
}
