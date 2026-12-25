//! The pages: the one the canvas shows, and the pages rail's thumbnails.

use std::sync::Arc;

use anyhow::{Context as _, anyhow, ensure};
use koharu_scene::PageId;
use tauri::State;

use super::{Bytes, Result};
use crate::{
    app::{App, FacingPage},
    events,
};

/// How tall a thumbnail is, in pixels.
const HEIGHT: u32 = 256;

/// How wide a thumbnail can be, in pixels: libwebp's `WEBP_MAX_DIMENSION`,
/// which the webp crate doesn't export.
const WEBP_WIDEST: u32 = 16_383;

/// The page as it renders, `HEIGHT` pixels tall, or `WEBP_WIDEST` wide for a
/// page too wide for that, as WebP: drawn twice as large and shrunk, as masks'
/// edges are jagged drawn at that size.
#[tauri::command]
#[specta::specta]
pub async fn get_page_thumbnail(app: State<'_, Arc<App>>, page: PageId) -> Result<Bytes> {
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || {
        let session = app.session()?;
        let frame = app.renderer.passing().render(&session.lock(), page)?;
        let area = frame.area();
        ensure!(!area.is_zero_area(), "the page is empty");
        // A page wider than `WEBP_WIDEST` at `HEIGHT` shrinks to fit it, as
        // libwebp can't encode past it. Any other page keeps `HEIGHT` exactly,
        // which scaling its height by `HEIGHT / height` can round down from.
        let width = area.width() * f64::from(HEIGHT) / area.height();
        let shrink = (f64::from(WEBP_WIDEST) / width).min(1.0);
        let (width, height) = (
            (width * shrink).max(1.0) as u32,
            (f64::from(HEIGHT) * shrink).max(1.0) as u32,
        );
        let drawn = frame.rasterize_scaled(width * 2, height * 2)?;
        let image = image::imageops::thumbnail(&drawn, width, height);
        let encoder = webp::Encoder::from_rgba(image.as_raw(), image.width(), image.height());
        let encoded = encoder
            .encode_simple(false, 80.0)
            .map_err(|error| anyhow!("libwebp failed with {error:?}"))?;
        Ok(Bytes(encoded.to_vec()))
    })
    .await??)
}

/// The page as it renders at its own size, as WebP, shrunk only past what libwebp
/// can encode: what the reader's strip shows.
#[tauri::command]
#[specta::specta]
pub async fn get_page_image(app: State<'_, Arc<App>>, page: PageId) -> Result<Bytes> {
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || {
        let session = app.session()?;
        let frame = app.renderer.passing().render(&session.lock(), page)?;
        let area = frame.area();
        ensure!(!area.is_zero_area(), "the page is empty");
        let shrink = (f64::from(WEBP_WIDEST) / area.width().max(area.height())).min(1.0);
        let image = frame.rasterize_scaled(
            (area.width() * shrink).max(1.0) as u32,
            (area.height() * shrink).max(1.0) as u32,
        )?;
        let encoded = webp::Encoder::from_rgba(image.as_raw(), image.width(), image.height())
            .encode_simple(false, 90.0)
            .map_err(|error| anyhow!("libwebp failed with {error:?}"))?;
        Ok(Bytes(encoded.to_vec()))
    })
    .await??)
}

/// The page the canvas shows.
#[tauri::command]
#[specta::specta]
pub fn get_shown_page(app: State<'_, Arc<App>>) -> Option<PageId> {
    app.project.lock().as_ref().and_then(|project| project.page)
}

/// Shows `page` on the canvas, with `facing` beside it in a two-page spread.
#[tauri::command]
#[specta::specta]
pub async fn show(
    app: State<'_, Arc<App>>,
    page: PageId,
    facing: Option<FacingPage>,
) -> Result<()> {
    let app = Arc::clone(&app);
    // The interface's frame with a new layout waits for the page.
    let showing = app.screen.showing();
    // Typing on the page shown commits before the page changes.
    app.screen.finish_typing(Arc::clone(&app)).await;
    Ok(tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let _showing = showing;
        let alone = {
            let mut project = app.project.lock();
            let project = project.as_mut().context("no project is open")?;
            let pages = project.session.lock().project();
            pages.page(page)?;
            if let Some(facing) = facing {
                pages.page(facing.page)?;
            }
            // Only the facing page goes, as when the reader leaves: the
            // canvas has the page, and drops the other without a render.
            let alone = project.page == Some(page) && project.facing.is_some() && facing.is_none();
            project.page = Some(page);
            project.facing = facing;
            alone
        };
        app.emit(events::PAGE, Some(page));
        if alone {
            app.screen.show_alone();
            Ok(())
        } else {
            app.refresh()
        }
    })
    .await??)
}
