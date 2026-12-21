//! Native batch placement. Matching is completed before any edit so that ambiguous
//! filenames can never silently overwrite earlier selections in the same batch.
use std::{
    collections::HashMap,
    io::BufReader,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context as _, ensure};
use image::{DynamicImage, ImageDecoder as _, ImageFormat, ImageReader, Limits, RgbaImage};
use koharu_pipeline::{lettering_workspace_regions, lettering_workspace_render};
use koharu_scene::{Edit, PageId, Session};
use parking_lot::{Mutex, MutexGuard};
use serde::Serialize;
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::Result;
use crate::app::{App, Project};

const MAX_EDGE: u32 = 32_768;
const MAX_PIXELS: u64 = 28_000_000;
const MAX_INPUT_BYTES: u64 = 256 * 1024 * 1024;
static BATCH: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
type OpenSession = Arc<Mutex<Session>>;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Applied,
    Failed,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchPage {
    file_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_id: Option<String>,
    status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetteringBatchReport {
    requested: usize,
    applied: usize,
    failed: usize,
    pages: Vec<BatchPage>,
}

fn match_page<'a>(
    stem: &str,
    pages: impl IntoIterator<Item = (PageId, Option<&'a str>)>,
) -> anyhow::Result<PageId> {
    if let Ok(uuid) = stem.parse::<PageId>() {
        return pages
            .into_iter()
            .find_map(|(id, _)| (id == uuid).then_some(id))
            .context("the exported page ID is not in this project");
    }
    let mut named = pages
        .into_iter()
        .filter_map(|(id, name)| (name == Some(stem)).then_some(id));
    let page = named.next().context("no page matches this filename")?;
    ensure!(
        named.next().is_none(),
        "more than one page has this filename"
    );
    Ok(page)
}

struct Candidate {
    file: PathBuf,
    result: anyhow::Result<PageId>,
}

fn candidates(project: &koharu_scene::Project, files: Vec<PathBuf>) -> Vec<Candidate> {
    files
        .into_iter()
        .map(|file| Candidate {
            result: file
                .file_stem()
                .and_then(|stem| stem.to_str())
                .context("invalid filename")
                .and_then(|stem| {
                    match_page(
                        stem,
                        project.pages().map(|page| (page.id, page.name.as_deref())),
                    )
                }),
            file,
        })
        .collect()
}

fn duplicate_counts(candidates: &[Candidate]) -> HashMap<PageId, usize> {
    let mut counts = HashMap::new();
    for candidate in candidates {
        if let Ok(id) = candidate.result {
            *counts.entry(id).or_default() += 1;
        }
    }
    counts
}

fn open_project<'a>(
    app: &'a App,
    expected: &OpenSession,
) -> anyhow::Result<MutexGuard<'a, Option<Project>>> {
    let guard = app.project.lock();
    let project = guard.as_ref().context("no project is open")?;
    ensure!(
        Arc::ptr_eq(expected, &project.session),
        "the open project changed"
    );
    Ok(guard)
}

fn decode(path: &Path) -> anyhow::Result<RgbaImage> {
    // Report only the selected basename and opaque failure categories to the UI,
    // not absolute paths from platform decoder errors.
    let meta = std::fs::symlink_metadata(path)
        .map_err(|_| anyhow::anyhow!("cannot inspect the selected image"))?;
    ensure!(meta.is_file(), "expected a regular image file");
    ensure!(
        meta.len() <= MAX_INPUT_BYTES,
        "the returned image is too large"
    );
    let file =
        std::fs::File::open(path).map_err(|_| anyhow::anyhow!("cannot open the selected image"))?;
    let mut reader = ImageReader::new(BufReader::new(file))
        .with_guessed_format()
        .map_err(|_| anyhow::anyhow!("cannot identify the image format"))?;
    ensure!(
        matches!(
            reader.format(),
            Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
        ),
        "expected a PNG, JPEG, or WebP image"
    );
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_EDGE);
    limits.max_image_height = Some(MAX_EDGE);
    limits.max_alloc = Some(MAX_PIXELS * 8);
    reader.limits(limits);
    let decoder = reader.into_decoder().map_err(|_| {
        anyhow::anyhow!("cannot decode the image header or its dimensions exceed the limit")
    })?;
    let (w, h) = decoder.dimensions();
    ensure!(
        w != 0
            && h != 0
            && w <= MAX_EDGE
            && h <= MAX_EDGE
            && u64::from(w) * u64::from(h) <= MAX_PIXELS
            && decoder.total_bytes() <= MAX_PIXELS * 8,
        "the returned image is too large"
    );
    Ok(DynamicImage::from_decoder(decoder)
        .map_err(|_| anyhow::anyhow!("cannot decode the selected image"))?
        .into_rgba8())
}

fn apply_page(
    app: &App,
    session: &OpenSession,
    id: PageId,
    file: &Path,
    label: &str,
) -> anyhow::Result<()> {
    drop(open_project(app, session)?);
    let image = decode(file)?;
    let (revision, ops) = {
        let lock = session.lock();
        // A page can be renamed, removed, or duplicated while an earlier file
        // was being decoded. Never commit a stale by-name match.
        let project = lock.project();
        let stem = file
            .file_stem()
            .and_then(|stem| stem.to_str())
            .context("invalid filename")?;
        ensure!(
            match_page(
                stem,
                project.pages().map(|page| (page.id, page.name.as_deref()))
            )? == id,
            "the matching page changed"
        );
        // Fresh pages are all selected by the pipeline; existing controls
        // include any per-page exclusions and styling already saved by the user.
        let regions = lettering_workspace_regions(&lock, id)?;
        ensure!(
            regions
                .iter()
                .any(|region| region.enabled && !region.superseded),
            "no lettering regions are selected"
        );
        let layout = lettering_workspace_render(&lock, id, &image, &regions, label)?;
        (lock.revision(), layout.ops)
    };
    // Acquire in the same project -> session order as the workspace command.
    // Holding the project guard at commit prevents writing to a closed session.
    let _open = open_project(app, session)?;
    let mut lock = session.lock();
    ensure!(
        lock.revision() == revision,
        "the project changed during rendering"
    );
    lock.apply(Edit {
        label: label.to_owned(),
        ops,
    })?;
    Ok(())
}

#[tauri::command]
pub(crate) async fn lettering_import_batch(
    label: String,
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
) -> Result<Option<LetteringBatchReport>> {
    ensure_label(&label)?;
    let _batch = BATCH
        .try_lock()
        .map_err(|_| anyhow::anyhow!("a lettering batch is already open"))?;
    let session = app.session()?;
    let Some(selected) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .add_filter("PNG / JPEG / WebP", &["png", "jpg", "jpeg", "webp"])
        .pick_files()
        .await
    else {
        return Ok(None);
    };
    drop(open_project(&app, &session)?);
    app.screen.finish_typing(Arc::clone(&app)).await;
    drop(open_project(&app, &session)?);
    let files = selected
        .into_iter()
        .map(|file| file.path().to_owned())
        .collect();
    let app = Arc::clone(&app);
    Ok(Some(
        tokio::task::spawn_blocking(move || {
            let project = session.lock().project();
            let candidates = candidates(&project, files);
            let counts = duplicate_counts(&candidates);
            let mut report = LetteringBatchReport {
                requested: candidates.len(),
                applied: 0,
                failed: 0,
                pages: Vec::with_capacity(candidates.len()),
            };
            for Candidate { file, result } in candidates {
                let file_name = file
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let page_id = result.as_ref().ok().map(ToString::to_string);
                let outcome = result.and_then(|page| {
                    ensure!(
                        counts.get(&page) == Some(&1),
                        "more than one selected image matches this page"
                    );
                    apply_page(&app, &session, page, &file, &label)
                });
                let (status, error) = match outcome {
                    Ok(()) => {
                        report.applied += 1;
                        (Status::Applied, None)
                    }
                    Err(error) => {
                        report.failed += 1;
                        (Status::Failed, Some(error.to_string()))
                    }
                };
                report.pages.push(BatchPage {
                    file_name,
                    page_id,
                    status,
                    error,
                });
            }
            report
        })
        .await?,
    ))
}

fn ensure_label(label: &str) -> anyhow::Result<()> {
    ensure!(
        !label.trim().is_empty() && label.len() <= 256 && !label.chars().any(char::is_control),
        "invalid history label"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u32) -> PageId {
        format!("00000000-0000-0000-0000-{n:012}").parse().unwrap()
    }

    #[test]
    fn stable_page_id_takes_priority_and_a_foreign_id_never_falls_back_to_name() {
        let a = id(1);
        let b = id(2);
        let a_name = a.to_string();
        let foreign_name = id(99).to_string();
        let pages = [(a, Some(foreign_name.as_str())), (b, Some(a_name.as_str()))];
        assert_eq!(match_page(&a_name, pages).unwrap(), a);
        assert!(match_page(&foreign_name, pages).is_err());
    }

    #[test]
    fn filename_match_is_exact_and_requires_one_page() {
        let a = id(1);
        let b = id(2);
        let c = id(3);
        let pages = [(a, Some("第01话.001")), (b, Some("002")), (c, Some("002"))];
        assert_eq!(match_page("第01话.001", pages).unwrap(), a);
        assert!(match_page("第01话", pages).is_err());
        assert!(match_page("002", pages).is_err());
    }

    #[test]
    fn duplicate_selection_counts_every_match_before_placement() {
        let a = id(1);
        let b = id(2);
        let candidates = [
            Candidate {
                file: "first.png".into(),
                result: Ok(a),
            },
            Candidate {
                file: "by-uuid.webp".into(),
                result: Ok(a),
            },
            Candidate {
                file: "other.jpeg".into(),
                result: Ok(b),
            },
            Candidate {
                file: "unknown.png".into(),
                result: Err(anyhow::anyhow!("unmatched")),
            },
        ];
        let counts = duplicate_counts(&candidates);
        assert_eq!(counts.get(&a), Some(&2));
        assert_eq!(counts.get(&b), Some(&1));
    }
}
