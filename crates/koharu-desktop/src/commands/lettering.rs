//! Exchange one page’s lettering as an image. The preview is kept only in
//! the open project and is committed as one edit, only on that same revision.

use std::{io::Cursor, sync::Arc};

use anyhow::{Context as _, ensure};
use image::{DynamicImage, ImageDecoder as _, ImageFormat, ImageReader, Limits};
use koharu_scene::{Edit, PageId, Revision};
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::{Bytes, Result};
use crate::app::App;

pub(crate) struct Preview {
    page: PageId,
    revision: Revision,
    edit: Edit,
}

#[tauri::command]
#[specta::specta]
pub async fn export_lettering(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    page: PageId,
) -> Result<()> {
    let session = app.session()?;
    let Some(destination) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_file_name("lettering.png")
        .add_filter("PNG", &["png"])
        .save_file()
        .await
    else {
        return Ok(());
    };
    let path = destination.path().to_owned();
    Ok(tokio::task::spawn_blocking(move || {
        let bytes = koharu_pipeline::export_lettering(&session.lock(), page)?;
        fs_err::write(&path, bytes)?;
        anyhow::Ok(())
    })
    .await??)
}

/// An empty byte buffer means the file picker was canceled.
#[tauri::command]
#[specta::specta]
pub async fn preview_lettering(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    page: PageId,
) -> Result<Bytes> {
    let expected = app.session()?;
    let app = Arc::clone(&app);
    app.screen.finish_typing(Arc::clone(&app)).await;
    let Some(source) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .add_filter("PNG / JPEG", &["png", "PNG", "jpg", "JPG", "jpeg", "JPEG"])
        .pick_file()
        .await
    else {
        return Ok(Bytes(Vec::new()));
    };
    let path = source.path().to_owned();
    Ok(tokio::task::spawn_blocking(move || {
        let reader = ImageReader::open(path)?.with_guessed_format()?;
        ensure!(
            matches!(reader.format(), Some(ImageFormat::Png | ImageFormat::Jpeg)),
            "the translated sheet must be a PNG or JPEG"
        );
        let mut decoder = reader.into_decoder()?;
        let size = expected.lock().project().page(page)?.size;
        ensure!(
            decoder.dimensions() == (size.width, size.height),
            "the translated image must have the same dimensions as the exported sheet ({} × {})",
            size.width,
            size.height,
        );
        let mut limits = Limits::default();
        limits.reserve(decoder.total_bytes())?;
        decoder.set_limits(limits)?;
        let pixels = DynamicImage::from_decoder(decoder)?;
        let mut project = app.project.lock();
        let project = project.as_mut().context("no project is open")?;
        ensure!(
            Arc::ptr_eq(&project.session, &expected) && project.page == Some(page),
            "the current page changed while opening the translated sheet"
        );
        let mut session = project.session.lock();
        let edit = koharu_pipeline::import_lettering(&session, page, pixels)?;
        let preview = koharu_pipeline::render_lettering_preview(&mut session, page, &edit)?;
        let mut png = Cursor::new(Vec::new());
        preview.write_to(&mut png, ImageFormat::Png)?;
        project.lettering = Some(Preview {
            page,
            revision: session.revision(),
            edit,
        });
        Ok(Bytes(png.into_inner()))
    })
    .await??)
}

#[tauri::command]
#[specta::specta]
pub async fn finish_lettering(app: State<'_, Arc<App>>, confirm: bool) -> Result<()> {
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || {
        let mut project = app.project.lock();
        let Some(project) = project.as_mut() else {
            ensure!(!confirm, "the project was closed");
            return Ok(());
        };
        let preview = project.lettering.take();
        if confirm {
            let preview = preview.context("there is no lettering preview")?;
            let mut session = project.session.lock();
            ensure!(
                project.page == Some(preview.page) && session.revision() == preview.revision,
                "the project changed; import the lettering again before pasting"
            );
            session.apply(preview.edit)?;
        }
        anyhow::Ok(())
    })
    .await??)
}
