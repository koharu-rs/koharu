//! Export: every page, or some of them, as PNG, JPEG, WebP, or PSD files in a
//! folder, as a CBZ of images, or as a PDF. As images, the pages a long strip
//! was cut into go out as that strip again. The menu picks where they go in a
//! dialog, and the agent's `export` tool is told.

use std::{
    collections::HashSet,
    io::Write as _,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context as _, anyhow, ensure};
use fs_err::File;
use image::{
    DynamicImage, Rgba, RgbaImage,
    codecs::{
        jpeg::JpegEncoder,
        png::{CompressionType, FilterType, PngEncoder},
    },
    imageops,
};
use koharu_agent::{failed, schema};
use koharu_psd::Labels;
use koharu_renderer::Renderer;
use koharu_scene::{Background, PageId, Project, Session};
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

/// `[export]`: how the export command names what it writes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct ExportConfig {
    /// Whether images and PSDs go out named after their pages' source files
    /// instead of numbered.
    pub preserve_source_names: bool,
}

impl koharu_config::Section for ExportConfig {
    const NAME: &'static str = "export";
}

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

/// How a flattened page is written: PNG's without loss, JPEG's and WebP's at
/// a quality from 1 to 100.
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
}

impl ImageFormat {
    fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg { .. } => "jpg",
            Self::Webp { .. } => "webp",
        }
    }

    /// Fails for an image larger than the format holds: JPEG's sides are 16
    /// bits, and libwebp's `WEBP_MAX_DIMENSION` is 16383.
    fn check(self, width: u32, height: u32) -> anyhow::Result<()> {
        let (name, largest) = match self {
            Self::Png => return Ok(()),
            Self::Jpeg { .. } => ("JPEG", 65_535),
            Self::Webp { .. } => ("WebP", 16_383),
        };
        ensure!(
            width.max(height) <= largest,
            "a {name} image is at most {largest} pixels a side, and this one is {width}×{height}"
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

/// Picks where the open project's pages go, and writes them there: `pages`
/// alone, or every page when it's `None`, in the project's order.
#[tauri::command]
#[specta::specta]
pub async fn export(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    pages: Option<Vec<PageId>>,
    format: ExportFormat,
) -> Result<()> {
    let name = app
        .project
        .lock()
        .as_ref()
        .map(|project| project.name.clone())
        .context("no project is open")?;
    let dialog = rfd::AsyncFileDialog::new().set_parent(&window);
    let destination = match format.extension() {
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
    let Some(destination) = destination.map(|picked| picked.path().to_owned()) else {
        return Ok(());
    };
    // What's being typed is exported too.
    app.screen.finish_typing(Arc::clone(&app)).await;
    let app = Arc::clone(&app);
    tokio::task::spawn_blocking(move || {
        let session = app.session()?;
        write(
            &session,
            &app.renderer,
            pages.as_deref(),
            format,
            &destination,
        )
    })
    .await??;
    Ok(())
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
         export does: PNG, JPEG, WebP, or layered PSD files in a folder, each named by its page's \
         number in the project, or one CBZ or PDF. Replaces the files already there. Answers the \
         names of the files written."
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
            write(
                tools.session(),
                tools.renderer(),
                pages.as_deref(),
                format,
                &destination,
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
) -> anyhow::Result<Vec<String>> {
    let project = session.lock().project();
    for page in pages.into_iter().flatten() {
        project.page(*page)?;
    }
    let order: Vec<PageId> = project.pages().map(|page| page.id).collect();
    let _exporting = EXPORTING
        .try_lock()
        .context("another export is still writing")?;
    let digits = order.len().to_string().len().max(3);
    // A page keeps its number in the project whichever pages go with it, so
    // a numbered export replaces its own file; a kept source name never
    // replaces anything.
    let pages = order
        .iter()
        .enumerate()
        .filter(|(_, page)| pages.is_none_or(|pages| pages.contains(page)))
        .map(|(index, &page)| (format!("{:0digits$}", index + 1), page));
    let passing = renderer.passing();
    let draw = |page| -> anyhow::Result<RgbaImage> {
        let frame = passing.render(&session.lock(), page)?;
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
            let mut names = Names::new(destination)?;
            let runs = runs(&project, pages, format)?;
            for batch in runs.chunks(rayon::current_num_threads()) {
                let drawn: Vec<_> = batch.iter().map(&join).collect();
                let encoded: Vec<_> = (drawn.into_par_iter())
                    .map(|image| image.and_then(|image| format.encode(image)))
                    .collect();
                for (run, image) in batch.iter().zip(encoded) {
                    let source = project.page(run.pages[0])?.source.as_deref();
                    file(names.file(&run.number, source, format.extension()), image)?;
                }
            }
        }
        ExportFormat::Psd(labels) => {
            let mut names = Names::new(destination)?;
            for (number, page) in pages {
                let source = project.page(page)?.source.as_deref();
                let name = names.file(&number, source, "psd");
                let psd = koharu_psd::export(&session.lock(), renderer, page, &labels);
                file(name, psd.map_err(Into::into))?;
            }
        }
        ExportFormat::Cbz(format) => {
            let runs = runs(&project, pages, format)?;
            let mut archive = ::zip::ZipWriter::new(File::create(destination)?);
            // Already-compressed images gain nothing from deflate.
            let options = ::zip::write::SimpleFileOptions::default()
                .compression_method(::zip::CompressionMethod::Stored);
            for batch in runs.chunks(rayon::current_num_threads()) {
                let drawn: Vec<_> = batch.iter().map(&join).collect();
                let encoded: Vec<_> = (drawn.into_par_iter())
                    .map(|image| image.and_then(|image| format.encode(image)))
                    .collect();
                for (run, image) in batch.iter().zip(encoded) {
                    archive
                        .start_file(format!("{}.{}", run.number, format.extension()), options)?;
                    archive.write_all(&image?)?;
                }
            }
            archive.finish()?;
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
            fs_err::write(destination, document.finish()?)?;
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

/// What an export's files are called: a page's source name when kept, or its
/// number, with `-1`, `-2`… on a name the folder or an earlier page took.
struct Names {
    /// Whether source names stand in for numbers; numbered files keep
    /// replacing what a previous export of the page wrote.
    keep: bool,
    taken: HashSet<String>,
}

impl Names {
    fn new(directory: &Path) -> anyhow::Result<Self> {
        let keep = koharu_config::get::<ExportConfig>()?.preserve_source_names;
        let mut taken = HashSet::new();
        if keep {
            for entry in fs_err::read_dir(directory)? {
                taken.insert(entry?.file_name().to_string_lossy().to_lowercase());
            }
        }
        Ok(Self { keep, taken })
    }

    /// `number`'s file name, or the page's source name when kept, made
    /// distinct from the folder's files and the pages before it.
    fn file(&mut self, number: &str, source: Option<&str>, extension: &str) -> String {
        let stem = source
            .filter(|_| self.keep)
            .map(sanitize)
            .filter(|stem| !stem.is_empty());
        let stem = stem.unwrap_or_else(|| number.to_owned());
        if !self.keep {
            return format!("{stem}.{extension}");
        }
        let mut copy = 0;
        loop {
            let suffix = match copy {
                0 => String::new(),
                copy => format!("-{copy}"),
            };
            let name = fit(&stem, &suffix, extension);
            if self.taken.insert(name.to_lowercase()) {
                return name;
            }
            copy += 1;
        }
    }
}

/// The most bytes a file name holds on Linux and macOS. Windows holds 255
/// UTF-16 units, which a name of at most 255 bytes never passes.
const NAME: usize = 255;

/// `stem`, `suffix`, and `extension` as one file name: the stem cut to fit a
/// name's length, whole characters only, without a trailing dot or space.
fn fit(stem: &str, suffix: &str, extension: &str) -> String {
    let tail = suffix.len() + 1 + extension.len();
    let mut end = stem.len().min(NAME.saturating_sub(tail));
    while !stem.is_char_boundary(end) {
        end -= 1;
    }
    let stem = stem[..end].trim_end_matches(['.', ' ']);
    format!("{stem}{suffix}.{extension}")
}

/// A source name as a file name on every platform.
fn sanitize(stem: &str) -> String {
    sanitize_filename::sanitize_with_options(
        stem,
        sanitize_filename::Options {
            windows: true,
            truncate: true,
            replacement: "",
        },
    )
}

#[cfg(test)]
mod tests {
    use super::Names;

    fn names(keep: bool, taken: &[&str]) -> Names {
        Names {
            keep,
            taken: taken.iter().map(|name| (*name).to_owned()).collect(),
        }
    }

    #[test]
    fn a_kept_source_name_takes_the_output_extension() {
        assert_eq!(
            names(true, &[]).file("0001", Some("page"), "png"),
            "page.png"
        );
    }

    #[test]
    fn a_kept_name_avoids_the_folders_files_and_the_pages_before_it() {
        let mut names = names(true, &["page.png", "other.png"]);
        assert_eq!(names.file("0001", Some("page"), "png"), "page-1.png");
        assert_eq!(names.file("0002", Some("page"), "png"), "page-2.png");
        assert_eq!(names.file("0003", Some("other"), "png"), "other-1.png");
    }

    /// A PDF's or a chapter's page name holds dots before its number, which
    /// an extension would otherwise take for its own.
    #[test]
    fn a_page_numbered_after_a_dotted_name_keeps_its_number() {
        let mut names = names(true, &[]);
        assert_eq!(
            names.file("0001", Some("Vol.1-001"), "png"),
            "Vol.1-001.png"
        );
        assert_eq!(
            names.file("0002", Some("One Piece Ch.1 – example.com-002"), "png"),
            "One Piece Ch.1 – example.com-002.png"
        );
    }

    #[test]
    fn a_page_without_a_source_name_keeps_its_number() {
        let mut names = names(true, &["0001.png"]);
        assert_eq!(names.file("0001", None, "png"), "0001-1.png");
        assert_eq!(names.file("0002", None, "png"), "0002.png");
    }

    #[test]
    fn a_source_name_with_nothing_left_falls_back_to_the_number() {
        assert_eq!(
            names(true, &[]).file("0001", Some("??:?"), "png"),
            "0001.png"
        );
    }

    #[test]
    fn numbered_exports_replace_their_own_files() {
        let mut names = names(false, &["0001.png"]);
        assert_eq!(names.file("0001", Some("page"), "png"), "0001.png");
    }

    #[test]
    fn a_long_source_name_leaves_room_for_the_extension_and_suffix() {
        let stem = "a".repeat(251);
        let name = names(true, &[]).file("0001", Some(&stem), "webp");
        assert_eq!(name, format!("{}.webp", "a".repeat(250)));

        // The folder holding that name leaves no room for a suffix, which
        // the stem gives up instead.
        let suffixed = names(true, &[name.as_str()]).file("0001", Some(&stem), "webp");
        assert_eq!(suffixed, format!("{}-1.webp", "a".repeat(248)));
    }

    #[test]
    fn a_cut_name_holds_whole_characters_only() {
        let mut names = names(true, &[]);
        let name = names.file("0001", Some(&"字".repeat(100)), "png");
        assert!(name.len() <= 255);
        assert!(name.ends_with(".png"));
    }
}
