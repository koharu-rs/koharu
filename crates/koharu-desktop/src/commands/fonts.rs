//! The fonts the Inspector offers. The bundled ones' catalog and faces are
//! downloaded on first use.

use koharu_renderer::fonts::{self, FontFamily};
use koharu_scene::CharStyle;

use super::{Bytes, Result};

#[tauri::command]
#[specta::specta]
pub async fn list_fonts() -> Result<Vec<FontFamily>> {
    Ok(fonts::list().await?)
}

/// `family`'s name set in it, as WebP.
#[tauri::command]
#[specta::specta]
pub async fn get_font_preview(family: String) -> Result<Bytes> {
    Ok(Bytes(fonts::preview(&family).await?))
}

/// `letters` as `style` draws them, as WebP, which shows a saved style.
#[tauri::command]
#[specta::specta]
pub async fn get_style_sample(style: CharStyle, letters: String) -> Result<Bytes> {
    Ok(Bytes(fonts::sample(style, letters).await?))
}
