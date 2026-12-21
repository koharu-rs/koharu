//! Native file selection and transactional commit for the lettering workspace.

use std::{
    io::Cursor,
    path::Path,
    sync::{Arc, Weak},
};

use anyhow::{Context as _, ensure};
use image::{
    DynamicImage, ImageDecoder as _, ImageFormat, ImageReader, Limits, RgbaImage,
    imageops::FilterType,
};
use koharu_pipeline::{
    LetteringRegion, lettering_workspace_base, lettering_workspace_edit_base as edit_base,
    lettering_workspace_fit, lettering_workspace_fresh_regions, lettering_workspace_native_preview,
    lettering_workspace_regions, lettering_workspace_render,
    lettering_workspace_reset as reset_workspace, lettering_workspace_return,
};
use koharu_scene::{Edit, LayerId, PageId, Revision, Session, Size};
use parking_lot::{Mutex, MutexGuard};
use serde::Serialize;
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::Result;
use crate::app::{App, Project};

type OpenSession = Arc<Mutex<Session>>;

const LABEL: &str = "Apply translated lettering";
const RESET_LABEL: &str = "Reset translated lettering";
const PREVIEW_EDGE: u32 = 1200;
const MAX_IMAGE_EDGE: u32 = 32_768;
const MAX_IMAGE_PIXELS: u64 = 80_000_000;

// One provisional image, never part of the project history. A weak reference
// keeps a closed project's database from remaining locked.
struct Staged {
    session: Weak<Mutex<Session>>,
    page: PageId,
    image: Arc<RgbaImage>,
}

#[derive(Default)]
struct Staging {
    generation: u64,
    current: Option<Staged>,
}

static STAGING: Mutex<Staging> = Mutex::new(Staging {
    generation: 0,
    current: None,
});

impl Staging {
    fn image(&self, session: &OpenSession, page: PageId) -> Option<Arc<RgbaImage>> {
        self.current
            .as_ref()
            .filter(|staged| staged.page == page && staged.session.ptr_eq(&Arc::downgrade(session)))
            .map(|staged| Arc::clone(&staged.image))
    }

    fn prune_closed(&mut self) {
        if self
            .current
            .as_ref()
            .is_some_and(|staged| staged.session.strong_count() == 0)
        {
            self.replace(None);
        }
    }

    fn replace(&mut self, current: Option<Staged>) {
        self.generation = self.generation.wrapping_add(1);
        self.current = current;
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetteringView {
    width: u32,
    height: u32,
    preview: Option<String>,
    staged: bool,
    regions: Vec<LetteringRegion>,
}

fn current_project<'a>(
    app: &'a App,
    page: PageId,
    expected: Option<&OpenSession>,
) -> anyhow::Result<MutexGuard<'a, Option<Project>>> {
    let guard = app.project.lock();
    let project = guard.as_ref().context("no project is open")?;
    ensure!(
        expected.is_none_or(|session| Arc::ptr_eq(session, &project.session)),
        "the open project changed"
    );
    ensure!(project.page == Some(page), "the shown page changed");
    Ok(guard)
}

fn current_session(app: &App, page: PageId) -> anyhow::Result<OpenSession> {
    let project = current_project(app, page, None)?;
    Ok(Arc::clone(
        &project.as_ref().context("no project is open")?.session,
    ))
}

fn check_snapshot(
    session: &Session,
    revision: &Revision,
    staging: &Staging,
    generation: u64,
) -> anyhow::Result<()> {
    ensure!(
        &session.revision() == revision,
        "the project changed; reopen the workspace"
    );
    ensure!(
        staging.generation == generation,
        "the pending translated image changed"
    );
    Ok(())
}

#[tauri::command]
pub(crate) async fn lettering_workspace_edit_base(
    page_id: PageId,
    label: String,
    app: State<'_, Arc<App>>,
) -> Result<LayerId> {
    let session = current_session(&app, page_id)?;
    app.screen.finish_typing(Arc::clone(&app)).await;
    let label = label.trim();
    ensure!(
        !label.is_empty() && label.chars().count() <= 80,
        "invalid base repair label"
    );
    let _open = current_project(&app, page_id, Some(&session))?;
    let mut session = session.lock();
    let (id, ops) = edit_base(&session, page_id, label)?;
    if !ops.is_empty() {
        session.apply(Edit {
            label: label.to_owned(),
            ops,
        })?;
    }
    Ok(id)
}

#[tauri::command]
pub(crate) async fn lettering_workspace_state(
    page_id: PageId,
    app: State<'_, Arc<App>>,
) -> Result<LetteringView> {
    let session = current_session(&app, page_id)?;
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || {
        let (generation, pending) = {
            let mut staging = STAGING.lock();
            staging.prune_closed();
            (staging.generation, staging.image(&session, page_id))
        };
        let (revision, size, preview, regions, editable) = {
            let session = session.lock();
            let size = session.project().page(page_id)?.size;
            let regions = lettering_workspace_regions(&session, page_id)?;
            let (preview, regions, editable) = match &pending {
                Some(image) => {
                    let layout =
                        lettering_workspace_render(&session, page_id, image, &regions, LABEL)?;
                    (layout.preview, layout.regions, true)
                }
                None => (
                    lettering_workspace_native_preview(&session, page_id)?,
                    regions,
                    lettering_workspace_return(&session, page_id)?.is_some(),
                ),
            };
            (session.revision(), size, preview, regions, editable)
        };
        let view = make_view(size, preview, regions, editable)?;
        let _project = current_project(&app, page_id, Some(&session))?;
        check_snapshot(&session.lock(), &revision, &STAGING.lock(), generation)?;
        anyhow::Ok(view)
    })
    .await??)
}

#[tauri::command]
pub(crate) async fn lettering_workspace_reference(
    page_id: PageId,
    translated: bool,
    registered: Option<bool>,
    app: State<'_, Arc<App>>,
) -> Result<Option<String>> {
    let session = current_session(&app, page_id)?;
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || {
        let (generation, pending) = {
            let staging = STAGING.lock();
            (staging.generation, staging.image(&session, page_id))
        };
        let (revision, size, preview, anchors) = {
            let session = session.lock();
            let image = if translated {
                match pending {
                    Some(pending) => Some(pending),
                    None => lettering_workspace_return(&session, page_id)?.map(Arc::new),
                }
            } else {
                Some(Arc::new(lettering_workspace_base(&session, page_id)?))
            };
            let size = session.project().page(page_id)?.size;
            let anchors = if translated && registered.unwrap_or(false) {
                lettering_workspace_regions(&session, page_id)?
            } else {
                Vec::new()
            };
            (session.revision(), size, image, anchors)
        };
        let encoded = preview
            .as_deref()
            .map(|image| {
                if translated && registered.unwrap_or(false) {
                    let fitted = lettering_workspace_fit(image, size.width, size.height, &anchors)?;
                    encode_preview(&fitted)
                } else {
                    encode_preview(image)
                }
            })
            .transpose()?;
        let _project = current_project(&app, page_id, Some(&session))?;
        check_snapshot(&session.lock(), &revision, &STAGING.lock(), generation)?;
        anyhow::Ok(encoded)
    })
    .await??)
}

#[tauri::command]
pub(crate) async fn lettering_workspace_choose(
    page_id: PageId,
    window: Window<CefRuntime>,
    app: State<'_, Arc<App>>,
) -> Result<Option<LetteringView>> {
    let session = current_session(&app, page_id)?;
    let generation = {
        let mut staging = STAGING.lock();
        staging.prune_closed();
        staging.generation
    };
    let Some(selected) = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .add_filter("PNG / JPEG / WebP", &["png", "jpg", "jpeg", "webp"])
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    drop(current_project(&app, page_id, Some(&session))?);
    let path = selected.path().to_owned();
    let app = Arc::clone(&app);
    Ok(Some(
        tokio::task::spawn_blocking(move || {
            let image = decode_return(&path)?;
            let (revision, size, preview, regions) = {
                let session = session.lock();
                let size = session.project().page(page_id)?.size;
                let regions = lettering_workspace_regions(&session, page_id)?;
                let layout =
                    lettering_workspace_render(&session, page_id, &image, &regions, LABEL)?;
                (session.revision(), size, layout.preview, layout.regions)
            };
            let view = make_view(size, preview, regions, true)?;
            let _project = current_project(&app, page_id, Some(&session))?;
            let guard = session.lock();
            let mut staging = STAGING.lock();
            check_snapshot(&guard, &revision, &staging, generation)?;
            staging.replace(Some(Staged {
                session: Arc::downgrade(&session),
                page: page_id,
                image: Arc::new(image),
            }));
            anyhow::Ok(view)
        })
        .await??,
    ))
}

#[tauri::command]
pub(crate) async fn lettering_workspace_apply(
    page_id: PageId,
    regions: Vec<LetteringRegion>,
    app: State<'_, Arc<App>>,
) -> Result<LetteringView> {
    let session = current_session(&app, page_id)?;
    let (generation, pending) = {
        let staging = STAGING.lock();
        (staging.generation, staging.image(&session, page_id))
    };
    app.screen.finish_typing(Arc::clone(&app)).await;
    drop(current_project(&app, page_id, Some(&session))?);

    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || {
        let provisional = pending.is_some();
        let (revision, size, layout) = {
            let session = session.lock();
            let size = session.project().page(page_id)?.size;
            let image = if let Some(pending) = pending {
                pending
            } else {
                Arc::new(
                    lettering_workspace_return(&session, page_id)?
                        .context("choose a returned lettering image first")?,
                )
            };
            let layout = lettering_workspace_render(&session, page_id, &image, &regions, LABEL)?;
            (session.revision(), size, layout)
        };
        // Encode before committing: an encoding failure must never look like
        // an apply failure after a history step has already been made.
        let view = make_view(size, layout.preview, layout.regions, true)?;
        // Reacquire in project -> session -> staging order. Holding the project
        // guard over the commit prevents a concurrent close from taking it.
        let _project = current_project(&app, page_id, Some(&session))?;
        let mut session = session.lock();
        let mut staging = STAGING.lock();
        check_snapshot(&session, &revision, &staging, generation)?;
        session.apply(Edit {
            label: LABEL.to_owned(),
            ops: layout.ops,
        })?;
        if provisional {
            staging.replace(None);
        }
        anyhow::Ok(view)
    })
    .await??)
}

#[tauri::command]
pub(crate) async fn lettering_workspace_reset(
    page_id: PageId,
    app: State<'_, Arc<App>>,
) -> Result<LetteringView> {
    let session = current_session(&app, page_id)?;
    let generation = STAGING.lock().generation;
    app.screen.finish_typing(Arc::clone(&app)).await;
    drop(current_project(&app, page_id, Some(&session))?);

    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || {
        let (revision, view, ops) = {
            let mut session = session.lock();
            let size = session.project().page(page_id)?.size;
            let ops = reset_workspace(&session, page_id)?;
            // The temporary scene keeps native repair pixels; do not show
            // the original unedited scan after a round-trip-only reset.
            let trial = session.preview(&Edit {
                label: RESET_LABEL.to_owned(),
                ops: ops.clone(),
            })?;
            let preview = app
                .renderer
                .passing()
                .render_project(&session, &trial, page_id)?
                .rasterize()?
                .image;
            let regions = lettering_workspace_fresh_regions(&session, page_id)?;
            (
                session.revision(),
                make_view(size, preview, regions, false)?,
                ops,
            )
        };
        let _project = current_project(&app, page_id, Some(&session))?;
        let mut guard = session.lock();
        let mut staging = STAGING.lock();
        check_snapshot(&guard, &revision, &staging, generation)?;
        if !ops.is_empty() {
            guard.apply(Edit {
                label: RESET_LABEL.to_owned(),
                ops,
            })?;
        }
        if staging.image(&session, page_id).is_some() {
            staging.replace(None);
        } else {
            // Invalidate a pending import started before reset, even if its
            // file dialog was open and had not staged anything yet.
            staging.generation = staging.generation.wrapping_add(1);
        }
        anyhow::Ok(view)
    })
    .await??)
}

fn decode_return(path: &Path) -> anyhow::Result<RgbaImage> {
    ensure!(fs_err::metadata(path)?.is_file(), "expected an image file");
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    let format = reader.format();
    ensure!(
        matches!(
            format,
            Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
        ),
        "expected a PNG, JPEG, or WebP image"
    );
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_EDGE);
    limits.max_image_height = Some(MAX_IMAGE_EDGE);
    let mut reader = reader;
    reader.limits(limits);
    let decoder = reader.into_decoder()?;
    let (width, height) = decoder.dimensions();
    ensure!(
        width != 0
            && height != 0
            && width <= MAX_IMAGE_EDGE
            && height <= MAX_IMAGE_EDGE
            && u64::from(width) * u64::from(height) <= MAX_IMAGE_PIXELS
            && decoder.total_bytes() <= 512 * 1024 * 1024,
        "the returned image is too large"
    );
    Ok(DynamicImage::from_decoder(decoder)?.into_rgba8())
}

fn make_view(
    size: Size,
    preview: RgbaImage,
    regions: Vec<LetteringRegion>,
    staged: bool,
) -> anyhow::Result<LetteringView> {
    ensure!(
        preview.dimensions() == (size.width, size.height),
        "lettering preview does not match page dimensions"
    );
    Ok(LetteringView {
        width: size.width,
        height: size.height,
        preview: Some(encode_preview(&preview)?),
        staged,
        regions,
    })
}

fn encode_preview(preview: &RgbaImage) -> anyhow::Result<String> {
    let (width, height) = preview.dimensions();
    let mut bytes = Cursor::new(Vec::new());
    if width.max(height) > PREVIEW_EDGE {
        let scale = f64::from(PREVIEW_EDGE) / f64::from(width.max(height));
        let w = (f64::from(width) * scale).round().max(1.0) as u32;
        let h = (f64::from(height) * scale).round().max(1.0) as u32;
        image::imageops::resize(preview, w, h, FilterType::Triangle)
            .write_to(&mut bytes, ImageFormat::Png)?;
    } else {
        preview.write_to(&mut bytes, ImageFormat::Png)?;
    }
    Ok(png_uri(bytes.get_ref()))
}

// Only for local previews. Keep this transport encoding out of the scene model.
fn png_uri(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    const HEADER: &str = "data:image/png;base64,";
    let mut out = String::with_capacity(HEADER.len() + 4 * data.len().div_ceil(3));
    out.push_str(HEADER);
    for chunk in data.chunks(3) {
        let a = usize::from(chunk[0]);
        let b = usize::from(chunk.get(1).copied().unwrap_or_default());
        let c = usize::from(chunk.get(2).copied().unwrap_or_default());
        out.push(char::from(ALPHABET[a >> 2]));
        out.push(char::from(ALPHABET[((a & 3) << 4) | (b >> 4)]));
        out.push(if chunk.len() >= 2 {
            char::from(ALPHABET[((b & 15) << 2) | (c >> 6)])
        } else {
            '='
        });
        out.push(if chunk.len() >= 3 {
            char::from(ALPHABET[c & 63])
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::png_uri;

    #[test]
    fn png_transport_preserves_tail_padding() {
        assert_eq!(png_uri(b""), "data:image/png;base64,");
        assert_eq!(png_uri(b"a"), "data:image/png;base64,YQ==");
        assert_eq!(png_uri(b"ab"), "data:image/png;base64,YWI=");
        assert_eq!(png_uri(b"abc"), "data:image/png;base64,YWJj");
    }
}
