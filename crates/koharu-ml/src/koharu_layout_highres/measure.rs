//! The shape and typography of lettering, on the page under its mask.
//! RF-DETR's postprocessing stays as upstream has it: `glyph_mask` reshapes a
//! lettering mask after it, and `Lettering::typography` measures one when a
//! caller asks.

use std::collections::HashMap;

use image::{GrayImage, ImageBuffer, Luma, RgbImage, imageops};
use imageproc::{
    distance_transform::{Norm, euclidean_squared_distance_transform},
    filter::gaussian_blur_f32,
    gradients::{horizontal_sobel, vertical_sobel},
    morphology::{close, dilate},
    region_labelling::{Connectivity, connected_components},
};
use koharu_leptonica::{color_segment, find_stroke_width, otsu_adaptive_threshold};
use serde::Serialize;

use super::{Lettering, Mask, outlined::outlined};

/// What a detection's lettering shows.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Typography {
    /// Whether the lines run down the page: the lettering's block is longer
    /// that way, at its tilt, or its ink stands in columns, as a balloon of
    /// several short columns, wider than tall, has it.
    pub vertical: bool,
    /// How far the lines turn clockwise from horizontal, or from vertical for
    /// vertical lines, in degrees within ±45°: the commonest direction of the
    /// block's edges. A turn under `UPRIGHT`, or one that moves the lines'
    /// far end by less than a stroke, is 0: it can't be told from the glyphs'
    /// ragged edges, and lettering is upright far more often than not.
    pub tilt: f32,
    /// How broad the lines are across, in pixels, about a CJK glyph's em:
    /// the ink's profile across the lines splits into a run for each, and
    /// of the runs at least as broad as the one holding the median of the
    /// ink, the one holding their median is the size, so neither ruby, a
    /// stray mark, nor a line of kana narrower than the em counts.
    pub size: f32,
    pub stroke_width: Option<f32>,
    /// The commonest colour segment under the ink, and around it.
    pub ink: Option<[u8; 3]>,
    pub paper: Option<[u8; 3]>,
    /// The band of one colour around the glyphs, as lettering over art has.
    pub outline: Option<Outline>,
}

/// A lettering's outline: a band of one colour, unlike the ink's, around its
/// glyphs, with something else past it, as Photoshop's Outside stroke draws.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Outline {
    pub color: [u8; 3],
    /// How far it reaches past the glyphs, in pixels.
    pub width: f32,
}

impl Lettering {
    /// The lettering's typography on `page`, or `None` when its block holds
    /// no ink.
    pub fn typography(&self, page: &RgbImage) -> Option<Typography> {
        let block = block(&self.mask, page.width(), page.height());
        let (crop, ink, [left, top], _) = ink(&block, page, 0, None)?;
        let (width, height) = (block.width, block.height);
        let inside = |x: u32, y: u32| block.pixels[(y * width + x) as usize] != 0;

        // The block's edges are the sides and ends of its lines, and their
        // commonest direction, modulo 90°, is the lines' tilt. The edges'
        // gradients are averaged at four times their angle, which folds sides
        // and ends onto one direction, then again over only the edges within
        // `TILT_REACH` of that average, until it settles. Glyphs narrower
        // than a column's widest, such as ー, っ, and !!, make its sides
        // ragged, and their leaning edges pulled the plain average of 41
        // upright texts on 8 Manga109 spreads up to 7° off; a turned block
        // turns all of its edges. Leptonica's skew finder, scoring the
        // ink's profiles, flipped direction on 14% of blocks turned by up to
        // 20° and followed only 82% of the turn; the block's hull, by its
        // minimum-area rectangle or narrowest side, tilted wherever columns
        // of uneven length step. Only the block's body counts, the parts at
        // least a tenth the size of its largest: a stray fragment of a
        // neighbour's mask is no line.
        let shape = GrayImage::from_raw(width, height, block.pixels.clone())
            .expect("a mask holds a byte a pixel");
        let parts = connected_components(&shape, Connectivity::Eight, Luma([0]));
        let mut sizes = HashMap::<u32, u32>::new();
        for part in parts.pixels().filter(|part| part.0[0] != 0) {
            *sizes.entry(part.0[0]).or_default() += 1;
        }
        let largest = sizes.values().copied().max().unwrap_or(0);
        let body = |part: u32| part != 0 && 10 * sizes[&part] >= largest;
        // A border, so the edges at the crop's sides have gradients too.
        let border = 4;
        let body_image = GrayImage::from_fn(width + 2 * border, height + 2 * border, |x, y| {
            let inside = (border..border + width).contains(&x)
                && (border..border + height).contains(&y)
                && body(parts.get_pixel(x - border, y - border).0[0]);
            Luma([if inside { 255 } else { 0 }])
        });
        let smooth = gaussian_blur_f32(&body_image, 1.5);
        let (across, down) = (horizontal_sobel(&smooth), vertical_sobel(&smooth));
        // A direction in degrees, modulo 90°, within ±45°.
        let fold = |degrees: f64| (degrees + 45.0).rem_euclid(90.0) - 45.0;
        let edges: Vec<(f64, f64)> = across
            .pixels()
            .zip(down.pixels())
            .map(|(gx, gy)| (f64::from(gx.0[0]), f64::from(gy.0[0])))
            .filter(|&(gx, gy)| gx != 0.0 || gy != 0.0)
            .map(|(gx, gy)| (fold(gy.atan2(gx).to_degrees()), gx.hypot(gy)))
            .collect();
        let (cosine, sine) =
            edges
                .iter()
                .fold((0.0, 0.0), |(cosine, sine), &(direction, strength)| {
                    let angle = 4.0 * direction.to_radians();
                    (
                        cosine + strength * angle.cos(),
                        sine + strength * angle.sin(),
                    )
                });
        let mut angle = (f64::atan2(sine, cosine) / 4.0).to_degrees();
        for _ in 0..8 {
            let (turn, weight) = edges
                .iter()
                .map(|&(direction, strength)| (fold(direction - angle), strength))
                .filter(|(turn, _)| turn.abs() <= TILT_REACH)
                .fold((0.0, 0.0), |(turn, weight), (by, strength)| {
                    (turn + by * strength, weight + strength)
                });
            if weight == 0.0 {
                break;
            }
            let shift = turn / weight;
            angle = fold(angle + shift);
            if shift.abs() < 0.01 {
                break;
            }
        }
        let angle = angle as f32;

        // The lines run along the body's longer extent at that angle, or
        // down its columns.
        let (sin, cos) = angle.to_radians().sin_cos();
        let (mut along_x, mut along_y) = ((f32::MAX, f32::MIN), (f32::MAX, f32::MIN));
        for (x, y, part) in parts.enumerate_pixels() {
            if body(part.0[0]) {
                let (x, y) = (x as f32, y as f32);
                let (u, v) = (x * cos + y * sin, y * cos - x * sin);
                along_x = (along_x.0.min(u), along_x.1.max(u));
                along_y = (along_y.0.min(v), along_y.1.max(v));
            }
        }
        let (extent_x, extent_y) = (along_x.1 - along_x.0 + 1.0, along_y.1 - along_y.0 + 1.0);
        // By its shape alone, every misreading found among 647 letterings on
        // 24 Manga109 spreads and 8 Chinese pages, 17 of them, was a block of
        // columns wider than tall read as horizontal; so only a block read as
        // horizontal is asked whether its ink stands in columns.
        let longer_down = if (extent_x - extent_y).abs() < 1.0 {
            height > width
        } else {
            extent_y > extent_x
        };
        let vertical =
            longer_down || columns(&ink, if angle.abs() < UPRIGHT { 0.0 } else { angle });
        let length = if vertical { extent_y } else { extent_x };
        let strokes = |ink: &GrayImage| {
            let stroke_width = find_stroke_width(ink, 0.15);
            let resolution = (stroke_width.unwrap_or(1.0) / length).atan().to_degrees();
            let tilt = if angle.abs() < resolution.max(UPRIGHT) {
                0.0
            } else {
                angle
            };
            (stroke_width, tilt)
        };
        let outlined = outlined(page, &block, &ink, [left, top], |ink| {
            breadth(ink, vertical, strokes(ink).1)
        });
        let ink = outlined.as_ref().map_or(&ink, |outlined| &outlined.glyphs);
        let (stroke_width, tilt) = strokes(ink);
        let size = breadth(ink, vertical, tilt);

        let (ink_color, paper_color) = match color_segment(&crop, 60, 8, 1, 4) {
            Ok(Some(segments)) => {
                let commonest = |wanted: bool| {
                    let mut counts = vec![0u32; segments.colors.len()];
                    for (x, y, index) in segments.indices.enumerate_pixels() {
                        if inside(x, y) && (ink.get_pixel(x, y).0[0] != 0) == wanted {
                            counts[usize::from(index.0[0])] += 1;
                        }
                    }
                    let (index, &count) =
                        counts.iter().enumerate().max_by_key(|&(_, count)| count)?;
                    (count > 0).then(|| segments.colors[index])
                };
                (commonest(true), commonest(false))
            }
            _ => (None, None),
        };

        Some(Typography {
            vertical,
            tilt,
            size,
            stroke_width,
            ink: outlined
                .as_ref()
                .map_or(ink_color, |outlined| Some(outlined.ink)),
            paper: paper_color,
            outline: match &outlined {
                Some(outlined) => Some(outlined.outline),
                None => outline(page, ink, [left, top], size, ink_color),
            },
        })
    }
}

impl Mask {
    /// The glyphs in an area marked round lettering, as a detection's mask
    /// holds them: `typography` reads the lines' tilt and direction from its
    /// mask's shape, which a marked area's outline, upright or drawn by
    /// hand, doesn't share. They are the parts of one side of `ink`'s split
    /// in the area that don't reach its edge, as a balloon's border or art
    /// running on past the lettering does. The side is the one with more
    /// parts at least a tenth the size of its largest, glyphs standing apart,
    /// `ink`'s own on a tie: a marked area can hold more of a dark balloon
    /// than of the page round it, so `ink` takes the balloon for ink and
    /// light lettering inside it for paper, while the balloon stands as one
    /// part. All of `ink`'s side when neither has a part; `None` when the
    /// area holds no ink.
    pub fn glyphs(&self, page: &RgbImage) -> Option<Mask> {
        // No reach, so the crop is the area's own box on the page.
        let (_, ink, [left, top], _) = ink(self, page, 0, None)?;
        let (width, height) = (self.width, self.height);
        let inside = |x: i64, y: i64| {
            (0..i64::from(width)).contains(&x)
                && (0..i64::from(height)).contains(&y)
                && self.pixels[(y * i64::from(width) + x) as usize] != 0
        };
        let (dx, dy) = (self.x - left, self.y - top);
        let side = |inked: bool| {
            GrayImage::from_fn(width, height, |x, y| {
                let is_ink = ink
                    .get_pixel_checked(x + dx, y + dy)
                    .is_some_and(|pixel| pixel.0[0] != 0);
                Luma([if is_ink == inked && inside(x.into(), y.into()) {
                    255
                } else {
                    0
                }])
            })
        };
        // The side's parts that don't reach the area's edge, and how many of
        // them are at least a tenth the size of the largest.
        let apart = |found: &GrayImage| {
            let parts = connected_components(found, Connectivity::Eight, Luma([0]));
            let labels = parts.pixels().map(|part| part.0[0]).max().unwrap_or(0) as usize + 1;
            let (mut reaches, mut sizes) = (vec![false; labels], vec![0u32; labels]);
            for (x, y, part) in parts.enumerate_pixels() {
                let part = part.0[0] as usize;
                if part == 0 {
                    continue;
                }
                sizes[part] += 1;
                let (x, y) = (i64::from(x), i64::from(y));
                if [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .any(|(across, down)| !inside(x + across, y + down))
                {
                    reaches[part] = true;
                }
            }
            let kept = |part: usize| part != 0 && !reaches[part];
            let largest = (1..labels)
                .filter(|&part| kept(part))
                .map(|part| sizes[part])
                .max();
            let count = largest.map_or(0, |largest| {
                (1..labels)
                    .filter(|&part| kept(part) && 10 * sizes[part] >= largest)
                    .count()
            });
            let pixels: Vec<u8> = parts
                .pixels()
                .map(|part| if kept(part.0[0] as usize) { 255 } else { 0 })
                .collect();
            (count, pixels)
        };
        let found = side(true);
        if found.pixels().all(|pixel| pixel.0[0] == 0) {
            return None;
        }
        let (count, kept) = apart(&found);
        let (other, other_kept) = apart(&side(false));
        let pixels = if other > count {
            other_kept
        } else if count > 0 {
            kept
        } else {
            found.into_raw()
        };
        Some(Mask {
            x: self.x,
            y: self.y,
            width,
            height,
            pixels,
        })
    }
}

/// How broad `ink`'s lines, not all blank, are across at `tilt`: the median of
/// those at least as broad as the median line. A line is as broad as its
/// broadest glyph, and kana are narrower than the em kanji fill: in a text
/// of two kana columns and one with kanji, the median of the three read it a
/// fifth small, which made its stroke read bold.
fn breadth(ink: &GrayImage, vertical: bool, tilt: f32) -> f32 {
    let lines = lines(ink, vertical, tilt);
    let middle = median(&lines).expect("the profile's peak is a run").breadth;
    let broad: Vec<Line> = (lines.into_iter())
        .filter(|line| line.breadth >= middle)
        .collect();
    median(&broad).expect("the median line is broad").breadth as f32
}

/// A line of ink: where it starts across the lines, in pixels from the
/// ink's first, how broad it is, how far its ink reaches along it, and how
/// much ink it holds.
struct Line {
    start: usize,
    breadth: usize,
    length: f32,
    ink: u32,
}

/// `ink`'s lines when they run down the page or across it, at `tilt`, in
/// order across them: the ink's profile across the lines splits into a run
/// for each.
fn lines(ink: &GrayImage, vertical: bool, tilt: f32) -> Vec<Line> {
    let (sin, cos) = tilt.to_radians().sin_cos();
    // Each pixel of ink, across the lines and along them.
    let points: Vec<(f32, f32)> = ink
        .enumerate_pixels()
        .filter(|(_, _, pixel)| pixel.0[0] != 0)
        .map(|(x, y, _)| {
            let (x, y) = (x as f32, y as f32);
            let (u, v) = (x * cos + y * sin, y * cos - x * sin);
            if vertical { (u, v) } else { (v, u) }
        })
        .collect();
    let low = points
        .iter()
        .map(|(across, _)| *across)
        .fold(f32::MAX, f32::min);
    let mut profile = Vec::<u32>::new();
    for (across, _) in &points {
        let bin = (across - low) as usize;
        if profile.len() <= bin {
            profile.resize(bin + 1, 0);
        }
        profile[bin] += 1;
    }
    // Close lines' anti-aliased edges can meet, so a gap is where the
    // profile falls below an eighth of its peak.
    let gap = profile.iter().copied().max().unwrap_or(0) / 8;
    let mut lines = Vec::new();
    let mut start = None;
    for (bin, &count) in profile.iter().chain([&0]).enumerate() {
        match (count > gap, start) {
            (true, None) => start = Some(bin),
            (false, Some(from)) => {
                lines.push(Line {
                    start: from,
                    breadth: bin - from,
                    length: 0.0,
                    ink: profile[from..bin].iter().sum(),
                });
                start = None;
            }
            _ => {}
        }
    }
    let mut line_of = vec![None; profile.len()];
    for (index, line) in lines.iter().enumerate() {
        line_of[line.start..line.start + line.breadth].fill(Some(index));
    }
    let mut reach = vec![(f32::MAX, f32::MIN); lines.len()];
    for (across, along) in &points {
        if let Some(index) = line_of[(across - low) as usize] {
            reach[index] = (reach[index].0.min(*along), reach[index].1.max(*along));
        }
    }
    for (line, (first, last)) in lines.iter_mut().zip(reach) {
        line.length = last - first + 1.0;
    }
    lines
}

/// The line holding the median of the ink, the lines ordered by breadth,
/// which stands for them all: ruby or a stray mark doesn't.
fn median(lines: &[Line]) -> Option<&Line> {
    let mut ordered: Vec<&Line> = lines.iter().collect();
    ordered.sort_unstable_by_key(|line| (line.breadth, line.ink));
    let total: u32 = lines.iter().map(|line| line.ink).sum();
    let mut seen = 0;
    ordered.into_iter().find(|line| {
        seen += line.ink;
        2 * seen >= total
    })
}

/// Whether `ink` stands in columns at `tilt`: its lines down the page are at
/// least three times as long as broad, so each holds a few glyphs, and the
/// gaps between them are wider by half than those between its rows across,
/// as the space between lines is wider than between the glyphs of a line.
/// A single column's parts, such as い's two strokes, lie closer than its
/// glyphs. A line no more than half as broad as the median one is gap: ruby,
/// half its base's size, stands between columns, and its sparse glyphs split
/// into slivers a pixel or two broad, whose gaps had read three short
/// columns with ruby as rows.
fn columns(ink: &GrayImage, tilt: f32) -> bool {
    let broad = |lines: Vec<Line>| -> Vec<Line> {
        let Some(middle) = median(&lines).map(|line| line.breadth) else {
            return lines;
        };
        (lines.into_iter())
            .filter(|line| 2 * line.breadth > middle)
            .collect()
    };
    let (down, across) = (
        broad(lines(ink, true, tilt)),
        broad(lines(ink, false, tilt)),
    );
    let Some(column) = median(&down) else {
        return false;
    };
    // The median gap between neighbouring lines, or 0 for one line.
    let between = |lines: &[Line]| {
        let mut gaps: Vec<f32> = lines
            .windows(2)
            .map(|pair| (pair[1].start - pair[0].start - pair[0].breadth) as f32)
            .collect();
        gaps.sort_unstable_by(f32::total_cmp);
        match gaps.len() {
            0 => 0.0,
            count if count % 2 == 0 => (gaps[count / 2 - 1] + gaps[count / 2]) / 2.0,
            count => gaps[count / 2],
        }
    };
    let (columns, rows) = (between(&down), between(&across));
    column.length >= 3.0 * column.breadth as f32 && columns > rows && columns >= 1.5 * rows
}

/// How far from the band's median colour, in every channel, an outline's
/// pixel lies: JPEG rings next to dark ink.
const OUTLINE_TOLERANCE: u8 = 48;

/// The outline around `glyphs`' set pixels, whose corner is `corner` on
/// `page`, of lettering `size` pixels across its lines and coloured `ink`.
/// The rings of pixels one, two, and more pixels from the glyphs are read
/// outside the lettering's body, the glyphs closed over the gaps between
/// them, which an outline fills too: past the antialiased first ring the
/// band is the second ring's colour, and it ends where that colour falls
/// away most sharply, by at least 0.15 of a ring within two rings, while the
/// rings before keep it. Lettering beside a balloon of the band's colour
/// keeps it past the band on that side, so how much stays past doesn't
/// count. On paper of the band's colour it fades over many rings, toward a
/// panel's border or the art, or never leaves, and the lettering has
/// none.
pub(super) fn outline(
    page: &RgbImage,
    glyphs: &GrayImage,
    [left, top]: [u32; 2],
    size: f32,
    ink: Option<[u8; 3]>,
) -> Option<Outline> {
    let far = (0.4 * size).ceil().max(4.0) as u32;
    let radius = (0.3 * size).round().clamp(2.0, 127.0) as u32;
    // Past the farthest ring, and twice the closing radius, so the closing
    // never reaches the canvas's edge, where imageproc's erosion would keep
    // it.
    let margin = (far + 2).max(2 * radius);
    let (x0, y0) = (left.saturating_sub(margin), top.saturating_sub(margin));
    let x1 = (left + glyphs.width() + margin).min(page.width());
    let y1 = (top + glyphs.height() + margin).min(page.height());
    let mut shape = GrayImage::new(x1 - x0, y1 - y0);
    for (x, y, pixel) in glyphs.enumerate_pixels() {
        if pixel.0[0] != 0 {
            shape.put_pixel(x + left - x0, y + top - y0, Luma([255]));
        }
    }
    let mut body = close(&shape, Norm::LInf, radius as u8);
    fill_holes(&mut body);
    let distance = euclidean_squared_distance_transform(&shape);
    let mut rings: Vec<Vec<[u8; 3]>> = vec![Vec::new(); far as usize + 3];
    for (x, y, squared) in distance.enumerate_pixels() {
        let ring = squared.0[0].sqrt().ceil() as usize;
        if body.get_pixel(x, y).0[0] == 0 && (1..rings.len()).contains(&ring) {
            rings[ring].push(page.get_pixel(x0 + x, y0 + y).0);
        }
    }
    let share = |ring: &[[u8; 3]], color: [u8; 3]| {
        let near = ring
            .iter()
            .filter(|pixel| (0..3).all(|at| pixel[at].abs_diff(color[at]) <= OUTLINE_TOLERANCE))
            .count();
        near as f32 / ring.len().max(1) as f32
    };
    let band = rings.get(2).filter(|ring| ring.len() >= 16)?;
    let color: [u8; 3] = std::array::from_fn(|at| {
        let mut channel: Vec<u8> = band.iter().map(|pixel| pixel[at]).collect();
        channel.sort_unstable();
        channel[channel.len() / 2]
    });
    let unlike_ink = ink.is_none_or(|ink| (0..3).any(|at| ink[at].abs_diff(color[at]) > 80));
    if share(band, color) < 0.8 || !unlike_ink {
        return None;
    }
    let shares: Vec<f32> = rings.iter().map(|ring| share(ring, color)).collect();
    let drop = |ring: usize| shares[ring] - shares[ring + 2];
    let end =
        (2..=far as usize).reduce(|end, ring| if drop(ring) > drop(end) { ring } else { end })?;
    let held = shares[2..=end].iter().sum::<f32>() / (end - 1) as f32;
    (drop(end) >= 0.15 && held >= 0.8 && rings[end + 2].len() >= 16).then_some(Outline {
        color,
        width: end as f32,
    })
}

/// A text or onomatopoeia mask fitted to its glyphs: RF-DETR's mask within
/// its box, which hugs each stroke and its outline but misses counters and
/// parts of strokes, with its block's ink, widened by 2 pixels per 1024 of the
/// page's longer side for anti-aliased edges. The paper or art between glyphs
/// stays out, so inpainting redraws only the lettering. And the box, grown
/// over the glyphs it cuts that the block holds, so that what's cut to the
/// box after keeps them whole.
pub(super) fn glyph_mask(mask: &Mask, bbox: [f32; 4], page: &RgbImage) -> (Mask, [f32; 4]) {
    let (page_width, page_height) = (page.width(), page.height());
    // RF-DETR's mask can stop a few pixels short of a glyph's ends, and LaMa
    // grows even a sliver of ink left outside into a stroke, so the ink may
    // reach as far past the block as the block's closing radius.
    let reach = scaled(6.0, page_width, page_height);
    // RF-DETR predicts each query's mask over the whole page, and a lettering
    // mask can take in specks of other lettering far from its box, whose
    // surroundings then sway the ink split. Its own glyphs can run past the
    // box's ends too, but by less than a glyph, the box's narrower side, and
    // past its sides by no more than the closing radius: a glyph's width
    // further across is the next line, often another lettering's, whose
    // clean-up would cover that lettering's translation.
    let [left, top, right, bottom] = bbox;
    let (width, height) = (right - left, bottom - top);
    let (across, down) = match height >= width {
        true => (reach as f32, width),
        false => (height, reach as f32),
    };
    let clipped = GrayImage::from_fn(mask.width, mask.height, |x, y| {
        let (page_x, page_y) = ((mask.x + x) as f32, (mask.y + y) as f32);
        let kept = mask.pixels[(y * mask.width + x) as usize] != 0
            && (left - across..right + across).contains(&page_x)
            && (top - down..bottom + down).contains(&page_y);
        Luma([if kept { 255 } else { 0 }])
    });
    // A part of the mask that never comes within the closing radius of the
    // box is a speck of other lettering too, such as a balloon's glyph above
    // a tall sound effect, whose clean-up would cover that balloon's
    // translation; a glyph of its own that the box cuts off reaches into it.
    let parts = connected_components(&clipped, Connectivity::Eight, Luma([0]));
    let labels = parts.pixels().map(|part| part.0[0]).max().unwrap_or(0) as usize;
    // Part 0 is the background, never near.
    let mut near = vec![false; labels + 1];
    let radius = reach as f32;
    for (x, y, part) in parts.enumerate_pixels() {
        let (page_x, page_y) = ((mask.x + x) as f32, (mask.y + y) as f32);
        if part.0[0] != 0
            && (left - radius..right + radius).contains(&page_x)
            && (top - radius..bottom + radius).contains(&page_y)
        {
            near[part.0[0] as usize] = true;
        }
    }
    let clipped = GrayImage::from_fn(mask.width, mask.height, |x, y| {
        Luma([if near[parts.get_pixel(x, y).0[0] as usize] {
            255
        } else {
            0
        }])
    });
    let mask = crop(
        &clipped,
        i64::from(mask.x),
        i64::from(mask.y),
        page_width,
        page_height,
    );
    let block = block(&mask, page_width, page_height);
    let Some((_, ink, [left, top], held)) = ink(&block, page, reach, Some(bbox)) else {
        return (mask, bbox);
    };
    let bbox = held.map_or(bbox, |held| {
        let [x0, y0, x1, y1] = held.map(|edge| edge as f32);
        [
            bbox[0].min(x0),
            bbox[1].min(y0),
            bbox[2].max(x1),
            bbox[3].max(y1),
        ]
    });
    let margin = scaled(2.0, page_width, page_height);
    let (left, top) = (
        i64::from(left) - i64::from(margin),
        i64::from(top) - i64::from(margin),
    );
    let mut canvas = GrayImage::new(ink.width() + 2 * margin, ink.height() + 2 * margin);
    for (x, y, pixel) in ink.enumerate_pixels() {
        if pixel.0[0] != 0 {
            canvas.put_pixel(x + margin, y + margin, Luma([255]));
        }
    }
    for (index, _) in mask
        .pixels
        .iter()
        .enumerate()
        .filter(|(_, value)| **value != 0)
    {
        let x = i64::from(mask.x + index as u32 % mask.width) - left;
        let y = i64::from(mask.y + index as u32 / mask.width) - top;
        if (0..i64::from(canvas.width())).contains(&x)
            && (0..i64::from(canvas.height())).contains(&y)
        {
            canvas.put_pixel(x as u32, y as u32, Luma([255]));
        }
    }
    // Inside the box, what the glyphs enclose is a counter or, in lettering
    // outlined in a lighter colour, the glyph's own fill; the ink split takes
    // only the outline there.
    let [box_left, box_top, box_right, box_bottom] = bbox;
    let mut enclosed = canvas.clone();
    fill_holes(&mut enclosed);
    for (x, y, pixel) in enclosed.enumerate_pixels() {
        let (page_x, page_y) = ((left + i64::from(x)) as f32, (top + i64::from(y)) as f32);
        if pixel.0[0] != 0
            && (box_left..box_right).contains(&page_x)
            && (box_top..box_bottom).contains(&page_y)
        {
            canvas.put_pixel(x, y, Luma([255]));
        }
    }
    let fitted = dilate(&canvas, Norm::L2, margin as u8);
    (crop(&fitted, left, top, page_width, page_height), bbox)
}

/// Fills what `canvas`'s marked pixels enclose: unmarked areas its edge
/// can't reach.
fn fill_holes(canvas: &mut GrayImage) {
    let (width, height) = (canvas.width() as usize, canvas.height() as usize);
    if width == 0 || height == 0 {
        return;
    }
    // The background is every pixel that isn't 255, its parts joined 4 ways
    // where their values match; a part reaching the edge is outside, and the
    // rest are holes. A flood from the edge finds the parts outside.
    let pixels: &mut [u8] = canvas.as_mut();
    let mut outside = vec![false; width * height];
    let mut queue = Vec::new();
    let edge = (0..width)
        .flat_map(|x| [x, (height - 1) * width + x])
        .chain((0..height).flat_map(|y| [y * width, y * width + width - 1]));
    for at in edge {
        if pixels[at] != u8::MAX && !outside[at] {
            outside[at] = true;
            queue.push(at);
        }
    }
    while let Some(at) = queue.pop() {
        let (x, y) = (at % width, at / width);
        let neighbours = [
            (x > 0).then(|| at - 1),
            (x + 1 < width).then(|| at + 1),
            (y > 0).then(|| at - width),
            (y + 1 < height).then(|| at + width),
        ];
        for next in neighbours.into_iter().flatten() {
            if !outside[next] && pixels[next] == pixels[at] {
                outside[next] = true;
                queue.push(next);
            }
        }
    }
    for (pixel, outside) in pixels.iter_mut().zip(outside) {
        if *pixel != u8::MAX && !outside {
            *pixel = u8::MAX;
        }
    }
}

/// The lettering's block: `mask` closed and with its holes filled, so its
/// lines are solid and its outline is their sides and ends. The radius is
/// the pipeline's text-mask rule, 6 pixels per 1024 of the page's longer
/// side.
fn block(mask: &Mask, page_width: u32, page_height: u32) -> Mask {
    if mask.width == 0 || mask.height == 0 {
        return mask.clone();
    }
    let radius = scaled(6.0, page_width, page_height);
    // Twice the radius, so the dilation never reaches the canvas's edge,
    // where imageproc's erosion would keep it.
    let pad = 2 * radius;
    let mut canvas = GrayImage::new(mask.width + 2 * pad, mask.height + 2 * pad);
    for (index, _) in mask
        .pixels
        .iter()
        .enumerate()
        .filter(|(_, value)| **value != 0)
    {
        let (x, y) = (index as u32 % mask.width, index as u32 / mask.width);
        canvas.put_pixel(x + pad, y + pad, Luma([255]));
    }
    let mut closed = close(&canvas, Norm::LInf, radius as u8);
    fill_holes(&mut closed);
    let (left, top) = (
        i64::from(mask.x) - i64::from(pad),
        i64::from(mask.y) - i64::from(pad),
    );
    crop(&closed, left, top, page_width, page_height)
}

/// A crop of the page, its ink, its place on the page, and the extent of the
/// glyphs the block holds inside the box, as `ink` finds them.
type Ink = (RgbImage, GrayImage, [u32; 2], Option<[u32; 4]>);

/// The page's crop around the block and the detection's box, `reach` pixels
/// wider than the block and than the box widened by its line on every side,
/// its ink, the crop's place on the page, and the extent of the glyphs the
/// block holds inside the box. The ink is the side of one Otsu split of the
/// crop that isn't the paper: inside the block, in the glyph ends it cut off,
/// and on plain paper in the glyph-sized parts wholly inside the box, held by
/// the block inside it, or in line with it. The paper is what the crop shows
/// around the block, or with none around, the side covering more of the
/// block, so light lettering on dark counts too. `None` when the block holds
/// no ink.
fn ink(block: &Mask, page: &RgbImage, reach: u32, bbox: Option<[f32; 4]>) -> Option<Ink> {
    if block.width == 0 || block.height == 0 {
        return None;
    }
    let boxed = bbox.map(|[left, top, right, bottom]| {
        [
            left.floor().max(0.0) as u32,
            top.floor().max(0.0) as u32,
            (right.ceil().max(0.0) as u32).min(page.width()),
            (bottom.ceil().max(0.0) as u32).min(page.height()),
        ]
    });
    // A glyph is no longer than its line is wide, the box's narrower side.
    let line = boxed.map_or(0, |[box_left, box_top, box_right, box_bottom]| {
        box_right
            .saturating_sub(box_left)
            .min(box_bottom.saturating_sub(box_top))
    });
    // The box, lengthened at both ends of its line by the line's width: a
    // glyph the box cuts off lies in line with the others.
    let lined = boxed.map(|[box_left, box_top, box_right, box_bottom]| {
        if box_bottom.saturating_sub(box_top) >= box_right.saturating_sub(box_left) {
            [
                box_left,
                box_top.saturating_sub(line),
                box_right,
                (box_bottom + line).min(page.height()),
            ]
        } else {
            [
                box_left.saturating_sub(line),
                box_top,
                (box_right + line).min(page.width()),
                box_bottom,
            ]
        }
    });
    let (mut left, mut top) = (block.x.saturating_sub(reach), block.y.saturating_sub(reach));
    let (mut right, mut bottom) = (
        (block.x + block.width + reach).min(page.width()),
        (block.y + block.height + reach).min(page.height()),
    );
    // `reach` past the box widened by its line on every side too, so ink
    // crossing the lengthened box's edge shows outside it, and a glyph the
    // box cuts shows whole: one in a line the box ends inside reaches past
    // its side.
    if let Some([box_left, box_top, box_right, box_bottom]) = boxed {
        let around = line + reach;
        (left, top) = (
            left.min(box_left.saturating_sub(around)),
            top.min(box_top.saturating_sub(around)),
        );
        (right, bottom) = (
            right.max((box_right + around).min(page.width())),
            bottom.max((box_bottom + around).min(page.height())),
        );
    }
    let (width, height) = (right - left, bottom - top);
    let crop = imageops::crop_imm(page, left, top, width, height).to_image();
    let (offset_x, offset_y) = (block.x - left, block.y - top);
    let inside = |x: u32, y: u32| {
        (offset_x..offset_x + block.width).contains(&x)
            && (offset_y..offset_y + block.height).contains(&y)
            && block.pixels[((y - offset_y) * block.width + x - offset_x) as usize] != 0
    };
    // One Otsu split of the block and the detection's box, without the
    // reach around them, where art dark enough to take the split from faint
    // lettering can lie. One tile covers the region, so the split is a
    // threshold, read back from it to divide the whole crop.
    let gray = imageops::grayscale(&crop);
    let [region_left, region_top, region_right, region_bottom] = boxed.map_or(
        [left, top, right, bottom],
        |[box_left, box_top, box_right, box_bottom]| {
            [
                box_left.min(block.x).max(left),
                box_top.min(block.y).max(top),
                box_right.max(block.x + block.width).min(right),
                box_bottom.max(block.y + block.height).min(bottom),
            ]
        },
    );
    let (region_width, region_height) = (region_right - region_left, region_bottom - region_top);
    let region = imageops::crop_imm(
        &gray,
        region_left - left,
        region_top - top,
        region_width,
        region_height,
    )
    .to_image();
    let split = otsu_adaptive_threshold(
        &region,
        region_width.max(16),
        region_height.max(16),
        0,
        0,
        0.1,
    )
    .ok()?;
    let threshold = region
        .pixels()
        .zip(split.pixels())
        .filter(|(_, below)| below.0[0] != 0)
        .map(|(value, _)| u16::from(value.0[0]) + 1)
        .max()
        .unwrap_or(0);
    let dark = GrayImage::from_fn(width, height, |x, y| {
        Luma([if u16::from(gray.get_pixel(x, y).0[0]) < threshold {
            255
        } else {
            0
        }])
    });
    let (mut around, mut dark_around, mut covered, mut dark_covered) = (0u32, 0u32, 0u32, 0u32);
    for (x, y, pixel) in dark.enumerate_pixels() {
        let is_dark = u32::from(pixel.0[0] != 0);
        if inside(x, y) {
            covered += 1;
            dark_covered += is_dark;
        } else {
            around += 1;
            dark_around += is_dark;
        }
    }
    let light_ink = if around > 0 {
        2 * dark_around > around
    } else {
        2 * dark_covered > covered
    };
    let is_ink = |x: u32, y: u32| (dark.get_pixel(x, y).0[0] != 0) != light_ink;

    // Past the block, ink that joins the block's and ends within `reach` is a
    // glyph's end the mask cut off; ink that runs on is an outline, a border,
    // or art.
    let shape = GrayImage::from_fn(width, height, |x, y| {
        Luma([if inside(x, y) { 255 } else { 0 }])
    });
    let near = dilate(&shape, Norm::LInf, reach as u8);
    let ring = GrayImage::from_fn(width, height, |x, y| {
        Luma([
            if near.get_pixel(x, y).0[0] != 0 && !inside(x, y) && is_ink(x, y) {
                255
            } else {
                0
            },
        ])
    });
    let parts = connected_components(&ring, Connectivity::Eight, Luma([0]));
    // A flag for each part, by label: connected_components numbers them from
    // 1 up.
    let labels = |parts: &ImageBuffer<Luma<u32>, Vec<u32>>| {
        parts.pixels().map(|part| part.0[0]).max().unwrap_or(0) as usize + 1
    };
    let (mut joins, mut runs_on) = (vec![false; labels(&parts)], vec![false; labels(&parts)]);
    for (x, y, part) in parts.enumerate_pixels() {
        let part = part.0[0] as usize;
        if part == 0 {
            continue;
        }
        for (dx, dy) in (-1i64..=1).flat_map(|dx| (-1i64..=1).map(move |dy| (dx, dy))) {
            let (nx, ny) = (i64::from(x) + dx, i64::from(y) + dy);
            if !(0..i64::from(width)).contains(&nx) || !(0..i64::from(height)).contains(&ny) {
                runs_on[part] = true;
                continue;
            }
            let (nx, ny) = (nx as u32, ny as u32);
            if near.get_pixel(nx, ny).0[0] == 0 {
                runs_on[part] = true;
            } else if inside(nx, ny) && is_ink(nx, ny) {
                joins[part] = true;
            }
        }
    }
    // On plain paper every glyph-sized ink part wholly inside the box is
    // lettering: RF-DETR's mask can miss a thin glyph, such as 一, whole. So
    // is one the block holds inside the box, whole past it: RF-DETR's box can
    // end inside a line, and its mask with it, and the glyph's rest is one
    // line further at most, not the next. So is one in line with the box,
    // past its ends, when the paper there is plain too and the part stands
    // on the box's own paper: the box can miss it as well, but not past a
    // balloon's or panel's border, which parts the paper. The paper is plain
    // when nearly all of it away from the ink's edges is near its median
    // colour; on art no part counts.
    let all_ink = GrayImage::from_fn(width, height, |x, y| {
        Luma([if is_ink(x, y) { 255 } else { 0 }])
    });
    let pieces = connected_components(&all_ink, Connectivity::Eight, Luma([0]));
    let mut lettering = vec![false; labels(&pieces)];
    // The extent of the glyphs the block holds inside the box, in the crop.
    let mut held_extent: Option<[u32; 4]> = None;
    if let (Some(boxed), Some(lined)) = (boxed, lined) {
        let within = |[box_left, box_top, box_right, box_bottom]: [u32; 4], x: u32, y: u32| {
            (box_left..box_right).contains(&(x + left))
                && (box_top..box_bottom).contains(&(y + top))
        };
        let edges = dilate(&all_ink, Norm::LInf, 2);
        let plain = |region: [u32; 4]| {
            let paper = |x: u32, y: u32| within(region, x, y) && edges.get_pixel(x, y).0[0] == 0;
            let mut histograms = [[0usize; 256]; 3];
            let mut count = 0;
            for (x, y, pixel) in crop.enumerate_pixels() {
                if paper(x, y) {
                    count += 1;
                    for (histogram, value) in histograms.iter_mut().zip(pixel.0) {
                        histogram[usize::from(value)] += 1;
                    }
                }
            }
            count >= 16 && {
                // Each channel's value at the middle of its sorted values.
                let middle = count / 2;
                let medians = histograms.map(|histogram| {
                    let mut seen = 0;
                    (0..=u8::MAX)
                        .find(|&value| {
                            seen += histogram[usize::from(value)];
                            seen > middle
                        })
                        .expect("the middle value is counted")
                });
                let close = crop
                    .enumerate_pixels()
                    .filter(|&(x, y, pixel)| {
                        paper(x, y)
                            && (0..3).all(|channel| {
                                pixel.0[channel].abs_diff(medians[channel]) <= PAPER_TOLERANCE
                            })
                    })
                    .count();
                close as f32 >= PLAIN_PAPER * count as f32
            }
        };
        let (plain_box, plain_line) = (plain(boxed), plain(lined));
        if plain_box || plain_line {
            // The paper's parts, and the one covering most of the box.
            let paper = connected_components(&all_ink, Connectivity::Four, Luma([255]));
            let mut covering = vec![0usize; labels(&paper)];
            for (x, y, part) in paper.enumerate_pixels() {
                if within(boxed, x, y) {
                    covering[part.0[0] as usize] += 1;
                }
            }
            let own = (1..covering.len()).max_by_key(|&part| covering[part]);
            let mut extents: Vec<Option<[u32; 4]>> = vec![None; lettering.len()];
            let (mut leaves_box, mut held, mut leaves_line, mut on_own) = (
                vec![false; lettering.len()],
                vec![false; lettering.len()],
                vec![false; lettering.len()],
                vec![false; lettering.len()],
            );
            for (x, y, piece) in pieces.enumerate_pixels() {
                let piece = piece.0[0] as usize;
                if piece == 0 {
                    continue;
                }
                if !within(boxed, x, y) {
                    leaves_box[piece] = true;
                } else if inside(x, y) {
                    held[piece] = true;
                }
                if !within(lined, x, y) {
                    leaves_line[piece] = true;
                }
                let neighbours = [
                    x.checked_sub(1).map(|x| (x, y)),
                    (x + 1 < width).then_some((x + 1, y)),
                    y.checked_sub(1).map(|y| (x, y)),
                    (y + 1 < height).then_some((x, y + 1)),
                ];
                if neighbours
                    .into_iter()
                    .flatten()
                    .any(|(x, y)| Some(paper.get_pixel(x, y).0[0] as usize) == own)
                {
                    on_own[piece] = true;
                }
                let extent = extents[piece].get_or_insert([x, y, x, y]);
                *extent = [
                    extent[0].min(x),
                    extent[1].min(y),
                    extent[2].max(x),
                    extent[3].max(y),
                ];
            }
            for (piece, extent) in extents.into_iter().enumerate() {
                let Some([x0, y0, x1, y1]) = extent else {
                    continue;
                };
                // A glyph is no longer than its line is wide: a longer part,
                // such as a ruled line under the text, is art.
                let glyph = (x1 - x0 + 1).max(y1 - y0 + 1) <= line;
                let whole = glyph && plain_box && held[piece];
                lettering[piece] = whole
                    || glyph
                        && ((plain_box && !leaves_box[piece])
                            || (plain_line && !leaves_line[piece] && on_own[piece]));
                if whole {
                    let extent = held_extent.get_or_insert([x0, y0, x1, y1]);
                    *extent = [
                        extent[0].min(x0),
                        extent[1].min(y0),
                        extent[2].max(x1),
                        extent[3].max(y1),
                    ];
                }
            }
        }
    }
    let ink = GrayImage::from_fn(width, height, |x, y| {
        let part = parts.get_pixel(x, y).0[0] as usize;
        let cut_off = joins[part] && !runs_on[part];
        Luma([
            if (inside(x, y) && is_ink(x, y))
                || cut_off
                || lettering[pieces.get_pixel(x, y).0[0] as usize]
            {
                255
            } else {
                0
            },
        ])
    });
    let held =
        held_extent.map(|[x0, y0, x1, y1]| [x0 + left, y0 + top, x1 + left + 1, y1 + top + 1]);
    ink.pixels()
        .any(|pixel| pixel.0[0] != 0)
        .then_some((crop, ink, [left, top], held))
}

/// How far from the lines' direction, in degrees, a block's edge still
/// counts toward it: a turned block's sides, stepped on the pixel grid,
/// spread about that far, while a mark leaning further, such as a
/// hand-lettered !!, doesn't count.
const TILT_REACH: f64 = 10.0;

/// The tilt, in degrees, under which lettering reads as upright, as a missed
/// turn costs less than a false one: the 41 upright texts that the plain
/// average turned by up to 7° on 8 Manga109 spreads measure at most 1.3°.
const UPRIGHT: f32 = 3.0;

/// How far from the paper's median colour, in every channel, a pixel of
/// plain paper lies, and how much of it must.
const PAPER_TOLERANCE: u8 = 32;
const PLAIN_PAPER: f32 = 0.99;

/// `per_1024` pixels for every 1024 of the page's longer side.
pub(super) fn scaled(per_1024: f32, page_width: u32, page_height: u32) -> u32 {
    ((page_width.max(page_height) as f32 / 1024.0) * per_1024)
        .round()
        .clamp(1.0, 127.0) as u32
}

/// The covered part of `canvas`, placed at (`left`, `top`) on a page, cut to
/// the page.
fn crop(canvas: &GrayImage, left: i64, top: i64, page_width: u32, page_height: u32) -> Mask {
    let on_page = |x: u32, y: u32| {
        let (page_x, page_y) = (left + i64::from(x), top + i64::from(y));
        (0..i64::from(page_width)).contains(&page_x)
            && (0..i64::from(page_height)).contains(&page_y)
    };
    let covered: Vec<(u32, u32)> = canvas
        .enumerate_pixels()
        .filter(|&(x, y, pixel)| pixel.0[0] != 0 && on_page(x, y))
        .map(|(x, y, _)| (x, y))
        .collect();
    let Some(min_x) = covered.iter().map(|&(x, _)| x).min() else {
        return Mask {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            pixels: Vec::new(),
        };
    };
    let min_y = covered.iter().map(|&(_, y)| y).min().unwrap_or(0);
    let max_x = covered.iter().map(|&(x, _)| x).max().unwrap_or(0);
    let max_y = covered.iter().map(|&(_, y)| y).max().unwrap_or(0);
    let (width, height) = (max_x + 1 - min_x, max_y + 1 - min_y);
    let mut pixels = vec![0u8; (width * height) as usize];
    for &(x, y) in &covered {
        pixels[((y - min_y) * width + x - min_x) as usize] = 255;
    }
    Mask {
        x: (left + i64::from(min_x)) as u32,
        y: (top + i64::from(min_y)) as u32,
        width,
        height,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use image::Rgb;

    use super::*;

    #[test]
    fn a_glyph_past_the_box_counts_only_on_the_box_paper() {
        // A column of glyphs on white paper, a glyph the box cut off below
        // it, a border across the page, and a glyph past the border in line
        // with the column, as a copyright line under a panel lies.
        let mut page = RgbImage::from_pixel(200, 300, Rgb([255, 255, 255]));
        let mut square = |left: u32, top: u32, width: u32, height: u32| {
            for y in top..top + height {
                for x in left..left + width {
                    page.put_pixel(x, y, Rgb([0, 0, 0]));
                }
            }
        };
        let glyphs = [40, 64, 88, 112, 136, 160];
        for top in glyphs {
            square(92, top, 16, 16);
        }
        square(92, 184, 16, 16);
        square(0, 203, 200, 3);
        square(92, 209, 16, 10);
        let mut pixels = vec![0; 16 * 136];
        for top in glyphs {
            for y in top - 40..top - 40 + 16 {
                pixels[(y * 16) as usize..(y * 16 + 16) as usize].fill(255);
            }
        }
        let detected = Mask {
            x: 92,
            y: 40,
            width: 16,
            height: 136,
            pixels,
        };
        let (fitted, _) = glyph_mask(&detected, [80.0, 36.0, 120.0, 180.0], &page);
        assert!(fitted.contains(100, 192));
        assert!(!fitted.contains(100, 213));
    }

    #[test]
    fn a_mask_part_away_from_the_box_is_dropped() {
        // A column of glyphs under a border, and above the border a glyph of
        // another lettering that the detection's mask took in too.
        let mut page = RgbImage::from_pixel(200, 300, Rgb([255, 255, 255]));
        let mut square = |left: u32, top: u32, width: u32, height: u32| {
            for y in top..top + height {
                for x in left..left + width {
                    page.put_pixel(x, y, Rgb([0, 0, 0]));
                }
            }
        };
        for top in [40, 64, 88, 112, 136, 160] {
            square(92, top, 16, 16);
        }
        square(0, 30, 200, 3);
        square(92, 8, 16, 16);
        let pixels = (0..176)
            .flat_map(|y| (0..16).map(move |_| y))
            .map(
                |y| match (8..24).contains(&y) || (40..176).contains(&y) && (y - 40) % 24 < 16 {
                    true => 255,
                    false => 0,
                },
            )
            .collect();
        let detected = Mask {
            x: 92,
            y: 0,
            width: 16,
            height: 176,
            pixels,
        };
        let (fitted, _) = glyph_mask(&detected, [80.0, 36.0, 120.0, 180.0], &page);
        assert!(fitted.contains(100, 48));
        assert!(!fitted.contains(100, 16));
    }

    #[test]
    fn a_line_the_box_ends_inside_is_masked_whole() {
        // Three lines of glyphs on white paper, the box and its mask ending
        // halfway down the last, and another lettering's line under them.
        let mut page = RgbImage::from_pixel(300, 200, Rgb([255, 255, 255]));
        let lines = [60, 80, 100, 130];
        for top in lines {
            for left in (40..190).step_by(14) {
                for y in top..top + 14 {
                    for x in left..left + 10 {
                        page.put_pixel(x, y, Rgb([0, 0, 0]));
                    }
                }
            }
        }
        let bbox = [36.0, 56.0, 200.0, 107.0];
        let detected = Mask {
            x: 0,
            y: 0,
            width: 300,
            height: 200,
            pixels: (0..200)
                .flat_map(|y| (0..300).map(move |x| (x, y)))
                .map(|(x, y)| {
                    let glyph = page.get_pixel(x, y).0[0] == 0;
                    u8::from(glyph && y < 107) * u8::MAX
                })
                .collect(),
        };
        let (fitted, grown) = glyph_mask(&detected, bbox, &page);
        assert!(fitted.contains(45, 113));
        assert!(grown[3] >= 114.0);
        assert!(!fitted.contains(45, 131) && grown[3] < 130.0);
    }

    #[test]
    fn a_ragged_column_stays_upright_and_a_turned_one_turns() {
        use imageproc::{drawing::draw_polygon_mut, point::Point};

        use crate::koharu_layout_highres::Kind;

        // Shapes around a column's top centre, turned clockwise about it, on
        // a 1024-pixel page, whose blocks close over gaps of up to 12 pixels.
        let tilt = |shapes: Vec<[(f32, f32); 4]>, turn: f32| {
            let mut page = RgbImage::from_pixel(1024, 1024, Rgb([255, 255, 255]));
            let (sin, cos) = turn.to_radians().sin_cos();
            for corners in shapes {
                let points = corners.map(|(x, y)| {
                    Point::new(
                        (500.0 + x * cos - y * sin).round() as i32,
                        (400.0 + x * sin + y * cos).round() as i32,
                    )
                });
                draw_polygon_mut(&mut page, &points, Rgb([0, 0, 0]));
            }
            let pixels = page
                .pixels()
                .map(|pixel| if pixel.0[0] < 128 { 255 } else { 0 })
                .collect();
            let lettering = Lettering {
                kind: Kind::Text,
                score: 1.0,
                bbox: [450.0, 350.0, 550.0, 600.0],
                mask: Mask {
                    x: 0,
                    y: 0,
                    width: 1024,
                    height: 1024,
                    pixels,
                },
                bubble: None,
                panel: None,
                room: None,
            };
            lettering
                .typography(&page)
                .expect("the column holds ink")
                .tilt
        };
        let bar = |left: f32, top: f32, width: f32, height: f32| {
            [
                (left, top),
                (left + width, top),
                (left + width, top + height),
                (left, top + height),
            ]
        };
        // Three 三, 24 pixels wide and 28 apart, ending in a hand-lettered
        // !!: two bars leaning 25°, narrower than the column, as ー, っ, and
        // !! make a column's sides ragged.
        let mut ragged: Vec<_> = (0..3)
            .flat_map(|row| {
                [0.0, 11.0, 22.0].map(|line| bar(-12.0, 28.0 * row as f32 + line, 24.0, 2.0))
            })
            .collect();
        ragged.extend([-4.0, 4.0].map(|left| {
            [
                (left, 82.0),
                (left + 3.0, 82.0),
                (left - 7.0, 104.0),
                (left - 10.0, 104.0),
            ]
        }));
        assert_eq!(tilt(ragged, 0.0), 0.0);
        let solid = (0..5)
            .map(|row| bar(-12.0, 28.0 * row as f32, 24.0, 24.0))
            .collect();
        let turned = tilt(solid, 12.0);
        assert!((turned - 12.0).abs() < 1.0, "turned {turned}°");
    }

    #[test]
    fn a_marked_area_measures_by_its_glyphs_not_its_outline() {
        use imageproc::{drawing::draw_polygon_mut, point::Point};

        use crate::koharu_layout_highres::Kind;

        // A column of five 24-pixel glyphs turned 12° clockwise about its
        // top centre on a 1024-pixel page, and a balloon's border running
        // down through the area marked round it.
        let mut page = RgbImage::from_pixel(1024, 1024, Rgb([255, 255, 255]));
        let (sin, cos) = 12f32.to_radians().sin_cos();
        for row in 0..5 {
            let top = 28.0 * row as f32;
            let corners = [
                (-12.0, top),
                (12.0, top),
                (12.0, top + 24.0),
                (-12.0, top + 24.0),
            ];
            let points = corners.map(|(x, y)| {
                Point::new(
                    (500.0 + x * cos - y * sin).round() as i32,
                    (400.0 + x * sin + y * cos).round() as i32,
                )
            });
            draw_polygon_mut(&mut page, &points, Rgb([0, 0, 0]));
        }
        for y in 300..700 {
            for x in 545..548 {
                page.put_pixel(x, y, Rgb([0, 0, 0]));
            }
        }
        let area = Mask {
            x: 430,
            y: 380,
            width: 130,
            height: 180,
            pixels: vec![255; 130 * 180],
        };
        let tilt = |mask: Mask| {
            Lettering {
                kind: Kind::Text,
                score: 1.0,
                bbox: [430.0, 380.0, 560.0, 560.0],
                mask,
                bubble: None,
                panel: None,
                room: None,
            }
            .typography(&page)
            .expect("the area holds ink")
            .tilt
        };
        // The area's own outline is upright.
        assert_eq!(tilt(area.clone()), 0.0);
        let glyphs = area.glyphs(&page).expect("the area holds ink");
        // The border reaching the area's edge is left out.
        assert!((545..548).all(|x| glyphs.pixels[(100 * 130 + x - 430) as usize] == 0));
        let turned = tilt(glyphs);
        assert!((turned - 12.0).abs() < 1.0, "turned {turned}°");
    }

    #[test]
    fn light_lettering_in_a_dark_balloon_is_its_glyphs() {
        use imageproc::{drawing::draw_polygon_mut, point::Point};

        use crate::koharu_layout_highres::Kind;

        // On a 1024-pixel page, a black oval turned 30° anticlockwise, and
        // six white 30-by-40 glyphs along it, as a sound effect is lettered.
        let mut page = RgbImage::from_pixel(1024, 1024, Rgb([255, 255, 255]));
        let (sin, cos) = (-30f32).to_radians().sin_cos();
        let onto = |(x, y): (f32, f32)| {
            Point::new(
                (500.0 + x * cos - y * sin).round() as i32,
                (500.0 + x * sin + y * cos).round() as i32,
            )
        };
        let oval: Vec<_> = (0..90)
            .map(|step| {
                let angle = (4.0 * step as f32).to_radians();
                onto((170.0 * angle.cos(), 60.0 * angle.sin()))
            })
            .collect();
        draw_polygon_mut(&mut page, &oval, Rgb([0, 0, 0]));
        for glyph in 0..6 {
            let left = -120.0 + 42.0 * glyph as f32;
            let corners = [
                (left, -20.0),
                (left + 30.0, -20.0),
                (left + 30.0, 20.0),
                (left, 20.0),
            ];
            draw_polygon_mut(&mut page, &corners.map(onto), Rgb([255, 255, 255]));
        }
        // Marked round the oval with the page at the corners: more of the
        // area is the oval than the page, which `ink` reads as the paper.
        let area = Mask {
            x: 340,
            y: 380,
            width: 330,
            height: 240,
            pixels: vec![255; 330 * 240],
        };
        let glyphs = area.glyphs(&page).expect("the area holds ink");
        let (mut glyph, mut light) = (0, 0);
        for (at, _) in glyphs
            .pixels
            .iter()
            .enumerate()
            .filter(|(_, value)| **value != 0)
        {
            let (x, y) = (
                area.x + at as u32 % area.width,
                area.y + at as u32 / area.width,
            );
            glyph += 1;
            light += u32::from(page.get_pixel(x, y).0[0] > 128);
        }
        assert!(glyph > 0 && light == glyph, "{light} of {glyph} light");
        let typography = Lettering {
            kind: Kind::Text,
            score: 1.0,
            bbox: [340.0, 380.0, 670.0, 620.0],
            mask: glyphs,
            bubble: None,
            panel: None,
            room: None,
        }
        .typography(&page)
        .expect("the area holds ink");
        assert!(
            (typography.tilt + 30.0).abs() < 1.0,
            "turned {}°",
            typography.tilt
        );
        assert!(
            (typography.size - 40.0).abs() < 4.0,
            "{} across",
            typography.size
        );
    }

    #[test]
    fn short_columns_read_down_and_short_rows_across() {
        use crate::koharu_layout_highres::Kind;

        // Hollow 24-pixel glyphs with 2-pixel strokes on a 1024-pixel page,
        // in `columns` by `rows`, `across` pixels apart side by side and
        // `down` pixels apart above and below, and with `ruby` a hollow
        // 10-pixel glyph with 1-pixel strokes a pixel right of each column's
        // first and centred on it, as ruby stands beside one word of a
        // column.
        let vertical = |columns: u32, rows: u32, across: u32, down: u32, ruby: bool| {
            let mut page = RgbImage::from_pixel(1024, 1024, Rgb([255, 255, 255]));
            let mut hollow = |left: u32, top: u32, size: u32, stroke: u32| {
                for (x, y) in
                    (left..left + size).flat_map(|x| (top..top + size).map(move |y| (x, y)))
                {
                    let edge = x < left + stroke
                        || x >= left + size - stroke
                        || y < top + stroke
                        || y >= top + size - stroke;
                    if edge {
                        page.put_pixel(x, y, Rgb([0, 0, 0]));
                    }
                }
            };
            for (column, row) in
                (0..columns).flat_map(|column| (0..rows).map(move |row| (column, row)))
            {
                let (left, top) = (400 + column * (24 + across), 400 + row * (24 + down));
                hollow(left, top, 24, 2);
                if ruby && row == 0 {
                    hollow(left + 25, top + 7, 10, 1);
                }
            }
            let pixels = page
                .pixels()
                .map(|pixel| if pixel.0[0] < 128 { 255 } else { 0 })
                .collect();
            let lettering = Lettering {
                kind: Kind::Text,
                score: 1.0,
                bbox: [390.0, 390.0, 560.0, 500.0],
                mask: Mask {
                    x: 0,
                    y: 0,
                    width: 1024,
                    height: 1024,
                    pixels,
                },
                bubble: None,
                panel: None,
                room: None,
            };
            lettering
                .typography(&page)
                .expect("the glyphs are ink")
                .vertical
        };
        // Four columns of three glyphs, wider than tall, the columns 12
        // pixels apart and their glyphs 4, with ruby and without.
        assert!(vertical(4, 3, 12, 4, false));
        assert!(vertical(4, 3, 12, 4, true));
        // Three rows of four glyphs, also wider than tall, the rows 12
        // pixels apart and their glyphs 4.
        assert!(!vertical(4, 3, 4, 12, false));
    }

    #[test]
    fn an_outline_is_a_band_unlike_the_ink_with_something_else_past_it() {
        // Two black glyphs in a column, in a white band 4 pixels wide.
        let page = |background: Rgb<u8>| {
            let mut page = RgbImage::from_pixel(200, 200, background);
            for y in 56..114 {
                for x in 56..84 {
                    page.put_pixel(x, y, Rgb([255, 255, 255]));
                }
            }
            for (x, y) in (60..80).flat_map(|x| (60..80).chain(90..110).map(move |y| (x, y))) {
                page.put_pixel(x, y, Rgb([0, 0, 0]));
            }
            page
        };
        let glyphs = GrayImage::from_fn(20, 50, |_, y| {
            Luma([if (20..30).contains(&y) { 0 } else { 255 }])
        });
        let over_art = outline(
            &page(Rgb([200, 40, 40])),
            &glyphs,
            [60, 60],
            20.0,
            Some([0; 3]),
        );
        assert_eq!(
            over_art,
            Some(Outline {
                color: [255; 3],
                width: 4.0,
            })
        );
        // Beside a white balloon, which takes the right half, the band runs
        // on into it there and ends over the art.
        let mut beside = page(Rgb([200, 40, 40]));
        for (x, y) in (84..200).flat_map(|x| (0..200).map(move |y| (x, y))) {
            beside.put_pixel(x, y, Rgb([255; 3]));
        }
        for (x, y) in (70..84).flat_map(|x| (0..56).chain(114..200).map(move |y| (x, y))) {
            beside.put_pixel(x, y, Rgb([255; 3]));
        }
        assert_eq!(
            outline(&beside, &glyphs, [60, 60], 20.0, Some([0; 3])),
            Some(Outline {
                color: [255; 3],
                width: 4.0,
            })
        );
        // On white paper the band never ends.
        let on_paper = outline(&page(Rgb([255; 3])), &glyphs, [60, 60], 20.0, Some([0; 3]));
        assert_eq!(on_paper, None);
    }
}
