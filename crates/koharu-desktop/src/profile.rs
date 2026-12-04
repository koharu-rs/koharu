//! An imported page's colour profile. Every page is drawn, read by the
//! models, and exported as sRGB, so import converts a page from the profile
//! its file embeds, as Photoshop and browsers read it; a file with none is
//! sRGB.

use std::io::Cursor;

use anyhow::Result;
use image::{
    ExtendedColorType, ImageDecoder as _, ImageEncoder as _, ImageReader,
    codecs::png::{CompressionType, FilterType, PngEncoder},
};
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};

/// The encoded `image` in sRGB: its pixels converted from the profile it
/// embeds, as an 8-bit PNG, the depth every page is drawn at. It stays as it
/// is when it embeds no profile, or one that can't apply: one that doesn't
/// parse, which a browser ignores too; one of other channels than it decodes
/// to, as a CMYK JPEG's, which the decoder has already made RGB; or one
/// moxcms can't convert. It stays too when converting moves no channel more
/// than a level, which no one sees, so a page tagged sRGB keeps its bytes
/// rather than becoming a larger PNG.
pub fn to_srgb(image: Vec<u8>) -> Result<Vec<u8>> {
    let (icc, color) = {
        let mut decoder = ImageReader::new(Cursor::new(&image))
            .with_guessed_format()?
            .into_decoder()?;
        (decoder.icc_profile()?, decoder.color_type())
    };
    let Some(profile) = icc.and_then(|icc| ColorProfile::new_from_slice(&icc).ok()) else {
        return Ok(image);
    };
    let layout = match (profile.color_space, color.has_color(), color.has_alpha()) {
        (DataColorSpace::Rgb, true, false) => Layout::Rgb,
        (DataColorSpace::Rgb, true, true) => Layout::Rgba,
        (DataColorSpace::Gray, false, false) => Layout::Gray,
        (DataColorSpace::Gray, false, true) => Layout::GrayAlpha,
        _ => return Ok(image),
    };
    let Ok(transform) = profile.create_transform_8bit(
        layout,
        &ColorProfile::new_srgb(),
        layout,
        TransformOptions::default(),
    ) else {
        return Ok(image);
    };
    let decoded = image::load_from_memory(&image)?;
    let (width, height) = (decoded.width(), decoded.height());
    let (source, color) = match layout {
        Layout::Rgb => (decoded.into_rgb8().into_raw(), ExtendedColorType::Rgb8),
        Layout::Rgba => (decoded.into_rgba8().into_raw(), ExtendedColorType::Rgba8),
        Layout::Gray => (decoded.into_luma8().into_raw(), ExtendedColorType::L8),
        _ => (
            decoded.into_luma_alpha8().into_raw(),
            ExtendedColorType::La8,
        ),
    };
    let mut pixels = vec![0; source.len()];
    transform.transform(&source, &mut pixels)?;
    if pixels.iter().zip(&source).all(|(a, b)| a.abs_diff(*b) <= 1) {
        return Ok(image);
    }
    let mut png = Vec::new();
    PngEncoder::new_with_quality(&mut png, CompressionType::Default, FilterType::Adaptive)
        .write_image(&pixels, width, height, color)?;
    Ok(png)
}
