//! Dematte an imported lettering layer without borrowing artwork or old detection boundaries.
use std::collections::VecDeque;

use image::{Rgba, RgbaImage};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum InkPolarity {
    #[default]
    Auto,
    DarkOnLight,
    LightOnDark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum WhiteCore {
    /// Retain bright cavities with evidence of an enclosing, thin outline.
    #[default]
    Preserve,
    Transparent,
    /// Fill compact counters as well as detected white stroke faces.
    WhiteFill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct InkOutline {
    pub(super) color: Rgba<u8>,
    pub(super) width: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct InkStyle {
    pub(super) polarity: InkPolarity,
    pub(super) white_core: WhiteCore,
    pub(super) fill: Option<Rgba<u8>>,
    pub(super) outline: Option<InkOutline>,
}

const CLEAR: Rgba<u8> = Rgba([0, 0, 0, 0]);
const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
const MAX_OUTLINE: u32 = 32;

fn luma(rgb: [f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

fn rgb(pixel: Rgba<u8>) -> [f32; 3] {
    [pixel[0].into(), pixel[1].into(), pixel[2].into()]
}

fn weighted_color(color: Rgba<u8>, alpha: f32) -> Rgba<u8> {
    let mut color = color;
    color[3] = (f32::from(color[3]) * alpha.clamp(0.0, 1.0)).round() as u8;
    if color[3] == 0 { CLEAR } else { color }
}

// Non-premultiplied output is the representation expected by image::RgbaImage.
fn over(top: Rgba<u8>, under: Rgba<u8>) -> Rgba<u8> {
    if top[3] == 255 || under[3] == 0 {
        return top;
    }
    let a = u32::from(top[3]) * 255;
    let b = u32::from(under[3]) * u32::from(255 - top[3]);
    let sum = a + b;
    let mut out = top;
    for i in 0..3 {
        out[i] = ((u32::from(top[i]) * a + u32::from(under[i]) * b + sum / 2) / sum) as u8;
    }
    out[3] = ((sum + 127) / 255) as u8;
    out
}

/// Sample only the outer edge, then estimate the matte and how much its pixels naturally vary.
/// If edge pixels have genuine alpha, the source is already dematted.
fn matte(image: &RgbaImage, polarity: InkPolarity) -> Option<([f32; 3], bool, f32)> {
    let (w, h) = image.dimensions();
    let mut border = Vec::new();
    let mut transparent = 0;
    let mut count = 0;
    let mut sample = |x, y| {
        let p = *image.get_pixel(x, y);
        count += 1;
        if p[3] < 30 {
            transparent += 1;
        }
        if p[3] >= 245 {
            border.push(rgb(p));
        }
    };
    for x in 0..w {
        sample(x, 0);
        if h > 1 {
            sample(x, h - 1);
        }
    }
    for y in 1..h.saturating_sub(1) {
        sample(0, y);
        if w > 1 {
            sample(w - 1, y);
        }
    }
    if border.is_empty() || transparent * 5 >= count {
        return None;
    }
    border.sort_unstable_by(|a, b| luma(*a).total_cmp(&luma(*b)));
    let middle = border[border.len() / 2];
    let dark = match polarity {
        InkPolarity::Auto => luma(middle) < 113.0,
        InkPolarity::DarkOnLight => false,
        InkPolarity::LightOnDark => true,
    };
    let bg = if dark {
        border[border.len() / 6]
    } else {
        border[border.len() * 5 / 6]
    };
    let bg = if dark && luma(bg) > 160.0 {
        [0.0; 3]
    } else if !dark && luma(bg) < 95.0 {
        [255.0; 3]
    } else {
        bg
    };
    let mut noise: Vec<_> = border
        .iter()
        .map(|p| (0..3).map(|c| (p[c] - bg[c]).abs()).fold(0.0, f32::max))
        .collect();
    let at = noise.len() / 2;
    let (_, value, _) = noise.select_nth_unstable_by(at, f32::total_cmp);
    Some((bg, dark, (1.0 + *value * 1.4).clamp(1.0, 25.0)))
}

fn dematte(
    pixel: Rgba<u8>,
    bg: [f32; 3],
    dark: bool,
    noise: f32,
    hint: Option<Rgba<u8>>,
) -> Rgba<u8> {
    if pixel[3] == 0 {
        return CLEAR;
    }
    let p = rgb(pixel);
    // An opaque black return is a different polarity, not a black ink sheet.
    // Require lift in every channel there, to reject dark/colorful spill.
    let delta = |c: usize| if dark { p[c] - bg[c] } else { bg[c] - p[c] };
    let signal = if dark {
        (0..3).map(delta).fold(255.0, f32::min)
    } else {
        (0..3).map(delta).fold(0.0, f32::max)
    };
    if signal <= noise {
        return CLEAR;
    }

    // A consistent color hint disambiguates pigment coverage vs pigment brightness.
    if let Some(hint) = hint {
        let fg = rgb(hint);
        let v = std::array::from_fn::<_, 3, _>(|c| fg[c] - bg[c]);
        let power = v.iter().map(|t| t * t).sum::<f32>();
        if power > 45.0 * 45.0 {
            let a = (0..3).map(|c| (p[c] - bg[c]) * v[c]).sum::<f32>() / power;
            if (0.0..=1.035).contains(&a) && (0..3).all(|c| (p[c] - bg[c] - a * v[c]).abs() <= 4.0)
            {
                return weighted_color(Rgba([hint[0], hint[1], hint[2], pixel[3]]), a);
            }
        }
    }
    let alpha = if dark {
        (0..3)
            .map(|c| delta(c) / (255.0 - bg[c]).max(1.0))
            .fold(1.0, f32::min)
    } else {
        (0..3)
            .map(|c| delta(c) / bg[c].max(1.0))
            .fold(0.0, f32::max)
    }
    .clamp(1.0 / 255.0, 1.0);
    let ink = if dark {
        Rgba([255, 255, 255, pixel[3]])
    } else {
        let channels = std::array::from_fn::<_, 3, _>(|c| {
            (bg[c] + (p[c] - bg[c]) / alpha).clamp(0.0, 255.0).round() as u8
        });
        Rgba([channels[0], channels[1], channels[2], pixel[3]])
    };
    weighted_color(ink, alpha)
}

fn neighbors(i: usize, w: usize, h: usize) -> [Option<usize>; 4] {
    let (x, y) = (i % w, i / w);
    [
        (x > 0).then(|| i - 1),
        (x + 1 < w).then(|| i + 1),
        (y > 0).then(|| i - w),
        (y + 1 < h).then(|| i + w),
    ]
}

/// Four-connected white space with eight-connected ink barriers. A hole is bounded by
/// glyphs, not by the detector box. Keep connected outside paper entirely transparent.
fn spaces(ink: &[bool], w: usize, h: usize) -> (Vec<u32>, Vec<Vec<usize>>) {
    let mut labels = vec![u32::MAX; ink.len()];
    let mut queue = VecDeque::new();
    for i in 0..ink.len() {
        if !ink[i] && (i % w == 0 || i % w == w - 1 || i / w == 0 || i / w == h - 1) {
            labels[i] = 0;
            queue.push_back(i);
        }
    }
    let drain =
        |label, queue: &mut VecDeque<usize>, labels: &mut [u32], points: &mut Vec<usize>| {
            while let Some(i) = queue.pop_front() {
                if label != 0 {
                    points.push(i);
                }
                for n in neighbors(i, w, h).into_iter().flatten() {
                    if !ink[n] && labels[n] == u32::MAX {
                        labels[n] = label;
                        queue.push_back(n);
                    }
                }
            }
        };
    drain(0, &mut queue, &mut labels, &mut Vec::new());
    let mut holes = vec![Vec::new()];
    for i in 0..ink.len() {
        if ink[i] || labels[i] != u32::MAX {
            continue;
        }
        let label = holes.len() as u32;
        labels[i] = label;
        queue.push_back(i);
        let mut points = Vec::new();
        drain(label, &mut queue, &mut labels, &mut points);
        holes.push(points);
    }
    (labels, holes)
}

fn cores(
    image: &RgbaImage,
    ink: &[bool],
    labels: &[u32],
    holes: &[Vec<usize>],
    policy: WhiteCore,
    dark: bool,
    white_hint: bool,
) -> Vec<bool> {
    let mut filled = vec![false; ink.len()];
    if policy == WhiteCore::Transparent || (dark && policy == WhiteCore::Preserve) {
        return filled;
    }
    let (w, h) = (image.width() as usize, image.height() as usize);
    for hole in &holes[1..] {
        if hole.len() < 2 || hole.len().saturating_mul(5) > ink.len().saturating_mul(3) {
            continue;
        }
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        let mut bright = 0;
        for &i in hole {
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
            let p = image.get_pixel(x as u32, y as u32);
            if p[3] >= 100 && p.0[..3].iter().all(|&c| c >= 188) {
                bright += 1;
            }
        }
        let side = (x1 - x0 + 1).min(y1 - y0 + 1);
        let limit = (2 + side / 15).clamp(2, 10) + usize::from(white_hint);
        let mut rays = 0;
        let mut rim = 0;
        for &i in hole {
            for (dir, n) in neighbors(i, w, h).into_iter().enumerate() {
                let Some(mut n) = n else { continue };
                if !ink[n] {
                    continue;
                }
                rays += 1;
                // Straight rays that reach outside soon are evidence of intentionally
                // outlined white pigment rather than a counter inside a thick dark glyph.
                for _ in 0..limit {
                    let Some(next) = neighbors(n, w, h)[dir] else {
                        break;
                    };
                    n = next;
                    if !ink[n] {
                        if labels[n] == 0 {
                            rim += 1;
                        }
                        break;
                    }
                }
            }
        }
        // Do not paint a page frame or a nested counter as one big white mark.
        let accept = match policy {
            WhiteCore::Transparent => false,
            WhiteCore::Preserve => bright * 10 >= hole.len() * 7 && rim * 5 >= rays * 3 && rim >= 4,
            WhiteCore::WhiteFill => (rim >= 4 || (x1 - x0 < 96 && y1 - y0 < 96)) && rays >= 4,
        };
        if accept {
            for &i in hole {
                if policy == WhiteCore::WhiteFill
                    || image.get_pixel((i % w) as u32, (i / w) as u32)[3] >= 100
                {
                    filled[i] = true;
                }
            }
        }
    }
    filled
}

// Two-pass chamfer distances are bounded by the maximum UI outline width and
// avoid work proportional to outline area for every glyph pixel.
fn distances(solid: &[bool], w: usize, h: usize) -> Vec<u16> {
    const AXIAL: u16 = 256;
    const DIAGONAL: u16 = 362;
    let mut d: Vec<u16> = solid
        .iter()
        .map(|&set| if set { 0 } else { u16::MAX })
        .collect();
    for i in 0..d.len() {
        let x = i % w;
        if x > 0 {
            d[i] = d[i].min(d[i - 1].saturating_add(AXIAL));
        }
        if i >= w {
            d[i] = d[i].min(d[i - w].saturating_add(AXIAL));
            if x > 0 {
                d[i] = d[i].min(d[i - w - 1].saturating_add(DIAGONAL));
            }
            if x + 1 < w {
                d[i] = d[i].min(d[i - w + 1].saturating_add(DIAGONAL));
            }
        }
    }
    for i in (0..d.len()).rev() {
        let x = i % w;
        if x + 1 < w {
            d[i] = d[i].min(d[i + 1].saturating_add(AXIAL));
        }
        if i / w + 1 < h {
            d[i] = d[i].min(d[i + w].saturating_add(AXIAL));
            if x > 0 {
                d[i] = d[i].min(d[i + w - 1].saturating_add(DIAGONAL));
            }
            if x + 1 < w {
                d[i] = d[i].min(d[i + w + 1].saturating_add(DIAGONAL));
            }
        }
    }
    d
}

/// Extract one lettering raster. Supply enough margin around the returned artwork for
/// the desired outline; input canvas sizes and locations are owned by the caller.
pub(super) fn render_ink(
    image: &RgbaImage,
    source_color: Option<Rgba<u8>>,
    style: InkStyle,
) -> RgbaImage {
    let (w, h) = image.dimensions();
    if w == 0 || h == 0 {
        return image.clone();
    }
    let matte = matte(image, style.polarity);
    let mut pigment: Vec<_> = image
        .pixels()
        .map(|&p| {
            if let Some((bg, dark, noise)) = matte {
                dematte(p, bg, dark, noise, source_color)
            } else if p[3] == 0 {
                CLEAR
            } else {
                p
            }
        })
        .collect();
    let outline = style.outline.filter(|o| o.width > 0 && o.color[3] > 0);
    if outline.is_none()
        && style.white_core == WhiteCore::Transparent
        && style.fill.is_none()
        && matte.is_none()
    {
        return image.clone();
    }
    let ink: Vec<_> = pigment.iter().map(|p| p[3] >= 107).collect();
    let (labels, holes) = spaces(&ink, w as usize, h as usize);
    let white_hint = source_color.is_some_and(|p| p.0[..3].iter().all(|&c| c >= 188));
    let core = cores(
        image,
        &ink,
        &labels,
        &holes,
        style.white_core,
        matte.is_some_and(|(_, dark, _)| dark),
        white_hint,
    );
    let stroke = outline.map(|o| {
        let solid: Vec<_> = ink.iter().zip(&core).map(|(a, b)| *a || *b).collect();
        let d = distances(&solid, w as usize, h as usize);
        let r = o.width.min(MAX_OUTLINE) as f32;
        let mut radii = vec![r; holes.len()];
        for (id, hole) in holes.iter().enumerate().skip(1) {
            if hole.iter().any(|&i| core[i]) {
                continue;
            }
            let depth = hole.iter().map(|&i| d[i]).max().unwrap_or(0) as f32 / 256.0;
            // Do not close a counter merely because the exterior outline is wide.
            if depth >= 2.0 {
                radii[id] = r.min((depth - 0.8).max(1.0));
            } else if hole.len() > 1 {
                radii[id] = r.min(1.0);
            }
        }
        (o.color, d, radii)
    });
    for (i, p) in pigment.iter_mut().enumerate() {
        let coverage = f32::from(p[3]) / 255.0;
        let fill = style.fill.map_or(*p, |c| weighted_color(c, coverage));
        let backing = if core[i] {
            WHITE
        } else if let Some((color, d, radii)) = &stroke {
            let r = radii.get(labels[i] as usize).copied().unwrap_or(radii[0]);
            weighted_color(*color, (r + 0.5 - f32::from(d[i]) / 256.0).clamp(0.0, 1.0))
        } else {
            CLEAR
        };
        *p = over(fill, backing);
    }
    let raw: Vec<_> = pigment.into_iter().flat_map(|p| p.0).collect();
    RgbaImage::from_raw(w, h, raw).expect("one RGBA pixel per input pixel")
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: Rgba<u8> = Rgba([0, 0, 0, 255]);

    fn rectangle_rim(image: &mut RgbaImage, lo: u32, hi: u32, width: u32, color: Rgba<u8>) {
        for y in lo..=hi {
            for x in lo..=hi {
                if x < lo + width || x > hi - width || y < lo + width || y > hi - width {
                    image.put_pixel(x, y, color);
                }
            }
        }
    }

    #[test]
    fn outlined_white_face_survives_but_paper_and_thick_counters_stay_open() {
        let mut sheet = RgbaImage::from_pixel(27, 27, WHITE);
        rectangle_rim(&mut sheet, 6, 20, 2, BLACK);
        sheet.put_pixel(5, 12, Rgba([127, 127, 127, 255]));
        let render = render_ink(&sheet, None, InkStyle::default());
        assert_eq!(*render.get_pixel(13, 13), WHITE);
        assert_eq!(*render.get_pixel(6, 13), BLACK);
        assert_eq!(*render.get_pixel(3, 13), CLEAR);
        assert_eq!(*render.get_pixel(5, 12), Rgba([0, 0, 0, 128]));
        let hollow = render_ink(
            &sheet,
            None,
            InkStyle {
                white_core: WhiteCore::Transparent,
                ..InkStyle::default()
            },
        );
        assert_eq!(*hollow.get_pixel(13, 13), CLEAR);
        rectangle_rim(&mut sheet, 6, 20, 5, BLACK);
        let render = render_ink(&sheet, None, InkStyle::default());
        assert_eq!(*render.get_pixel(13, 13), CLEAR);
        let solid = render_ink(
            &sheet,
            None,
            InkStyle {
                white_core: WhiteCore::WhiteFill,
                ..InkStyle::default()
            },
        );
        assert_eq!(*solid.get_pixel(13, 13), WHITE);
        assert_eq!(*solid.get_pixel(2, 2), CLEAR);
    }

    #[test]
    fn auto_black_matte_extracts_only_white_lettering() {
        let mut sheet = RgbaImage::from_pixel(21, 21, Rgba([10, 10, 10, 255]));
        for y in 6..15 {
            sheet.put_pixel(10, y, WHITE);
            sheet.put_pixel(9, y, Rgba([132, 132, 132, 255]));
            sheet.put_pixel(5, y, Rgba([4, 24, 32, 255]));
        }
        let render = render_ink(&sheet, Some(WHITE), InkStyle::default());
        assert_eq!(*render.get_pixel(10, 10), WHITE);
        assert_eq!(*render.get_pixel(9, 10), Rgba([255, 255, 255, 127]));
        assert_eq!(*render.get_pixel(14, 10), CLEAR);
        assert_eq!(*render.get_pixel(5, 10), CLEAR);
    }

    #[test]
    fn custom_white_border_reaches_inner_strokes_without_sealing_counter() {
        let mut sheet = RgbaImage::from_pixel(31, 31, WHITE);
        rectangle_rim(&mut sheet, 6, 24, 5, BLACK);
        let teal = Rgba([20, 130, 130, 255]);
        let render = render_ink(
            &sheet,
            None,
            InkStyle {
                fill: Some(teal),
                white_core: WhiteCore::Transparent,
                outline: Some(InkOutline {
                    color: WHITE,
                    width: 7,
                }),
                ..InkStyle::default()
            },
        );
        assert_eq!(*render.get_pixel(10, 15), teal);
        assert_eq!(*render.get_pixel(5, 15), WHITE);
        assert_eq!(*render.get_pixel(11, 15), WHITE);
        assert_eq!(*render.get_pixel(15, 15), CLEAR);
    }

    #[test]
    fn already_transparent_white_lettering_is_not_keyed_away() {
        let mut input = RgbaImage::from_pixel(9, 9, CLEAR);
        input.put_pixel(4, 4, Rgba([255, 255, 255, 182]));
        let render = render_ink(&input, None, InkStyle::default());
        assert_eq!(input, render);
    }

    #[test]
    fn incomplete_open_frame_is_not_filled() {
        let mut sheet = RgbaImage::from_pixel(27, 27, WHITE);
        rectangle_rim(&mut sheet, 0, 20, 2, BLACK);
        sheet.put_pixel(10, 0, WHITE);
        sheet.put_pixel(10, 1, WHITE);
        let render = render_ink(&sheet, None, InkStyle::default());
        assert_eq!(*render.get_pixel(13, 13), CLEAR);
    }
}
