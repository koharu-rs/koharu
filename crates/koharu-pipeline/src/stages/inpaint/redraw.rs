//! The model's pass over the page, window by window. The model is shown every
//! lettering in a window, and only the window's own come back, so each
//! lettering is redrawn once.

use anyhow::Result;
use image::{GrayImage, Luma, RgbImage, imageops};
use koharu_scene::Rect;
use tokio_util::sync::CancellationToken;

use super::{
    Work, align, inside,
    model::Inpaint,
    tone,
    windows::{self, Window},
};
use crate::stages::Stopped;

/// `work` with each window the model redraws pasted under its own letterings'
/// masks, and an edit model's windows kept whole. `beneath` is whether
/// `prompt` asks to keep the window but for its lettering.
pub(super) fn windows(
    mut work: Work,
    inpainter: &dyn Inpaint,
    prompt: &str,
    beneath: bool,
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
        let drawn = {
            let _span = tracing::info_span!("redraw", width = across, height = down).entered();
            inpainter.inference(&crop, &cut, prompt)?
        };
        // Every model's drawing is fitted back to the window the same way: at
        // its size, since an edit model draws on its own grid, then moved onto
        // the window's art and into its tones, both measured away from the
        // mask, where the model was to leave the window as it is. A drawing
        // that left it so, as LaMa's does, has nothing to fit.
        let drawn = if drawn.dimensions() == (across, down) {
            drawn
        } else {
            imageops::resize(&drawn, across, down, imageops::FilterType::Lanczos3)
        };
        let kept = drawn.enumerate_pixels().all(|(cx, cy, pixel)| {
            cut.get_pixel(cx, cy).0[0] != 0 || crop.get_pixel(cx, cy) == pixel
        });
        let redrawn = if kept {
            drawn
        } else {
            tone::matched(&crop, &align::aligned(&crop, &drawn, &cut), &cut, beneath)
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

/// `redrawn` laid on `image` at `at` where `mask` is set.
fn paste(image: &mut RgbImage, (x, y): (u32, u32), mask: &GrayImage, redrawn: &RgbImage) {
    for (cx, cy, pixel) in mask.enumerate_pixels() {
        if pixel.0[0] != 0 {
            image.put_pixel(x + cx, y + cy, *redrawn.get_pixel(cx, cy));
        }
    }
}
