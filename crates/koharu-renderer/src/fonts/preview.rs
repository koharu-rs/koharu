//! What a font or a style looks like, as a WebP: a family's name set in it,
//! which the font list shows, and a few letters in a saved style.

use anyhow::{Context as _, Result};
use koharu_scene::{CharStyle, LanguageIdentifier, RichText, Text, TextStyle};
use kurbo::{Affine, Rect};

use super::{catalog, library};
use crate::{
    Gpu,
    text::{self, TextLayout},
};

/// How tall a preview is, in pixels.
const HEIGHT: u16 = 96;

/// The size a sample's border is drawn against when its style sets no size,
/// about a page's dialogue.
const SAMPLE_SIZE: f64 = 48.0;

/// A WebP of `family`'s name set in it. A bundled family has its own; an
/// installed family that can't draw its name sets it in Arial.
pub async fn preview(family: &str) -> Result<Vec<u8>> {
    let family = family.to_owned();
    tokio::task::spawn_blocking(move || {
        if let Some(bundled) = catalog::family(&family)? {
            return catalog::preview(bundled);
        }
        let font = library::with(|library| library.family(&family))?;
        let fonts = match font.renders(&family) {
            true => vec![font],
            false => {
                let arial = CharStyle {
                    family: Some("Arial".to_owned()),
                    ..CharStyle::default()
                };
                super::chain(&arial, &[], &family, &LanguageIdentifier::UNKNOWN)?
            }
        };
        let name = Text {
            content: RichText::from(family.as_str()),
            style: TextStyle {
                chars: CharStyle {
                    size: Some(24.0),
                    ..CharStyle::default()
                },
                ..TextStyle::default()
            },
            ..Text::default()
        };
        let layout = text::layout(&name, |_, _| Ok(fonts.clone()))?
            .context("a font family with no name has no preview")?;
        drawn(&layout, layout.resolved.frame)
    })
    .await?
}

/// A WebP of `letters` as `style` draws them, its border with it, however
/// large its size is.
pub async fn sample(style: CharStyle, letters: String) -> Result<Vec<u8>> {
    tokio::task::spawn_blocking(move || {
        let letters = Text {
            content: RichText::from(letters.as_str()),
            style: TextStyle {
                chars: CharStyle {
                    size: style.size.or(Some(SAMPLE_SIZE)),
                    ..style
                },
                // Room for the deepest descenders, which run past a line of
                // text's usual height.
                line_height: Some(1.5),
                ..TextStyle::default()
            },
            ..Text::default()
        };
        let layout = text::layout(&letters, |style, characters| {
            super::chain(style, &[], characters, &LanguageIdentifier::UNKNOWN)
        })?
        .context("no letters have no sample")?;
        drawn(&layout, layout.bounds)
    })
    .await?
}

/// What `bounds` hold of `layout`, as tall as a preview, as WebP.
fn drawn(layout: &TextLayout, bounds: Rect) -> Result<Vec<u8>> {
    let scale = f64::from(HEIGHT) / bounds.height().max(1.0);
    let width = (bounds.width() * scale).ceil().max(1.0) as u16;
    let gpu = Gpu::get()?;
    let mut drawing = gpu.drawing(width, HEIGHT);
    text::draw(
        &mut drawing,
        layout,
        (Affine::scale(scale) * Affine::translate((-bounds.x0, -bounds.y0))).into(),
        true,
    )?;
    let image = drawing.read()?;
    Ok(
        webp::Encoder::from_rgba(image.as_raw(), image.width(), image.height())
            .encode(85.0)
            .to_vec(),
    )
}
