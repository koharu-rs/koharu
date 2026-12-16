//! Export: every page, or some of them, as PNG, JPEG, WebP, AVIF, JPEG XL, or
//! PSD files in a folder, as a CBZ of images, or as a PDF. As images, the pages a long strip
//! was cut into go out as that strip again. The menu picks where they go in a
//! dialog, and the agent's `export` tool is told.

use std::{
    collections::HashSet,
    io::Write as _,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context as _, anyhow, ensure};
use image::{
    ColorType, DynamicImage, Rgba, RgbaImage,
    codecs::{
        avif::AvifEncoder,
        jpeg::JpegEncoder,
        png::{CompressionType, FilterType, PngEncoder},
    },
    imageops,
};
use jxl_codec::{Channels, EncodeOptions, Quality, Samples};
use koharu_agent::{failed, schema};
use koharu_psd::Labels;
use koharu_renderer::{Finding, PreflightSeverity, Renderer};
use koharu_scene::{Background, PageId, Project, Revision, Session};
use krilla::{Document, geom::Size, image::Image, page::PageSettings};
use parking_lot::Mutex;
use rayon::prelude::*;
use rig_core::tool::{Tool, ToolContext, ToolExecutionError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::{Result, import::PDF_SCALE};
use crate::app::App;

/// What the pages go out as: a folder of images or of PSDs, a CBZ of
/// images, or a PDF.
#[derive(Clone, Debug, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Images(ImageFormat),
    /// With the names of the layers the scene names nothing, in the
    /// interface's language.
    Psd(Labels),
    Cbz(ImageFormat),
    Pdf,
}

impl ExportFormat {
    /// The extension of the one file the pages go out as, or none when each
    /// is a file of its own in a folder.
    fn extension(&self) -> Option<&'static str> {
        match self {
            Self::Images(_) | Self::Psd(_) => None,
            Self::Cbz(_) => Some("cbz"),
            Self::Pdf => Some("pdf"),
        }
    }
}

/// How a flattened page is written: PNG's without loss, the others at a
/// quality from 1 to 100, where JPEG XL's 100 is lossless.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ImageFormat {
    Png,
    Jpeg {
        #[schemars(range(min = 1, max = 100))]
        quality: u8,
    },
    Webp {
        #[schemars(range(min = 1, max = 100))]
        quality: u8,
    },
    Avif {
        #[schemars(range(min = 1, max = 100))]
        quality: u8,
    },
    Jxl {
        #[schemars(range(min = 1, max = 100))]
        quality: u8,
    },
}

impl ImageFormat {
    fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg { .. } => "jpg",
            Self::Webp { .. } => "webp",
            Self::Avif { .. } => "avif",
            Self::Jxl { .. } => "jxl",
        }
    }

    /// Fails for an image larger than the format holds or than its readers
    /// open: JPEG's sides are 16 bits; libwebp's `WEBP_MAX_DIMENSION` is
    /// 16383; libavif opens 32768 pixels a side and 16384² in all by
    /// default, as browsers and viewers do; and JPEG XL's codestream level
    /// 5, which every decoder reads, holds 2¹⁸ a side and 2²⁸ in all.
    fn check(self, width: u32, height: u32) -> anyhow::Result<()> {
        let (name, largest, most) = match self {
            Self::Png => return Ok(()),
            Self::Jpeg { .. } => ("JPEG", 65_535, u64::MAX),
            Self::Webp { .. } => ("WebP", 16_383, u64::MAX),
            Self::Avif { .. } => ("AVIF", 32_768, 16_384 * 16_384),
            Self::Jxl { .. } => ("JPEG XL", 1 << 18, 1 << 28),
        };
        ensure!(
            width.max(height) <= largest,
            "a {name} image is at most {largest} pixels a side, and this one is {width}×{height}"
        );
        ensure!(
            u64::from(width) * u64::from(height) <= most,
            "a {name} image holds at most {most} pixels, and this one is {width}×{height}"
        );
        Ok(())
    }

    fn encode(self, image: RgbaImage) -> anyhow::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        match self {
            // The png crate's own default compression: image's, the fastest,
            // leaves a page in near-grays twice the size.
            Self::Png => {
                let encoder = PngEncoder::new_with_quality(
                    &mut bytes,
                    CompressionType::Default,
                    FilterType::Adaptive,
                );
                if image.pixels().all(|pixel| pixel[3] == u8::MAX) {
                    opaque(image).write_with_encoder(encoder)?
                } else {
                    image.write_with_encoder(encoder)?
                }
            }
            // A page with no transparency needs no white under it.
            Self::Jpeg { quality } if image.pixels().all(|pixel| pixel[3] == u8::MAX) => {
                opaque(image)
                    .write_with_encoder(JpegEncoder::new_with_quality(&mut bytes, quality))?
            }
            // JPEG has no transparency, so the page is drawn over white, as
            // Photoshop's JPEG export does. Overlay's rounding can leave that
            // white's alpha at 254.
            Self::Jpeg { quality } => {
                let mut white =
                    RgbaImage::from_pixel(image.width(), image.height(), Rgba([255; 4]));
                imageops::overlay(&mut white, &image, 0, 0);
                opaque(white)
                    .write_with_encoder(JpegEncoder::new_with_quality(&mut bytes, quality))?
            }
            // libwebp leaves out the alpha of a page with no transparency.
            Self::Webp { quality } => {
                let (width, height) = image.dimensions();
                bytes = webp::Encoder::from_rgba(image.as_raw(), width, height)
                    .encode_simple(false, quality.into())
                    .map_err(|error| anyhow!("libwebp failed with {error:?}"))?
                    .to_vec();
            }
            // rav1e's speed 4 of 1 (slowest, smallest) to 10, cavif's default.
            Self::Avif { quality } => {
                let encoder = AvifEncoder::new_with_speed_quality(&mut bytes, 4, quality);
                if image.pixels().all(|pixel| pixel[3] == u8::MAX) {
                    opaque(image).write_with_encoder(encoder)?
                } else {
                    image.write_with_encoder(encoder)?
                }
            }
            Self::Jxl { quality } => {
                let (width, height) = image.dimensions();
                let image = if image.pixels().all(|pixel| pixel[3] == u8::MAX) {
                    opaque(image)
                } else {
                    DynamicImage::ImageRgba8(image)
                };
                let channels = match image.color() {
                    ColorType::L8 => Channels::Gray,
                    ColorType::Rgb8 => Channels::Rgb,
                    _ => Channels::Rgba,
                };
                // 100 is lossless, as `cjxl -q 100` is; libjxl's distance 0
                // still goes through XYB.
                let quality = match quality {
                    100 => Quality::Lossless,
                    q => Quality::Distance(jxl_codec::distance_from_quality(f32::from(q))),
                };
                bytes = jxl_codec::encode(
                    &jxl_codec::Image::new(width, height, channels, Samples::U8(image.as_bytes())),
                    &EncodeOptions {
                        quality,
                        ..EncodeOptions::default()
                    },
                )?;
            }
        }
        Ok(bytes)
    }
}

/// An opaque `image`, its alpha dropped unread, in the fewest channels that
/// hold it exactly: gray when every pixel is a gray, RGB otherwise.
fn opaque(image: RgbaImage) -> DynamicImage {
    let gray = image.pixels().all(|Rgba([r, g, b, _])| r == g && g == b);
    let image = DynamicImage::ImageRgba8(image);
    if gray {
        DynamicImage::ImageLuma8(image.to_luma8())
    } else {
        DynamicImage::ImageRgb8(image.to_rgb8())
    }
}

/// Nothing has been written while either confirmation is outstanding.
#[derive(Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ExportPrompt {
    Replace {
        opened: Revision,
        destination: PathBuf,
    },
    Review {
        opened: Revision,
        destination: PathBuf,
        revision: Revision,
        findings: Vec<Finding>,
    },
}

#[derive(Deserialize, Type)]
pub struct ExportConfirmation {
    opened: Revision,
    destination: PathBuf,
    reviewed: Option<Revision>,
}

impl ExportConfirmation {
    fn validate(&self, opened: &Revision) -> anyhow::Result<()> {
        ensure!(
            &self.opened == opened,
            "the open project changed; export again"
        );
        Ok(())
    }
}

// Notes remain visible in the panel, but never require export confirmation.
fn export_warnings(mut findings: Vec<Finding>) -> Vec<Finding> {
    findings.retain(|finding| finding.severity == PreflightSeverity::Warning);
    findings
}

/// Pick the destination once. Confirm replacement independently of the
/// findings, which can change while either dialog is up.
#[tauri::command]
#[specta::specta]
pub async fn export(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    pages: Option<Vec<PageId>>,
    format: ExportFormat,
    confirmation: Option<ExportConfirmation>,
) -> Result<Option<ExportPrompt>> {
    let (name, opened, tools) = {
        let project = app.project.lock();
        let project = project.as_ref().context("no project is open")?;
        if let Some(confirmation) = &confirmation {
            confirmation.validate(&project.opened)?;
        }
        (
            project.name.clone(),
            project.opened.clone(),
            app.tools(project),
        )
    };
    let (destination, reviewed) = match confirmation {
        Some(c) => (Some(c.destination), c.reviewed),
        None => (None, None),
    };
    let dialog = rfd::AsyncFileDialog::new().set_parent(&window);
    // Given back once the user agreed to export into it.
    let agreed = destination.is_some();
    let picked = match format.extension() {
        _ if agreed => None,
        None => dialog.pick_folder().await,
        Some(e) => {
            // Both cases on Linux, as import's Pages filter.
            let pattern = match cfg!(target_os = "linux") {
                true => String::from_iter(e.chars().map(|c| format!("[{c}{}]", c.to_uppercase()))),
                false => e.to_owned(),
            };
            dialog
                .set_file_name(format!("{name}.{e}"))
                .add_filter(e.to_uppercase(), &[pattern])
                .save_file()
                .await
        }
    };
    let Some(destination) = destination.or(picked.map(|picked| picked.path().to_owned())) else {
        return Ok(None);
    };
    // A folder already holding files of the kind the export writes is asked
    // about first.
    let kind = match &format {
        ExportFormat::Images(format) => Some(format.extension()),
        ExportFormat::Psd(_) => Some("psd"),
        ExportFormat::Cbz(_) | ExportFormat::Pdf => None,
    };
    if let Some(kind) = kind
        && !agreed
        && fs_err::read_dir(&destination)?.flatten().any(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|its| its.eq_ignore_ascii_case(kind))
        })
    {
        return Ok(Some(ExportPrompt::Replace {
            opened,
            destination,
        }));
    }
    // What's being typed is exported too.
    app.screen.finish_typing(Arc::clone(&app)).await;
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let (revision, findings) = tools.check_texts(pages.as_deref())?;
        let findings = export_warnings(findings);
        ensure!(
            Arc::ptr_eq(tools.session(), &app.session()?),
            "the open project changed"
        );
        if !findings.is_empty() && reviewed.as_ref() != Some(&revision) {
            return Ok(Some(ExportPrompt::Review {
                opened,
                destination,
                revision,
                findings,
            }));
        }
        write(
            tools.session(),
            tools.renderer(),
            pages.as_deref(),
            format,
            &destination,
            &revision,
        )?;
        Ok(None)
    })
    .await??)
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExportArgs {
    /// Where the pages go on this machine, as an absolute path: the folder
    /// images or PSDs are written into, made if it isn't there, or the
    /// `.cbz` or `.pdf` file itself.
    destination: PathBuf,
    /// The pages to export, which go out in the project's order whatever
    /// theirs; every page when left out.
    pages: Option<Vec<PageId>>,
    /// What the pages go out as.
    format: ExportFormat,
    /// Only after the user explicitly accepts the warnings for this revision.
    reviewed: Option<Revision>,
}

/// The agent's `export`: the menu's, to where it's told.
pub(crate) struct Export;

impl Tool for Export {
    const NAME: &'static str = "export";
    type Args = ExportArgs;
    type Output = Vec<String>;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "Write the project's pages, or some of them, to files on this machine as the editor's \
         export does: PNG, JPEG, WebP, AVIF, JPEG XL, or layered PSD files in a folder, each \
         named after the file its page came from, or by its number in the project when none \
         did, or one CBZ or PDF. Replaces the files already there. Answers the names of the files \
         written."
            .to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<ExportArgs>()
    }

    async fn call(
        &self,
        context: &mut ToolContext,
        args: ExportArgs,
    ) -> std::result::Result<Vec<String>, Self::Error> {
        let tools = koharu_agent::project(context)?;
        let ExportArgs {
            destination,
            pages,
            format,
            reviewed,
        } = args;
        // On a blocking thread, an export already writing finishes even when
        // the call is dropped.
        tokio::task::spawn_blocking(move || {
            if !destination.is_absolute() {
                return Err(failed("the destination isn't an absolute path"));
            }
            // So a model's CBZ or PDF replaces no file of another kind.
            if let Some(extension) = format.extension()
                && !destination
                    .extension()
                    .is_some_and(|its| its.eq_ignore_ascii_case(extension))
            {
                return Err(failed(format!("the destination isn't a .{extension} file")));
            }
            let all = || tools.session().lock().project().pages().count();
            if pages.as_ref().map_or_else(all, Vec::len) == 0 {
                return Err(failed("there are no pages to export"));
            }
            let (revision, report) = tools.check_texts(pages.as_deref()).map_err(failed)?;
            let warnings = export_warnings(report);
            if !warnings.is_empty() && reviewed.as_ref() != Some(&revision) {
                return Err(failed(format!("{} preflight warnings. Nothing written. Review with preflight and ask the user before retrying with reviewed={}", warnings.len(), serde_json::to_string(&revision).map_err(failed)?)));
            }
            write(
                tools.session(),
                tools.renderer(),
                pages.as_deref(),
                format,
                &destination,
                &revision,
            )
            .map_err(|error| failed(format!("{error:#}")))
        })
        .await
        .map_err(failed)?
    }
}

/// Held by the export that's writing. Another is refused, not kept waiting,
/// so two never write the same file, and none starts after its caller left.
static EXPORTING: Mutex<()> = Mutex::new(());

/// Keep the previous archive or document until every page has succeeded.
fn publish(
    destination: &Path,
    encode: impl FnOnce(&mut std::fs::File) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let mut temporary =
        tempfile::NamedTempFile::new_in(destination.parent().context("missing export folder")?)?;
    encode(temporary.as_file_mut())?;
    temporary
        .persist(destination)
        .with_context(|| format!("could not save {}", destination.display()))?;
    Ok(())
}

/// Writes the project's pages to `destination`, a folder for images and PSDs,
/// made if it isn't there, or the file itself for a CBZ or a PDF: `pages`
/// alone, or every page when it's `None`, in the project's order. A page the
/// project doesn't have fails it before anything is written, and so does
/// another export still writing. Answers the names of the files written.
fn write(
    session: &Mutex<Session>,
    renderer: &Renderer,
    pages: Option<&[PageId]>,
    format: ExportFormat,
    destination: &Path,
    checked: &Revision,
) -> anyhow::Result<Vec<String>> {
    // Rendering takes the session one page at a time. Never include a
    // later edit that wasn't part of the accepted report.
    let read = || -> anyhow::Result<_> {
        let session = session.lock();
        ensure!(
            &session.revision() == checked,
            "the project changed after preflight; export again"
        );
        Ok(session)
    };
    let project = read()?.project();
    for page in pages.into_iter().flatten() {
        project.page(*page)?;
    }
    let order: Vec<PageId> = project.pages().map(|page| page.id).collect();
    let _exporting = EXPORTING
        .try_lock()
        .context("another export is still writing")?;
    let digits = order.len().to_string().len().max(3);
    // A page keeps its number in the project whichever pages go with it, so
    // one exported again replaces its own file.
    let pages = order
        .iter()
        .enumerate()
        .filter(|(_, page)| pages.is_none_or(|pages| pages.contains(page)))
        .map(|(index, &page)| (format!("{:0digits$}", index + 1), page));
    let passing = renderer.passing();
    let draw = |page| -> anyhow::Result<RgbaImage> {
        let frame = passing.render(&*read()?, page)?;
        Ok(frame.rasterize()?.image)
    };
    let join = |run: &Run| -> anyhow::Result<RgbaImage> {
        if let [page] = run.pages[..] {
            return draw(page);
        }
        let mut strip = RgbaImage::new(run.width, run.height);
        let mut top = 0;
        for &page in &run.pages {
            let image = draw(page)?;
            imageops::replace(&mut strip, &image, 0, top);
            top += i64::from(image.height());
        }
        Ok(strip)
    };
    if format.extension().is_none() {
        fs_err::create_dir_all(destination)?;
    }
    let mut written = Vec::new();
    // The files before a page that fails stay in the folder, so the failure
    // names them.
    let mut file = |name: String, bytes: anyhow::Result<Vec<u8>>| {
        bytes
            .and_then(|bytes| Ok(fs_err::write(destination.join(&name), bytes)?))
            .with_context(|| format!("wrote {written:?}, then failed on {name}"))?;
        written.push(name);
        anyhow::Ok(())
    };
    match format {
        // Drawing takes the session, so runs are drawn in order, a batch at a
        // time, and each batch is encoded across rayon, as PDF import renders
        // its pages.
        ExportFormat::Images(format) => {
            let runs = runs(&project, pages, format)?;
            let mut taken = HashSet::new();
            for batch in runs.chunks(rayon::current_num_threads()) {
                let drawn: Vec<_> = batch.iter().map(&join).collect();
                let encoded: Vec<_> = (drawn.into_par_iter())
                    .map(|image| image.and_then(|image| format.encode(image)))
                    .collect();
                for (run, image) in batch.iter().zip(encoded) {
                    let name = project.page(run.pages[0])?.name.as_deref();
                    file(
                        page_file(&run.number, name, format.extension(), &mut taken),
                        image,
                    )?;
                }
            }
        }
        ExportFormat::Psd(labels) => {
            let mut taken = HashSet::new();
            for (number, page) in pages {
                let name = project.page(page)?.name.as_deref();
                let psd = koharu_psd::export(&*read()?, renderer, page, &labels);
                file(
                    page_file(&number, name, "psd", &mut taken),
                    psd.map_err(Into::into),
                )?;
            }
        }
        ExportFormat::Cbz(format) => {
            let runs = runs(&project, pages, format)?;
            publish(destination, |file| {
                let mut archive = ::zip::ZipWriter::new(file);
                // Already-compressed images gain nothing from deflate.
                let options = ::zip::write::SimpleFileOptions::default()
                    .compression_method(::zip::CompressionMethod::Stored);
                for batch in runs.chunks(rayon::current_num_threads()) {
                    let drawn: Vec<_> = batch.iter().map(&join).collect();
                    let encoded: Vec<_> = (drawn.into_par_iter())
                        .map(|image| image.and_then(|image| format.encode(image)))
                        .collect();
                    for (run, image) in batch.iter().zip(encoded) {
                        archive.start_file(
                            format!("{}.{}", run.number, format.extension()),
                            options,
                        )?;
                        archive.write_all(&image?)?;
                    }
                }
                archive.finish()?;
                Ok(())
            })?;
            written.extend(file_name(destination));
        }
        ExportFormat::Pdf => {
            let mut document = Document::new();
            for (_, page) in pages {
                let image = draw(page)?;
                let (width, height) = image.dimensions();
                // Import's own scale, so a page read back keeps its pixels.
                let size = Size::from_wh(width as f32 / PDF_SCALE, height as f32 / PDF_SCALE)
                    .context("a page has no pixels")?;
                document
                    .start_page_with(PageSettings::new(size))
                    .surface()
                    .draw_image(Image::from_rgba8(image.into_raw(), width, height), size);
            }
            let bytes = document.finish()?;
            publish(destination, |file| Ok(file.write_all(&bytes)?))?;
            written.extend(file_name(destination));
        }
    }
    Ok(written)
}

/// Pages that go out as one image: a page, or a run of the pages a long strip
/// was cut into, each showing the part of it right under the last's, joined
/// as Clip Studio Paint's Export webtoon writes a long canvas whole. It takes
/// its first page's number, so exporting it again replaces its own file.
struct Run {
    number: String,
    pages: Vec<PageId>,
    width: u32,
    height: u32,
}

/// `pages`, numbered, as the images they go out as in `format`; fails before
/// any is drawn when one is larger than it holds.
fn runs(
    project: &Project,
    pages: impl IntoIterator<Item = (String, PageId)>,
    format: ImageFormat,
) -> anyhow::Result<Vec<Run>> {
    let mut runs: Vec<Run> = Vec::new();
    let mut last = None;
    for (number, id) in pages {
        let page = project.page(id)?;
        match runs.last_mut() {
            Some(run) if continues(last, page.background) => {
                run.pages.push(id);
                run.height += page.size.height;
            }
            _ => runs.push(Run {
                number,
                pages: vec![id],
                width: page.size.width,
                height: page.size.height,
            }),
        }
        last = page.background;
    }
    for run in &runs {
        format.check(run.width, run.height)?;
    }
    Ok(runs)
}

/// Whether a page with background `next` shows the part of a strip right
/// under one with `previous`.
fn continues(previous: Option<Background>, next: Option<Background>) -> bool {
    let (Some(previous), Some(next)) = (previous, next) else {
        return false;
    };
    let (Some(above), Some(below)) = (previous.region, next.region) else {
        return false;
    };
    previous.file == next.file
        && above.x == below.x
        && above.width == below.width
        && i64::from(above.y) + i64::from(above.height) == i64::from(below.y)
}

/// The name of the file at `path`.
fn file_name(path: &Path) -> Option<String> {
    Some(path.file_name()?.to_string_lossy().into_owned())
}

/// A page's file in a folder, as Lightroom and Photoshop's Image Processor
/// keep a photo's file name: the page's `name`, cleared of what a file name
/// can't hold, or its `number` when it has none, with `-1`, `-2`… on one an
/// earlier file of the export, in `taken`, took.
fn page_file(
    number: &str,
    name: Option<&str>,
    extension: &str,
    taken: &mut HashSet<String>,
) -> String {
    let name = name.map(sanitize_filename::sanitize);
    let mut stem = name
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| number.to_owned());
    // A name holds 255 bytes on Linux and macOS, and 255 UTF-16 units on
    // Windows, which never outnumber its bytes; this leaves room for the
    // suffix and the extension.
    stem.truncate(stem.floor_char_boundary(255 - 8 - extension.len()));
    let mut file = format!("{stem}.{extension}");
    let mut copy = 0;
    // Lowercased, as Windows and macOS compare names.
    while !taken.insert(file.to_lowercase()) {
        copy += 1;
        file = format!("{stem}-{copy}.{extension}");
    }
    file
}

#[test]
fn a_change_after_preflight_stops_export_before_writing() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut session = Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())?;
    let reviewed = session.revision();
    session.apply(koharu_scene::Edit {
        label: "add page".into(),
        ops: serde_json::from_value(serde_json::json!([
            {"op":"add_page", "index":0, "size":{"width":64,"height":64}}
        ]))?,
    })?;
    let destination = dir.path().join("images");
    let session = Mutex::new(session);
    let renderer = Renderer::new();
    let export = |revision| {
        write(
            &session,
            &renderer,
            None,
            ExportFormat::Images(ImageFormat::Png),
            &destination,
            revision,
        )
    };
    assert!(export(&reviewed).is_err());
    assert!(!destination.exists());
    let revision = session.lock().revision();
    let files = export(&revision)?;
    assert_eq!(files.len(), 1);
    assert_eq!(
        image::image_dimensions(destination.join(&files[0]))?,
        (64, 64)
    );
    // Exercise both single-file formats under the same export lock test.
    let cbz = dir.path().join("book.cbz");
    fs_err::write(&cbz, b"previous archive")?;
    write(
        &session,
        &renderer,
        None,
        ExportFormat::Cbz(ImageFormat::Png),
        &cbz,
        &revision,
    )?;
    let mut archive = ::zip::ZipArchive::new(std::fs::File::open(cbz)?)?;
    assert_eq!(archive.len(), 1);
    assert_eq!(archive.by_index(0)?.name()?, "001.png");
    let pdf = dir.path().join("book.pdf");
    write(
        &session,
        &renderer,
        None,
        ExportFormat::Pdf,
        &pdf,
        &revision,
    )?;
    assert!(fs_err::read(pdf)?.starts_with(b"%PDF-"));
    Ok(())
}

#[test]
fn notes_alone_do_not_prompt_before_export() -> anyhow::Result<()> {
    use koharu_renderer::PreflightIssue;
    let dir = tempfile::tempdir()?;
    let mut session = Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())?;
    let change = session.apply(koharu_scene::Edit {
        label: "add texts".into(),
        ops: serde_json::from_value(serde_json::json!([
            {"op":"add_page", "id":"$page", "index":0, "size":{"width":64,"height":64}},
            {"op":"add_layer", "page":"$page", "id":"$mark", "index":0,
             "layer":{"kind":"block", "source":{"content":"..."}}},
            {"op":"set_attribute", "layer":"$mark", "namespace":"koharu", "key":"unchanged", "value":true},
            {"op":"add_layer", "page":"$page", "index":1,
             "layer":{"kind":"block", "source":{"content":"Hello"}}}
        ]))?,
    })?;
    let report = Renderer::new().preflight(&session.project(), change.pages.added[0])?;
    assert_eq!(report.len(), 2);
    assert!(export_warnings(vec![report[0]]).is_empty());
    let warnings = export_warnings(report);
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0].issue, PreflightIssue::MissingTranslation);
    Ok(())
}

#[test]
fn a_confirmation_expires_even_when_reopening_the_same_file() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("project.khr");
    let session = Session::create(&path, koharu_scene::Meta::default())?;
    let mut confirmation = ExportConfirmation {
        opened: session.revision(),
        destination: dir.path().join("book.cbz"),
        reviewed: None,
    };
    confirmation.validate(&session.revision())?;
    drop(session);
    let reopened = Session::open(path, koharu_scene::Meta::default())?;
    assert!(confirmation.validate(&reopened.revision()).is_err());
    confirmation.reviewed = Some(confirmation.opened.clone());
    assert!(confirmation.validate(&reopened.revision()).is_err());
    Ok(())
}

#[test]
fn an_interrupted_archive_keeps_the_previous_file() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let destination = dir.path().join("book.cbz");
    fs_err::write(&destination, b"original")?;
    let result = publish(&destination, |file| {
        file.write_all(b"partial")?;
        anyhow::bail!("a later page failed")
    });
    assert!(result.is_err());
    assert_eq!(fs_err::read(&destination)?, b"original");
    assert_eq!(fs_err::read_dir(dir.path())?.count(), 1);
    publish(&destination, |file| Ok(file.write_all(b"complete")?))?;
    assert_eq!(fs_err::read(&destination)?, b"complete");
    Ok(())
}

#[tokio::test]
async fn the_agent_cannot_skip_preflight_on_a_changed_page() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut session = Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())?;
    let old = session.revision();
    let pages = session.apply(koharu_scene::Edit {
        label: "add pages".into(),
        ops: serde_json::from_value(serde_json::json!([
            {"op":"add_page", "id":"$p", "index":0, "size":{"width":64,"height":64}},
            {"op":"add_layer", "page":"$p", "index":0,"layer":{"kind":"block", "source":{"content":"Hello"}}},
            {"op":"add_page", "index":1, "size":{"width":64,"height":64}}
        ]))?,
    })?.pages.added;
    let tools = koharu_agent::Tools::new(
        Arc::new(Mutex::new(session)),
        koharu_pipeline::Pipeline::new(Default::default()),
        Renderer::new(),
        Arc::default(),
    );
    let destination = dir.path().join("book.cbz");
    let mut cx = tools.tool_context();
    let args = |reviewed| ExportArgs {
        destination: destination.clone(),
        pages: None,
        format: ExportFormat::Cbz(ImageFormat::Png),
        reviewed,
    };
    for reviewed in [None, Some(old)] {
        let error = Export.call(&mut cx, args(reviewed)).await.unwrap_err();
        assert!(error.to_string().contains("1 preflight"), "{error}");
        assert!(!destination.exists());
    }
    let (revision, clean) = tools.check_texts(Some(&pages[1..]))?;
    assert!(clean.is_empty());
    assert_eq!(tools.session().lock().revision(), revision);
    Ok(())
}
