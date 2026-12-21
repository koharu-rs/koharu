//! Local exchange of the filtered image translator's white sheets.

use std::{
    collections::HashSet,
    io::{BufWriter, ErrorKind, Write as _},
    path::Path,
    sync::Arc,
};

use anyhow::{Context as _, ensure};
use image::{DynamicImage, ImageFormat, ImageReader};
use koharu_pipeline::{
    export_lettering, export_lettering_transparent, frame_lettering_sheet, import_lettering,
};
use koharu_scene::{Edit, PageId, Uuid};
use serde::{Deserialize, Serialize};
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::Result;
use crate::app::App;

#[tauri::command]
pub async fn export_lettering_sheets(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
) -> Result<Option<usize>> {
    let session = app.session()?;
    let Some(folder) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .pick_folder()
        .await
    else {
        return Ok(None);
    };
    ensure_open(&app, &session)?;
    let folder = folder.path().to_owned();
    Ok(Some(
        tokio::task::spawn_blocking(move || {
            let (project, id) = {
                let session = session.lock();
                (session.project(), session.id())
            };
            let folder = folder.join(format!("Koharu-lettering-{id}"));
            let mut written = 0;
            for page in project.pages() {
                let Some(sheet) = export_lettering(&session.lock(), page.id)? else {
                    continue;
                };
                fs_err::create_dir_all(&folder)?;
                ensure!(
                    !fs_err::symlink_metadata(&folder)?.file_type().is_symlink(),
                    "the export folder is a symbolic link"
                );
                let path = folder.join(format!("{}.png", page.id));
                write_png(&path, sheet)
                    .with_context(|| format!("page {}: {written} already exported", page.id))?;
                written += 1;
            }
            ensure!(written != 0, "no pages have editable lettering masks");
            anyhow::Ok(written)
        })
        .await??,
    ))
}

/// Which pages to consider; "current" explicitly captures the page at the UI click.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LetteringExportScope {
    Current,
    Selected,
    All,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LetteringExportFormat {
    #[default]
    White,
    Transparent,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LetteringExportOptions {
    pub scope: LetteringExportScope,
    #[serde(default)]
    pub page_ids: Vec<PageId>,
    #[serde(default)]
    pub format: LetteringExportFormat,
    /// Overwrite is opt-in for the batch action.
    #[serde(default)]
    pub overwrite: bool,
    #[serde(default)]
    pub registration_marks: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LetteringExportStatus {
    Written,
    Replaced,
    SkippedExisting,
    SkippedNoEditableLettering,
    Failed,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LetteringExportPage {
    pub page_id: PageId,
    pub file_name: String,
    pub status: LetteringExportStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LetteringExportReport {
    pub requested: usize,
    pub written: usize,
    pub replaced: usize,
    pub skipped: usize,
    pub failed: usize,
    pub pages: Vec<LetteringExportPage>,
}

/// Export original lettering, without requiring clean-up, into the project's
/// exchange directory. A failure on one page never prevents later pages.
#[tauri::command]
pub async fn export_lettering_batch(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    options: LetteringExportOptions,
) -> Result<Option<LetteringExportReport>> {
    let session = app.session()?;
    let (id, pages) = {
        let session = session.lock();
        (
            session.id(),
            export_pages(&session.project(), options.scope, options.page_ids)?,
        )
    };
    let Some(folder) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .pick_folder()
        .await
    else {
        return Ok(None);
    };
    ensure_open(&app, &session)?;
    let folder = folder.path().join(format!("Koharu-lettering-{id}"));

    Ok(Some(
        tokio::task::spawn_blocking(move || {
            let mut report = LetteringExportReport {
                requested: pages.len(),
                pages: Vec::with_capacity(pages.len()),
                ..Default::default()
            };
            for page in pages {
                let name = format!("{page}.png");
                let path = folder.join(&name);
                let outcome = (|| -> anyhow::Result<LetteringExportStatus> {
                    let image = {
                        let session = session.lock();
                        match options.format {
                            LetteringExportFormat::White => {
                                export_lettering(&session, page)?.map(DynamicImage::ImageLuma8)
                            }
                            LetteringExportFormat::Transparent => {
                                export_lettering_transparent(&session, page)?
                                    .map(DynamicImage::ImageRgba8)
                            }
                        }
                    };
                    let Some(image) = image else {
                        return Ok(LetteringExportStatus::SkippedNoEditableLettering);
                    };
                    let image = if options.registration_marks {
                        DynamicImage::ImageRgba8(frame_lettering_sheet(&image.into_rgba8()))
                    } else {
                        image
                    };
                    fs_err::create_dir_all(&folder)?;
                    ensure!(
                        fs_err::symlink_metadata(&folder)?.file_type().is_dir(),
                        "the export folder is not a real directory"
                    );
                    write_exchange_png(&path, image, options.overwrite)
                })();
                let (status, error) = match outcome {
                    Ok(status) => (status, None),
                    Err(err) => (LetteringExportStatus::Failed, Some(format!("{err:#}"))),
                };
                match status {
                    LetteringExportStatus::Written => report.written += 1,
                    LetteringExportStatus::Replaced => report.replaced += 1,
                    LetteringExportStatus::SkippedExisting
                    | LetteringExportStatus::SkippedNoEditableLettering => report.skipped += 1,
                    LetteringExportStatus::Failed => report.failed += 1,
                }
                report.pages.push(LetteringExportPage {
                    page_id: page,
                    file_name: name,
                    status,
                    error,
                });
            }
            report
        })
        .await?,
    ))
}

fn export_pages(
    project: &koharu_scene::Project,
    scope: LetteringExportScope,
    page_ids: Vec<PageId>,
) -> anyhow::Result<Vec<PageId>> {
    let pages = match scope {
        LetteringExportScope::Current => {
            ensure!(page_ids.len() == 1, "specify exactly one current page");
            page_ids
        }
        LetteringExportScope::Selected => {
            ensure!(!page_ids.is_empty(), "select at least one page");
            page_ids
        }
        LetteringExportScope::All => {
            ensure!(
                page_ids.is_empty(),
                "do not specify page IDs when exporting all pages"
            );
            project.pages().map(|page| page.id).collect()
        }
    };
    let mut seen = HashSet::new();
    Ok(pages
        .into_iter()
        .filter(|page| seen.insert(*page))
        .collect())
}

fn write_png(path: &Path, image: image::GrayImage) -> anyhow::Result<()> {
    write_exchange_png(path, DynamicImage::ImageLuma8(image), true)?;
    Ok(())
}

fn regular_file_exists(path: &Path) -> anyhow::Result<bool> {
    match fs_err::symlink_metadata(path) {
        Ok(meta) => {
            ensure!(
                meta.file_type().is_file(),
                "the destination is not a regular file"
            );
            Ok(true)
        }
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err.into()),
    }
}

/// Stage a complete PNG beside the destination. Hard linking the staged file
/// publishes without ever clobbering a file created after the initial check.
fn write_exchange_png(
    path: &Path,
    image: DynamicImage,
    overwrite: bool,
) -> anyhow::Result<LetteringExportStatus> {
    let exists = regular_file_exists(path)?;
    if exists && !overwrite {
        return Ok(LetteringExportStatus::SkippedExisting);
    }
    let temporary = path.with_extension(format!("{}.part", Uuid::new_v4()));
    let file = fs_err::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let result = (|| -> anyhow::Result<LetteringExportStatus> {
        let mut out = BufWriter::new(file);
        image.write_to(&mut out, ImageFormat::Png)?;
        out.flush()?;
        drop(out);

        if overwrite {
            let replaces = regular_file_exists(path)?;
            fs_err::rename(&temporary, path)?;
            return Ok(if replaces {
                LetteringExportStatus::Replaced
            } else {
                LetteringExportStatus::Written
            });
        }

        match fs_err::hard_link(&temporary, path) {
            Ok(()) => Ok(LetteringExportStatus::Written),
            Err(err) if err.kind() == ErrorKind::AlreadyExists => {
                // Do not follow, overwrite, or treat symlinks as normal PNGs.
                ensure!(regular_file_exists(path)?, "the destination changed");
                Ok(LetteringExportStatus::SkippedExisting)
            }
            Err(err) => Err(err.into()),
        }
    })();
    let _ = fs_err::remove_file(&temporary);
    result
}

fn ensure_open(
    app: &App,
    expected: &Arc<parking_lot::Mutex<koharu_scene::Session>>,
) -> anyhow::Result<()> {
    ensure!(
        Arc::ptr_eq(expected, &app.session()?),
        "the open project changed"
    );
    Ok(())
}

#[tauri::command]
pub async fn import_lettering_sheets(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    label: String,
) -> Result<Option<usize>> {
    let session = app.session()?;
    let Some(files) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .add_filter("PNG / JPEG / WebP", &["png", "jpg", "jpeg", "webp"])
        .pick_files()
        .await
    else {
        return Ok(None);
    };
    ensure_open(&app, &session)?;
    app.screen.finish_typing(Arc::clone(&app)).await;
    ensure_open(&app, &session)?;
    let files: Vec<_> = files.into_iter().map(|it| it.path().to_owned()).collect();
    Ok(Some(
        tokio::task::spawn_blocking(move || {
            let mut seen = HashSet::new();
            let project = session.lock().project();
            let pairs = files
                .into_iter()
                .map(|file| {
                    let name = file
                        .file_stem()
                        .and_then(|it| it.to_str())
                        .context("invalid filename")?;
                    let page: PageId = name.parse().with_context(|| {
                        format!("keep the exported filename: {}", file.display())
                    })?;
                    project.page(page)?;
                    ensure!(
                        seen.insert(page),
                        "more than one returned image for page {page}"
                    );
                    Ok((page, file))
                })
                .collect::<anyhow::Result<Vec<_>>>()?;
            let count = pairs.len();
            for (imported, (page, file)) in pairs.into_iter().enumerate() {
                (|| -> anyhow::Result<()> {
                    let reader = ImageReader::open(&file)?.with_guessed_format()?;
                    ensure!(
                        matches!(
                            reader.format(),
                            Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
                        ),
                        "expected a PNG, JPEG, or WebP image"
                    );
                    let image = reader.decode()?.into_rgba8();
                    let mut session = session.lock();
                    let ops = import_lettering(&session, page, &image, &label)?;
                    session.apply(Edit {
                        label: label.clone(),
                        ops,
                    })?;
                    Ok(())
                })()
                .with_context(|| {
                    format!("{}: {imported} page(s) already imported", file.display())
                })?;
            }
            anyhow::Ok(count)
        })
        .await??,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_export_folder(test: impl FnOnce(&Path)) {
        struct Remove(std::path::PathBuf);
        impl Drop for Remove {
            fn drop(&mut self) {
                let _ = fs_err::remove_dir_all(&self.0);
            }
        }
        let folder = Remove(std::env::temp_dir().join(format!("koharu-export-{}", Uuid::new_v4())));
        fs_err::create_dir(&folder.0).unwrap();
        test(&folder.0);
    }

    #[test]
    fn export_skips_existing_until_overwrite_is_explicit() {
        with_export_folder(|folder| {
            let path = folder.join("page.png");
            let pixel = |alpha| {
                DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
                    1,
                    1,
                    image::Rgba([255, 255, 255, alpha]),
                ))
            };
            assert_eq!(
                write_exchange_png(&path, pixel(240), false).unwrap(),
                LetteringExportStatus::Written
            );
            assert_eq!(
                write_exchange_png(&path, pixel(80), false).unwrap(),
                LetteringExportStatus::SkippedExisting
            );
            assert_eq!(
                image::open(&path).unwrap().into_rgba8()[(0, 0)].0,
                [255, 255, 255, 240]
            );
            assert_eq!(
                write_exchange_png(&path, pixel(80), true).unwrap(),
                LetteringExportStatus::Replaced
            );
            assert_eq!(
                image::open(&path).unwrap().into_rgba8()[(0, 0)].0,
                [255, 255, 255, 80]
            );
            assert_eq!(fs_err::read_dir(folder).unwrap().count(), 1);
        });
    }

    #[test]
    fn export_never_replaces_a_nonregular_destination() {
        with_export_folder(|folder| {
            let path = folder.join("page.png");
            fs_err::create_dir(&path).unwrap();
            let sample = DynamicImage::ImageLuma8(image::GrayImage::new(1, 1));
            assert!(write_exchange_png(&path, sample.clone(), false).is_err());
            assert!(write_exchange_png(&path, sample, true).is_err());
            assert!(path.is_dir());
            assert_eq!(fs_err::read_dir(folder).unwrap().count(), 1);
        });
    }

    #[cfg(unix)]
    #[test]
    fn export_never_follows_a_destination_symlink() {
        with_export_folder(|folder| {
            let path = folder.join("page.png");
            let target = folder.join("source.png");
            fs_err::write(&target, b"original").unwrap();
            std::os::unix::fs::symlink(&target, &path).unwrap();
            let sample = DynamicImage::ImageLuma8(image::GrayImage::new(1, 1));
            assert!(write_exchange_png(&path, sample.clone(), false).is_err());
            assert!(write_exchange_png(&path, sample, true).is_err());
            assert_eq!(fs_err::read(&target).unwrap(), b"original");
            assert!(
                fs_err::symlink_metadata(&path)
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
        });
    }
}
