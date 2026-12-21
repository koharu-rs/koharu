//! Optional registration frame for text-only sheets. Glyphs can all change
//! without making us guess their correspondence or requiring the original art.

use image::{Rgba, RgbaImage, imageops};

const PAD: u32 = 32;
const RADIUS: u32 = 6;
const COLORS: [[u8; 3]; 4] = [
    [218, 19, 141],
    [11, 174, 204],
    [110, 199, 27],
    [245, 109, 16],
];

/// Put the marks in added space, never over a bubble or other text.
pub fn frame_lettering_sheet(source: &RgbaImage) -> RgbaImage {
    let padding = if source.pixels().any(|p| p[3] != 255) {
        Rgba([0; 4])
    } else {
        Rgba([255; 4])
    };
    let mut framed =
        RgbaImage::from_pixel(source.width() + 2 * PAD, source.height() + 2 * PAD, padding);
    imageops::replace(&mut framed, source, i64::from(PAD), i64::from(PAD));
    for (i, [r, g, b]) in COLORS.into_iter().enumerate() {
        let cx = if i % 2 == 0 {
            PAD / 2
        } else {
            framed.width() - PAD / 2
        };
        let cy = if i / 2 == 0 {
            PAD / 2
        } else {
            framed.height() - PAD / 2
        };
        for y in cy - RADIUS..cy + RADIUS {
            for x in cx - RADIUS..cx + RADIUS {
                framed.put_pixel(x, y, Rgba([r, g, b, 255]));
            }
        }
    }
    framed
}

fn marker(image: &RgbaImage, slot: usize) -> Option<(f64, f64, f64, f64)> {
    let (w, h) = image.dimensions();
    let (left, right) = if slot % 2 == 0 {
        (0, w / 4)
    } else {
        (w - w / 4, w)
    };
    let (top, bottom) = if slot / 2 == 0 {
        (0, h / 4)
    } else {
        (h - h / 4, h)
    };
    let color = COLORS[slot];
    let (mut lx, mut rx, mut ty, mut by) = (w, 0, h, 0);
    let (mut sx, mut sy, mut n) = (0u64, 0u64, 0u64);
    let step = (w.min(h) / 1800).clamp(1, 3) as usize;
    for y in (top..bottom).step_by(step) {
        for x in (left..right).step_by(step) {
            let p = image.get_pixel(x, y).0;
            if p[3] < 224 || (0..3).any(|i| p[i].abs_diff(color[i]) > 36) {
                continue;
            }
            lx = lx.min(x);
            rx = rx.max(x);
            ty = ty.min(y);
            by = by.max(y);
            sx += u64::from(x);
            sy += u64::from(y);
            n += 1;
        }
    }
    if n < 7 || lx >= rx || ty >= by {
        return None;
    }
    let (width, height) = (
        f64::from(rx - lx + step as u32),
        f64::from(by - ty + step as u32),
    );
    if !(0.60..=1.65).contains(&(width / height))
        || ((n * step as u64 * step as u64) as f64) < width * height * 0.55
    {
        return None;
    }
    Some((
        sx as f64 / n as f64 + 0.5,
        sy as f64 / n as f64 + 0.5,
        width,
        height,
    ))
}

/// Recover the page rectangle only if all four independent corners agree.
/// Falls back to the ordinary same-name/selected-image path when marks are absent
/// or edited. The transform never becomes a mask that clips to detected boxes.
pub(super) fn registered_lettering_sheet(image: &RgbaImage, w: u32, h: u32) -> Option<RgbaImage> {
    if w.min(h) < 60 {
        return None;
    }
    let p = [
        marker(image, 0)?,
        marker(image, 1)?,
        marker(image, 2)?,
        marker(image, 3)?,
    ];
    let x0 = (p[0].0 + p[2].0) / 2.0;
    let x1 = (p[1].0 + p[3].0) / 2.0;
    let y0 = (p[0].1 + p[1].1) / 2.0;
    let y1 = (p[2].1 + p[3].1) / 2.0;
    let ax = (x1 - x0) / f64::from(w + PAD);
    let ay = (y1 - y0) / f64::from(h + PAD);
    if !(0.3..=3.0).contains(&ax)
        || !(0.3..=3.0).contains(&ay)
        || !(0.93..=1.07).contains(&(ax / ay))
    {
        return None;
    }
    let e = 2.5 * ax.max(ay).max(1.0);
    for (i, &(x, y, mw, mh)) in p.iter().enumerate() {
        if (x - if i % 2 == 0 { x0 } else { x1 }).abs() > e
            || (y - if i / 2 == 0 { y0 } else { y1 }).abs() > e
            || !(0.60..=1.40).contains(&(mw / (2.0 * f64::from(RADIUS) * ax)))
            || !(0.60..=1.40).contains(&(mh / (2.0 * f64::from(RADIUS) * ay)))
        {
            return None;
        }
    }
    let l = (x0 + f64::from(PAD / 2) * ax).round();
    let t = (y0 + f64::from(PAD / 2) * ay).round();
    let r = (x1 - f64::from(PAD / 2) * ax).round();
    let b = (y1 - f64::from(PAD / 2) * ay).round();
    if l < 0.0
        || t < 0.0
        || r > f64::from(image.width())
        || b > f64::from(image.height())
        || r <= l
        || b <= t
    {
        return None;
    }
    let cropped =
        imageops::crop_imm(image, l as u32, t as u32, (r - l) as u32, (b - t) as u32).to_image();
    Some(if cropped.dimensions() == (w, h) {
        cropped
    } else {
        imageops::resize(&cropped, w, h, imageops::FilterType::Lanczos3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crops_added_frame_exactly_without_losing_page_edge_ink() {
        let source = RgbaImage::from_fn(200, 300, |x, y| {
            Rgba([(x % 190) as u8, (y % 170) as u8, 80, 255])
        });
        let framed = frame_lettering_sheet(&source);
        assert_eq!(registered_lettering_sheet(&framed, 200, 300), Some(source));
    }

    #[test]
    fn recovers_a_shifted_and_resized_return_even_after_all_letters_change() {
        let mut marked = frame_lettering_sheet(&RgbaImage::from_pixel(200, 300, Rgba([255; 4])));
        for y in 110..160 {
            for x in 90..125 {
                marked.put_pixel(x + PAD, y + PAD, Rgba([30, 40, 50, 255]));
            }
        }
        let resized = imageops::resize(&marked, 396, 546, imageops::FilterType::Lanczos3);
        let mut shifted = RgbaImage::from_pixel(414, 567, Rgba([255; 4]));
        imageops::replace(&mut shifted, &resized, 10, 14);
        let corrected = registered_lettering_sheet(&shifted, 200, 300).unwrap();
        assert_eq!(corrected[(102, 133)], Rgba([30, 40, 50, 255]));
        assert_eq!(corrected[(10, 10)], Rgba([255; 4]));
        assert_eq!(corrected.dimensions(), (200, 300));
    }

    #[test]
    fn optional_frame_does_not_make_transparent_export_opaque() {
        let mut source = RgbaImage::new(200, 300);
        source.put_pixel(1, 1, Rgba([255, 255, 255, 255]));
        let framed = frame_lettering_sheet(&source);
        assert_eq!(framed[(0, 0)][3], 0);
        assert_eq!(registered_lettering_sheet(&framed, 200, 300), Some(source));
    }

    #[test]
    fn no_marks_or_incomplete_marks_do_not_move_an_ordinary_import() {
        let white = RgbaImage::from_pixel(200, 300, Rgba([255; 4]));
        assert!(registered_lettering_sheet(&white, 200, 300).is_none());
        let mut frame = frame_lettering_sheet(&white);
        for y in 0..32 {
            for x in 0..32 {
                frame.put_pixel(x, y, Rgba([255; 4]));
            }
        }
        assert!(registered_lettering_sheet(&frame, 200, 300).is_none());
    }
}
