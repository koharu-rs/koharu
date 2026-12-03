//! A webtoon's strip, from a chapter's images joined or an episode in one
//! image, cut into pages at its gutters. A site slices its strip at a fixed
//! height, often through a balloon; a cut in a gutter splits none.
//!
//! Follows SmartStitch's pixel comparison, which joins a chapter's images and
//! cuts near a set height at rows with no edge:
//! https://github.com/MechTechnology/SmartStitch/blob/8a80e75ceb22f97acb6e85533d2c2817f84add89/core/detectors/pixel_comparison.py

use std::io::Cursor;

use anyhow::Result;
use image::{
    ExtendedColorType, ImageEncoder as _, ImageReader,
    codecs::png::{CompressionType, FilterType, PngEncoder},
};

/// The height a page is cut under when it can be: the long side the layout
/// model reads a page at, so a page no taller loses no detail there.
/// SmartStitch's 5000 would reach the model at under half its scale.
const HEIGHT: usize = 1920;

/// How far down a cut looks, and so the tallest page it leaves.
const REACH: usize = 2 * HEIGHT;

/// SmartStitch's defaults: a row is flat when no two neighbouring pixels
/// differ by more than `STEP`, its sensitivity of 90, leaving out `MARGIN`
/// pixels at each side.
const STEP: u8 = 25;
const MARGIN: usize = 5;

/// The fewest flat rows a gutter has. SmartStitch cuts at the first flat row,
/// but thinner runs turn up in soft shading, between lines of narration, and
/// between the lines of a balloon wider than the strip, whose outline leaves
/// the image.
const GUTTER: usize = 30;

type Pixel = [u8; 3];

/// The pages an encoded image makes: itself, or the pages a long strip, a
/// webtoon's episode in one image, is cut into.
pub fn pages(image: Vec<u8>) -> Result<Vec<Vec<u8>>> {
    let (width, height) = ImageReader::new(Cursor::new(&image))
        .with_guessed_format()?
        .into_dimensions()?;
    if !long(width, height) {
        return Ok(vec![image]);
    }
    let mut strip = Strip::default();
    let mut pages = strip.push(&image)?;
    pages.extend(strip.finish()?);
    Ok(pages)
}

/// Whether an image `width` by `height` is a strip, not a page: taller than
/// any page the cutter leaves, and over five times as tall as it's wide. A
/// page at any resolution, a spread, a 4-koma strip, and a site's slice
/// aren't; an episode in one image is twenty times as tall or more.
fn long(width: u32, height: u32) -> bool {
    height as usize > REACH && height / 5 > width
}

/// The rows of a strip not yet cut into pages.
#[derive(Default)]
pub struct Strip {
    /// RGB, `width` a row: a strip is opaque, as a reader shows it.
    pixels: Vec<Pixel>,
    width: u32,
    /// Whether each row is flat.
    flat: Vec<bool>,
    /// The rows the site's images after the first start at.
    seams: Vec<usize>,
}

impl Strip {
    /// Adds the next of the strip's images, encoded, and gives the pages it
    /// finished. An image of another width ends the strip before it, as
    /// pages are never resized.
    pub fn push(&mut self, image: &[u8]) -> Result<Vec<Vec<u8>>> {
        let image = image::load_from_memory(image)?.into_rgb8();
        let mut pages = Vec::new();
        if image.width() != self.width {
            pages = self.finish()?;
            self.width = image.width();
        } else if !self.flat.is_empty() {
            self.seams.push(self.flat.len());
        }
        let (pixels, _) = image.as_raw().as_chunks::<3>();
        let width = usize::try_from(self.width)?;
        self.flat.extend(pixels.chunks_exact(width).map(flat));
        self.pixels.extend_from_slice(pixels);
        while self.flat.len() > REACH {
            pages.push(self.cut()?);
        }
        Ok(pages)
    }

    /// The pages the rest of the strip makes.
    pub fn finish(&mut self) -> Result<Vec<Vec<u8>>> {
        let mut pages = Vec::new();
        while self.flat.len() > HEIGHT {
            pages.push(self.cut()?);
        }
        if !self.flat.is_empty() {
            pages.push(self.take(self.flat.len())?);
        }
        Ok(pages)
    }

    /// Cuts off the next page: in the tallest gutter in reach of the height,
    /// then in reach at all, then where the site cut, which is no worse than
    /// the site's page, and at the height only when it cut nowhere near.
    fn cut(&mut self) -> Result<Vec<u8>> {
        let row = self
            .gutter(HEIGHT / 2, HEIGHT)
            .or_else(|| self.gutter(HEIGHT, REACH))
            .or_else(|| self.seam())
            .unwrap_or(HEIGHT);
        self.take(row)
    }

    /// Where in (`after`, `to`] to cut: the middle of the tallest stretch of
    /// a gutter there, the lower of two as tall.
    fn gutter(&self, after: usize, to: usize) -> Option<usize> {
        let mut best = None;
        let mut start = 0;
        for run in self.flat.chunk_by(|a, b| a == b) {
            let end = start + run.len();
            let (top, bottom) = (start.max(after + 1), end.min(to + 1));
            if run[0]
                && run.len() >= GUTTER
                && top < bottom
                && best.is_none_or(|(tallest, _)| bottom - top >= tallest)
            {
                best = Some((bottom - top, (top + bottom) / 2));
            }
            start = end;
        }
        best.map(|(_, row)| row)
    }

    /// The site's own cut nearest the height, in reach.
    fn seam(&self) -> Option<usize> {
        self.seams
            .iter()
            .copied()
            .filter(|&seam| seam > HEIGHT / 2 && seam <= REACH)
            .min_by_key(|&seam| seam.abs_diff(HEIGHT))
    }

    /// Takes the top `rows` off as a page.
    fn take(&mut self, rows: usize) -> Result<Vec<u8>> {
        let pixels: Vec<Pixel> = self
            .pixels
            .drain(..rows * usize::try_from(self.width)?)
            .collect();
        self.flat.drain(..rows);
        self.seams.retain(|&seam| seam > rows);
        for seam in &mut self.seams {
            *seam -= rows;
        }
        png(&pixels, self.width, u32::try_from(rows)?)
    }
}

/// Whether a row is flat: no two neighbours inside its margins differ by more
/// than `STEP` in a channel. SmartStitch compares gray, where two colours of
/// one brightness match.
fn flat(row: &[Pixel]) -> bool {
    row.get(MARGIN..row.len().saturating_sub(MARGIN))
        .unwrap_or_default()
        .windows(2)
        .all(|pair| {
            pair[0]
                .iter()
                .zip(pair[1])
                .all(|(a, b)| a.abs_diff(b) <= STEP)
        })
}

/// `pixels` as a PNG, at the png crate's default compression rather than
/// image's fastest.
fn png(pixels: &[Pixel], width: u32, height: u32) -> Result<Vec<u8>> {
    let mut png = Vec::new();
    PngEncoder::new_with_quality(&mut png, CompressionType::Default, FilterType::Adaptive)
        .write_image(
            pixels.as_flattened(),
            width,
            height,
            ExtendedColorType::Rgb8,
        )?;
    Ok(png)
}
