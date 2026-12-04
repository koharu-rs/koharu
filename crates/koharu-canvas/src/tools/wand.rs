//! The magic wand, as Photoshop's: a click marks the pixels near the clicked
//! one's colour, which the canvas joins to its area. It reads the page as
//! drawn without its lettering, so a translation cuts no hole in a balloon's
//! white.

use image::{GrayImage, Luma, Rgba, RgbaImage};
use imageproc::drawing::flood_fill_mut;
use kurbo::Size;

use crate::{Wand, gesture::Context, view::Sample};

/// What a click at `sample` marks, as coverage over the page; `None` off the
/// page.
pub(crate) fn covered(
    cx: &Context,
    sample: Sample,
) -> anyhow::Result<Option<(koharu_scene::Rect, Vec<u8>)>> {
    let Size { width, height } = cx.snapshot.size();
    let (x, y) = (sample.page.x.floor(), sample.page.y.floor());
    if !(0.0..width).contains(&x) || !(0.0..height).contains(&y) {
        return Ok(None);
    }
    let page = cx.snapshot.frame().unlettered();
    let page = page.rasterize_rect(cx.snapshot.size().to_rect())?;
    let rect = koharu_scene::Rect {
        x: 0,
        y: 0,
        width: page.width(),
        height: page.height(),
    };
    let mask = coverage(&page, (x as u32, y as u32), cx.wand);
    Ok(Some((rect, mask.into_raw())))
}

/// Each pixel of `page` in as far as its colour is near the pixel at `seed`'s,
/// with `wand`'s options. A pixel is near when no channel is further than
/// Tolerance, GIMP's composite criterion; anti-aliased, it fades out to half
/// again as far, as GIMP's fuzzy select does. Contiguous keeps only what
/// joins `seed` through its four neighbours, as GIMP's does by default.
fn coverage(page: &RgbaImage, (x, y): (u32, u32), wand: Wand) -> GrayImage {
    // Over the page's white, as the colour picker reads a pixel.
    let rgb = |Rgba([r, g, b, a]): Rgba<u8>| {
        let alpha = f32::from(a) / 255.0;
        [r, g, b].map(|channel| f32::from(channel) * alpha + 255.0 * (1.0 - alpha))
    };
    let seed = rgb(*page.get_pixel(x, y));
    let tolerance = f32::from(wand.tolerance);
    let mut mask = GrayImage::from_fn(page.width(), page.height(), |px, py| {
        let color = rgb(*page.get_pixel(px, py));
        let distance = (color.iter().zip(seed))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max);
        let amount = match wand.antialias && tolerance > 0.0 {
            true => ((1.5 - distance / tolerance) * 2.0).clamp(0.0, 1.0),
            false => f32::from(u8::from(distance <= tolerance)),
        };
        Luma([(amount * 255.0).round() as u8])
    });
    if wand.contiguous {
        // 1 where a pixel is in at all, then 2 where that joins the seed.
        let mut joined = GrayImage::from_fn(page.width(), page.height(), |px, py| {
            Luma([u8::from(mask.get_pixel(px, py).0[0] != 0)])
        });
        flood_fill_mut(&mut joined, x, y, Luma([2]));
        for (pixel, joined) in mask.pixels_mut().zip(joined.pixels()) {
            if joined.0[0] != 2 {
                pixel.0[0] = 0;
            }
        }
    }
    mask
}
