//! The model's pass over the page, window by window. The model is shown every
//! lettering in a window, and only the window's own come back, so each
//! lettering is redrawn once.

use anyhow::Result;
use image::{GrayImage, Luma, RgbImage, imageops};
use koharu_scene::Rect;
use tokio_util::sync::CancellationToken;

use super::{
    Work, composite, inside,
    model::Inpaint,
    windows::{self, Window},
};
use crate::stages::Stopped;

/// Pixels either way the contour is searched for the window's shift.
const SEARCH: i32 = 4;

/// Below this relative drop in seam energy a shift is noise, and is refused.
const MIN_GAIN: f64 = 0.10;

/// Width of the blend across the mask's contour, in pixels. Above ~2 px thin
/// line art starts to wash out.
const FEATHER: f32 = 1.5;

/// `work` with each window the model redraws pasted under its own letterings'
/// masks, and an edit model's windows kept whole.
pub(super) fn windows(
    mut work: Work,
    inpainter: &dyn Inpaint,
    prompt: &str,
    cancel: &CancellationToken,
) -> Result<Work> {
    let (width, height) = work.image.dimensions();
    for window in windows::plan(&work.regions, width, height, inpainter.pass()) {
        if cancel.is_cancelled() {
            return Err(Stopped.into());
        }
        let Rect {
            x,
            y,
            width: across,
            height: down,
        } = window.rect;
        let (x, y) = (x as u32, y as u32);
        let cut = imageops::crop_imm(&work.mask, x, y, across, down).to_image();
        let own = own(&work, &window, &cut);
        if own.pixels().all(|pixel| pixel.0[0] == 0) {
            continue;
        }
        let crop = imageops::crop_imm(&work.image, x, y, across, down).to_image();
        let redrawn = {
            let _span = tracing::info_span!("redraw", width = across, height = down).entered();
            inpainter.inference(&crop, &cut, prompt)?
        };
        paste(&mut work.image, (x, y), &own, &redrawn);
        if inpainter.generative() {
            work.windows.push((window, redrawn));
        }
    }
    Ok(work)
}

/// The part of `cut`, the page's mask in the window, inside the letterings
/// the window holds.
fn own(work: &Work, window: &Window, cut: &GrayImage) -> GrayImage {
    let (x, y) = (window.rect.x as u32, window.rect.y as u32);
    GrayImage::from_fn(cut.width(), cut.height(), |cx, cy| {
        let held = window
            .regions
            .iter()
            .any(|&region| inside(work.regions[region].rect, x + cx, y + cy));
        if held {
            *cut.get_pixel(cx, cy)
        } else {
            Luma([0])
        }
    })
}

/// `redrawn` laid on `image` at `at` where `mask` is set, once it has been
/// moved to where the artwork around the mask says it belongs, and through a
/// feathered mask rather than a binary cut.
///
/// A window that is already aligned measures no gain, so it is laid down
/// exactly as it came back and its page is unchanged.
fn paste(image: &mut RgbImage, (x, y): (u32, u32), mask: &GrayImage, redrawn: &RgbImage) {
    let (width, height) = mask.dimensions();
    if redrawn.dimensions() != (width, height) {
        // The model answered at another size; lay it down as it came.
        for (cx, cy, pixel) in mask.enumerate_pixels() {
            if pixel.0[0] != 0 {
                image.put_pixel(x + cx, y + cy, *redrawn.get_pixel(cx, cy));
            }
        }
        return;
    }
    let base = imageops::crop_imm(image, x, y, width, height).to_image();
    let patch = match composite::register_shift(&base, redrawn, mask, SEARCH, MIN_GAIN) {
        Some((dx, dy, gain)) => {
            tracing::debug!(
                dx = f64::from(dx),
                dy = f64::from(dy),
                gain,
                "inpaint: registering the redrawn window"
            );
            composite::shift_rgb(redrawn, dx, dy)
        }
        None => redrawn.clone(),
    };
    let blended = composite::feather(&base, &patch, mask, FEATHER);
    for (cx, cy, pixel) in blended.enumerate_pixels() {
        image.put_pixel(x + cx, y + cy, *pixel);
    }
}
