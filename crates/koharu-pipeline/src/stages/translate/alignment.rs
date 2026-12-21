//! Reconcile a small, coherent shift of redrawn artwork. Text-only sheets
//! have no artwork anchors and must not use this registration.

use image::{GrayImage, RgbaImage, imageops::FilterType, imageops::overlay};

const WIDTH: u32 = 192;
const HEIGHT: u32 = 256;
const LIMIT: i32 = 8;

pub(super) fn thumbnail(scan: &GrayImage) -> GrayImage {
    image::imageops::resize(scan, WIDTH, HEIGHT, FilterType::Triangle)
}

fn difference(a: &GrayImage, b: &GrayImage, x: i32, y: i32, dx: i32, dy: i32) -> u32 {
    let pixel = |image: &GrayImage, x, y| i32::from(image.get_pixel(x as u32, y as u32)[0]);
    let grad = |image: &GrayImage, x, y| {
        [
            pixel(image, x + 1, y) - pixel(image, x - 1, y),
            pixel(image, x, y + 1) - pixel(image, x, y - 1),
        ]
    };
    let mut cost = 0;
    for v in (y - 8..=y + 8).step_by(2) {
        for u in (x - 8..=x + 8).step_by(2) {
            let [ax, ay] = grad(a, u, v);
            let [bx, by] = grad(b, u + dx, v + dy);
            cost += ax.abs_diff(bx).min(80) + ay.abs_diff(by).min(80);
        }
    }
    cost
}

/// Offset of artwork on the return, in thumbnail pixels, only when independently
/// matched patches across the page agree. Text, low-texture areas and locally
/// redrawn artwork cannot establish a full-page transform by themselves.
fn estimate(source: &GrayImage, returned: &GrayImage) -> Option<(i32, i32)> {
    let mut votes = Vec::new();
    for y in [29, 68, 108, 148, 188, 227] {
        for x in [24, 59, 96, 133, 166] {
            let energy: u32 = (y - 8..=y + 8)
                .step_by(2)
                .flat_map(|v| (x - 8..=x + 8).step_by(2).map(move |u| (u, v)))
                .map(|(u, v)| {
                    let get = |u, v| i32::from(source.get_pixel(u as u32, v as u32)[0]);
                    get(u + 1, v).abs_diff(get(u - 1, v)) + get(u, v + 1).abs_diff(get(u, v - 1))
                })
                .sum();
            if energy < 650 {
                continue;
            }
            let costs: Vec<_> = (-LIMIT..=LIMIT)
                .flat_map(|dy| (-LIMIT..=LIMIT).map(move |dx| (dx, dy)))
                .map(|(dx, dy)| (difference(source, returned, x, y, dx, dy), dx, dy))
                .collect();
            let &(cost, dx, dy) = costs.iter().min()?;
            let second = costs
                .iter()
                .filter(|it| (it.1 - dx).abs().max((it.2 - dy).abs()) >= 2)
                .map(|it| it.0)
                .min()?;
            if cost * 5 >= second * 4 || cost * 2 >= energy {
                continue;
            }
            let quadrant = 1 << (usize::from(x >= 96) + 2 * usize::from(y >= 128));
            votes.push((dx, dy, quadrant));
        }
    }
    let mut candidates = votes.iter().map(|&(dx, dy, _)| {
        let matching = votes
            .iter()
            .filter(|&&(x, y, _)| (x - dx).abs().max((y - dy).abs()) <= 1);
        let (count, quadrants, spread) = matching.fold((0, 0_u8, 0), |(n, q, s), &(x, y, i)| {
            (n + 1, q | i, s + (x - dx).abs() + (y - dy).abs())
        });
        (
            count,
            quadrants.count_ones(),
            std::cmp::Reverse(spread),
            dx,
            dy,
        )
    });
    let (count, quadrants, _, dx, dy) = candidates
        .next()
        .map(|head| candidates.fold(head, |best, it| if it > best { it } else { best }))?;
    (count >= 6 && quadrants >= 3 && count * 3 >= votes.len() * 2).then_some((dx, dy))
}

pub(super) fn align_page(reference: &GrayImage, image: RgbaImage) -> RgbaImage {
    let image = image::DynamicImage::ImageRgba8(image);
    let gray = image.to_luma8();
    let image = image.into_rgba8();
    let Some((dx, dy)) = estimate(reference, &thumbnail(&gray)) else {
        return image;
    };
    if (dx, dy) == (0, 0) {
        return image;
    }
    let (width, height) = image.dimensions();
    let mut aligned = RgbaImage::new(width, height);
    let offset = |value: i32, size: u32, thumbnail: u32| {
        (-f64::from(value) * f64::from(size) / f64::from(thumbnail)).round() as i64
    };
    overlay(
        &mut aligned,
        &image,
        offset(dx, width, WIDTH),
        offset(dy, height, HEIGHT),
    );
    aligned
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Luma, Rgba};

    #[test]
    fn coherent_page_shift_is_corrected_but_local_changes_are_not() {
        let art = GrayImage::from_fn(WIDTH, HEIGHT, |x, y| {
            Luma([(x.wrapping_mul(739) ^ y.wrapping_mul(317) ^ x.wrapping_mul(y * 29)) as u8])
        });
        let reference = image::DynamicImage::ImageLuma8(art.clone()).into_rgba8();
        let mut shifted = RgbaImage::from_pixel(WIDTH, HEIGHT, Rgba([255; 4]));
        overlay(&mut shifted, &reference, 5, -3);
        let corrected = align_page(&art, shifted);
        assert_eq!(corrected[(40, 33)], reference[(40, 33)]);
        assert_eq!(corrected[(180, 110)], reference[(180, 110)]);
        assert_eq!(corrected[(191, 100)][3], 0);
        let mut local = reference.clone();
        for y in 20..90 {
            for x in 20..75 {
                local[(x, y)] = reference[(x + 5, y - 3)];
            }
        }
        assert_eq!(align_page(&art, local.clone()), local);
        let empty = RgbaImage::from_pixel(WIDTH, HEIGHT, Rgba([255; 4]));
        assert_eq!(align_page(&art, empty.clone()), empty);
    }
}
