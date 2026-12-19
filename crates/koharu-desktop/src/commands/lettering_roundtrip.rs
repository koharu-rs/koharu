//! Experimental desktop flow for an explicitly chosen, pre-aligned lettering return.
use std::sync::Arc;

use anyhow::{Context as _, ensure};
use image::imageops;
use koharu_scene::{Edit, PageId, ProjectId, Revision, Uuid};
use parking_lot::Mutex;
use serde::Serialize;
use specta::Type;
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::{Bytes, Result, lettering_scene as scene};
use crate::app::App;

struct Pending {
    token: Uuid,
    project: ProjectId,
    page: PageId,
    revision: Revision,
    edit: Edit,
    png: Vec<u8>,
}

// Only the most recent unconfirmed import is retained. It never touches the project.
static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub(super) struct LetteringPreview {
    token: Uuid,
    page: PageId,
    matched: usize,
    total: usize,
    missing: Vec<usize>,
    resized: bool,
}

#[tauri::command]
#[specta::specta]
pub async fn export_lettering(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    page: PageId,
) -> Result<bool> {
    let session = app.session()?;
    let project = session.lock().project();
    let name = project.page(page)?.name.as_deref().unwrap_or("page");
    let name = sanitize_filename::sanitize(name);
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_file_name(format!("{}-lettering.png", name))
        .add_filter("PNG", &["png", "PNG"])
        .save_file()
        .await
    else {
        return Ok(false);
    };
    let path = file.path().to_owned();
    tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        let image = scene::export(&session.lock(), page).map_err(anyhow::Error::from_boxed)?;
        scene::save_new(&path, image).map_err(anyhow::Error::from_boxed)?;
        Ok(())
    })
    .await??;
    Ok(true)
}

#[tauri::command]
#[specta::specta]
pub async fn import_lettering(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    page: PageId,
    label: String,
) -> Result<Option<LetteringPreview>> {
    let session = app.session()?;
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .add_filter(
            "PNG / JPEG / WebP",
            &["png", "PNG", "jpg", "JPG", "jpeg", "JPEG", "webp", "WEBP"],
        )
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let path = file.path().to_owned();
    let app = Arc::clone(&app);
    app.screen.finish_typing(Arc::clone(&app)).await;
    let preview = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let session = session.lock();
        let project = session.project();
        let size = project.page(page)?.size;
        scene::limit(size.width, size.height).map_err(anyhow::Error::from_boxed)?;
        let returned = scene::open_picture(&path).map_err(anyhow::Error::from_boxed)?;
        let (returned, resized) = scene::align_return(returned, size.width, size.height)
            .map_err(anyhow::Error::from_boxed)?;
        let (patches, total) =
            scene::recover_page(&session, page, returned).map_err(anyhow::Error::from_boxed)?;
        let matched = patches.len();
        let missing = scene::missed_regions(&patches, total);
        let preview = app
            .renderer
            .passing()
            .render(&session, page)?
            .rasterize()?
            .image;
        ensure!(
            preview.dimensions() == (size.width, size.height),
            "unexpected renderer dimensions"
        );
        let preview =
            scene::compose_preview(preview, &patches).map_err(anyhow::Error::from_boxed)?;
        let (pw, ph) = (preview.width(), preview.height());
        let scale = (1_600.0 / f64::from(pw.max(ph))).min(1.0);
        let png = scene::encoded(imageops::resize(
            &preview,
            (scale * f64::from(pw)).round().max(1.0) as u32,
            (scale * f64::from(ph)).round().max(1.0) as u32,
            imageops::FilterType::Triangle,
        ))
        .map_err(anyhow::Error::from_boxed)?;
        let mut edit =
            scene::import_edit(&session, page, patches).map_err(anyhow::Error::from_boxed)?;
        edit.label = label;
        let token = Uuid::now_v7();
        *PENDING.lock() = Some(Pending {
            token,
            project: session.id(),
            page,
            revision: session.revision(),
            edit,
            png,
        });
        Ok(LetteringPreview {
            token,
            page,
            matched,
            total,
            missing,
            resized,
        })
    })
    .await??;
    Ok(Some(preview))
}

#[tauri::command]
#[specta::specta]
pub fn preview_lettering(token: Uuid) -> Result<Bytes> {
    let pending = PENDING.lock();
    let p = pending
        .as_ref()
        .filter(|p| p.token == token)
        .context("the preview is no longer current")?;
    Ok(Bytes(p.png.clone()))
}

#[tauri::command]
#[specta::specta]
pub async fn apply_lettering(app: State<'_, Arc<App>>, token: Uuid) -> Result<()> {
    let app = Arc::clone(&app);
    tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        let p = {
            let mut pending = PENDING.lock();
            ensure!(
                pending.as_ref().is_some_and(|p| p.token == token),
                "the preview is no longer current"
            );
            pending.take().context("the preview is no longer current")?
        };
        let current = app.project.lock();
        let project = current.as_ref().context("no project is open")?;
        ensure!(
            project.page == Some(p.page),
            "the page changed; preview the return again"
        );
        let mut session = project.session.lock();
        ensure!(
            session.id() == p.project && session.revision() == p.revision,
            "the project changed; preview the return again"
        );
        session.apply(p.edit)?;
        Ok(())
    })
    .await??;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn cancel_lettering(token: Uuid) {
    let mut p = PENDING.lock();
    if p.as_ref().is_some_and(|p| p.token == token) {
        *p = None;
    }
}
