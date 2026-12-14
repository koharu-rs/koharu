//! Pages from files: images, ZIP, CBZ, RAR, and CBR archives of them, and PDFs
//! rendered with hayro, in name order; and from the clipboard's image. Each
//! becomes a file of the project and a page made from it, except that a long
//! strip, a webtoon's episode in one image, is cut into pages at its gutters,
//! each showing a region of the one file. The agent's `import` tool adds
//! files and folders as dropping them does.

use std::{
    cell::RefCell,
    io::{self, Read as _, Write},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, LazyLock},
};

use anyhow::{Context as _, bail};
use fs_err::File;
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use hayro::{
    RenderCache, RenderSettings,
    hayro_interpret::{
        BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
        InterpreterCache, InterpreterSettings, SoftMask, TransformExt as _, font::GlyphRun,
        interpret_page,
    },
    hayro_syntax::Pdf,
    kurbo::{Affine, BezPath, Rect},
    render_into,
    vello_cpu::{
        Pixels, Pixmap, RasterizerSettings, RenderContext, Resources, TargetInit,
        color::palette::css::WHITE, peniko::ImageAlphaType,
    },
};
use image::{ExtendedColorType, ImageEncoder as _, ImageFormat, codecs::png::PngEncoder};
use koharu_agent::{failed, schema};
use koharu_scene::{Change, Edit, Hash, Op, PageId};
use rars::ArchiveReader;
use rayon::prelude::*;
use rig_core::tool::{Tool, ToolContext, ToolExecutionError};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use specta::Type;
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::Result;
use crate::{app::App, profile, strip};

/// An image's name, the image as a file of the project, and the regions of
/// it its pages show when it's a long strip.
type Pages = (Option<String>, Vec<u8>, Option<Vec<koharu_scene::Rect>>);

#[derive(Clone, Debug, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ImportSource {
    Files,
    /// Every page file directly in a folder.
    Folder,
    /// Files and folders dropped on the window.
    Paths(Vec<PathBuf>),
    /// The clipboard's image; nothing when it holds none.
    Clipboard,
}

/// The page files the file dialog offers.
const EXTENSIONS: [&str; 11] = [
    "png", "jpg", "jpeg", "webp", "avif", "jxl", "zip", "cbz", "rar", "cbr", "pdf",
];

/// PDF points to pixels at 300 DPI, for a page that isn't a scan, which keeps
/// fine lettering and line art. An A4 page is about 33 MiB of RGBA at this
/// scale; each thread renders one page at a time, so its buffer goes before
/// the thread's next.
pub(super) const PDF_SCALE: f32 = 300.0 / 72.0;

/// The files an OS leaves in a folder it archives, which aren't pages:
/// macOS's resource forks and Finder settings, and Windows's thumbnail cache
/// and folder settings.
static METADATA: LazyLock<GlobSet> = LazyLock::new(|| {
    let mut set = GlobSetBuilder::new();
    for pattern in [
        "**/__MACOSX/**",
        "**/._*",
        "**/.DS_Store",
        "**/Thumbs.db",
        "**/desktop.ini",
    ] {
        set.add(
            GlobBuilder::new(pattern)
                .case_insensitive(true)
                .literal_separator(true)
                .build()
                .expect("the patterns are globs"),
        );
    }
    set.build().expect("the patterns are globs")
});

/// Whether a file or an archive member's name is an image a page can be.
fn raster(name: &Path) -> bool {
    matches!(
        ImageFormat::from_path(name),
        Ok(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Avif)
    )
    // `image` has no format for JPEG XL: its decoder is a hook.
    || name.extension().is_some_and(|e| e.eq_ignore_ascii_case("jxl"))
}

/// An image's name, its file's without the extension, when it has one, and
/// its encoded bytes.
type NamedImage = (Option<String>, Vec<u8>);

/// Reads a page file's pages: their images, encoded, in order.
type Reader = fn(&Path) -> anyhow::Result<Vec<NamedImage>>;

/// An archive's images by member name.
type Members = Vec<(String, Vec<u8>)>;

/// The name a page made from the file at `path` takes.
fn stem(path: &Path) -> Option<String> {
    Some(path.file_stem()?.to_string_lossy().into_owned())
}

/// How a page file's pages are read, or `None` when it holds none.
fn reader(path: &Path) -> Option<Reader> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "zip" | "cbz" => Some(extract_zip),
        "rar" | "cbr" => Some(extract_rar),
        "pdf" => Some(render_pdf),
        _ if raster(path) => Some(|path| Ok(vec![(stem(path), fs_err::read(path)?)])),
        _ => None,
    }
}

/// Adds pages after the project's last: from picked or dropped files and
/// folders, in name order, numbers by value, and an archive's or a PDF's own
/// pages in theirs; or from the clipboard's image. Gives back the first page
/// added, if any.
#[tauri::command]
#[specta::specta]
pub async fn import(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    source: ImportSource,
) -> Result<Option<PageId>> {
    let dialog = rfd::AsyncFileDialog::new().set_parent(&window);
    let picked: Vec<PathBuf> = match source {
        ImportSource::Files => {
            // rfd's `*.jpg` globs are case-sensitive on Linux; GTK makes them `*.[jJ][pP][gG]` too.
            let extensions = EXTENSIONS.map(|e| match cfg!(target_os = "linux") {
                true => String::from_iter(e.chars().map(|c| format!("[{c}{}]", c.to_uppercase()))),
                false => e.to_owned(),
            });
            match dialog.add_filter("Pages", &extensions).pick_files().await {
                Some(files) => files.iter().map(|file| file.path().to_owned()).collect(),
                None => return Ok(None),
            }
        }
        ImportSource::Folder => match dialog.pick_folder().await {
            Some(folder) => vec![folder.path().to_owned()],
            None => return Ok(None),
        },
        ImportSource::Paths(paths) => paths,
        ImportSource::Clipboard => {
            let app = Arc::clone(&app);
            return Ok(tokio::task::spawn_blocking(move || add(&app, pasted()?)).await??);
        }
    };
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || from_paths(&app, picked)).await??)
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ImportArgs {
    /// Files and folders on this machine, as absolute paths.
    paths: Vec<PathBuf>,
}

/// The agent's `import`: files and folders, as dropping them on the window.
pub(crate) struct Import;

impl Tool for Import {
    const NAME: &'static str = "import";
    type Args = ImportArgs;
    type Output = Change;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "Add the pages of files and folders on this machine after the project's last page, as \
         one undo step, as the editor's import does: PNG, JPEG, WebP, AVIF, and JPEG XL images, \
         ZIP, CBZ, RAR, and CBR archives of them, PDFs, and the page files directly in a folder, in name order. \
         A long strip is cut into pages at its gutters. Answers what changed."
            .to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<ImportArgs>()
    }

    async fn call(
        &self,
        context: &mut ToolContext,
        args: ImportArgs,
    ) -> std::result::Result<Change, Self::Error> {
        let tools = koharu_agent::project(context)?;
        // On a blocking thread, an import already reading finishes even when
        // the call is dropped, and it adds its pages whole or not at all.
        tokio::task::spawn_blocking(move || {
            if let Some(path) = args.paths.iter().find(|path| !path.is_absolute()) {
                return Err(failed(format!("{} isn't an absolute path", path.display())));
            }
            let pages = read_paths(args.paths).map_err(|error| failed(format!("{error:#}")))?;
            if pages.is_empty() {
                return Err(failed("there are no pages to import"));
            }
            let mut session = tools.session().lock();
            let start = session.project().pages().count();
            session.apply(adding(start, pages)).map_err(failed)
        })
        .await
        .map_err(failed)?
    }
}

/// Adds the pages of files and folders, as `import` does.
pub(crate) fn from_paths(app: &App, picked: Vec<PathBuf>) -> anyhow::Result<Option<PageId>> {
    add(app, read_paths(picked)?)
}

/// The pages of files and folders, in name order.
fn read_paths(picked: Vec<PathBuf>) -> anyhow::Result<Vec<Pages>> {
    let mut paths = picked
        .into_iter()
        .map(page_files)
        .collect::<io::Result<Vec<_>>>()?
        .concat();
    // Pages copied from a Mac keep a `._` file beside each, which isn't one.
    paths.retain(|path| path.file_name().is_none_or(|name| !METADATA.is_match(name)));
    // By the whole path, so two folders' pages don't interleave.
    alphanumeric_sort::sort_path_slice(&mut paths);
    let pages: Vec<Pages> = paths
        .into_par_iter()
        .map(|path| {
            let read = reader(&path).with_context(|| {
                format!("{} isn't an image, an archive, or a PDF", path.display())
            })?;
            let mut pages = Vec::new();
            for (name, image) in read(&path)? {
                let image = profile::to_srgb(image)?;
                let regions = strip::regions(&image)?;
                pages.push((name, image, regions));
            }
            anyhow::Ok(pages)
        })
        .collect::<anyhow::Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    Ok(pages)
}

/// A file itself, or the page files directly in a folder.
fn page_files(path: PathBuf) -> io::Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![path]);
    }
    Ok(fs_err::read_dir(path)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.is_file() && reader(path).is_some())
        .collect())
}

/// Adds `pages` after the project's last, and gives back the first; nothing
/// when there are none.
fn add(app: &App, pages: Vec<Pages>) -> anyhow::Result<Option<PageId>> {
    if pages.is_empty() {
        return Ok(None);
    }
    let session = app.session()?;
    let start = session.lock().project().pages().count();
    app.edit(adding(start, pages))?;
    let project = session.lock().project();
    Ok(project.pages().nth(start).map(|page| page.id))
}

/// The edit adding each image as a file, and a page of it or of each
/// region of it, from `index` on, as one undo step.
fn adding(mut index: usize, pages: Vec<Pages>) -> Edit {
    let mut ops = Vec::new();
    for (name, bytes, regions) in pages {
        let background = Some(Hash::of(&bytes));
        ops.push(Op::AddFile { bytes });
        let regions = match regions {
            None => vec![None],
            Some(regions) => regions.into_iter().map(Some).collect(),
        };
        for region in regions {
            ops.push(Op::AddPage {
                id: None,
                index,
                size: None,
                background,
                region,
                name: name.clone(),
            });
            index += 1;
        }
    }
    Edit {
        label: "import".to_owned(),
        ops,
    }
}

/// The clipboard's image as PNG, and the regions of it its pages show; none
/// when it holds no image.
fn pasted() -> anyhow::Result<Vec<Pages>> {
    let image = match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_image()) {
        Ok(image) => image,
        Err(arboard::Error::ContentNotAvailable) => return Ok(Vec::new()),
        Err(error) => return Err(error).context("failed to read the clipboard"),
    };
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(
            &image.bytes,
            u32::try_from(image.width)?,
            u32::try_from(image.height)?,
            ExtendedColorType::Rgba8,
        )
        .context("failed to encode the clipboard's image")?;
    let regions = strip::regions(&png)?;
    Ok(vec![(None, png, regions)])
}

/// An archive's images in name order, numbers by value.
fn in_name_order(path: &Path, mut images: Members) -> anyhow::Result<Vec<NamedImage>> {
    if images.is_empty() {
        bail!("{} holds no images", path.display());
    }
    alphanumeric_sort::sort_slice_by_str_key(&mut images, |(name, _)| name);
    Ok(images
        .into_iter()
        // A member's name holds the folders it's in, by either slash.
        .map(|(member, bytes)| {
            let file = member.rsplit(['/', '\\']).next().unwrap_or_default();
            (stem(Path::new(file)), bytes)
        })
        .collect())
}

/// A ZIP or CBZ archive's images.
fn extract_zip(path: &Path) -> anyhow::Result<Vec<NamedImage>> {
    let mut archive = zip::ZipArchive::new(File::open(path)?)
        .with_context(|| format!("failed to read the archive {}", path.display()))?;
    let mut images = Vec::new();
    for index in 0..archive.len() {
        let mut member = archive
            .by_index(index)
            .with_context(|| format!("failed to read member {index} of {}", path.display()))?;
        if member.is_dir() {
            continue;
        }
        let name = member
            .name()
            .with_context(|| format!("failed to read member {index}'s name in {}", path.display()))?
            .into_owned();
        if !raster(Path::new(&name)) || METADATA.is_match(&name) {
            continue;
        }
        let mut bytes = Vec::new();
        member
            .read_to_end(&mut bytes)
            .with_context(|| format!("failed to read {name:?} in {}", path.display()))?;
        images.push((name, bytes));
    }
    in_name_order(path, images)
}

/// Writes into the RAR member opened last, which is the one being extracted:
/// `extract_to` writes each member whole before it opens the next.
struct LastMember(Rc<RefCell<Members>>);

impl Write for LastMember {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.0
            .borrow_mut()
            .last_mut()
            .expect("a member is opened before it's written")
            .1
            .extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A RAR or CBR archive's images.
fn extract_rar(path: &Path) -> anyhow::Result<Vec<NamedImage>> {
    let archive = ArchiveReader::read_path(path)
        .with_context(|| format!("failed to open the archive {}", path.display()))?;
    let images = Rc::new(RefCell::new(Vec::new()));
    archive
        .extract_to(None, |entry| {
            let name = entry.name_lossy();
            let member = Path::new(&name);
            if entry.is_directory || !raster(member) || METADATA.is_match(member) {
                return Ok(Box::new(io::sink()));
            }
            images.borrow_mut().push((name, Vec::new()));
            Ok(Box::new(LastMember(Rc::clone(&images))))
        })
        .with_context(|| format!("failed to extract {}", path.display()))?;
    in_name_order(path, images.take())
}

/// What a page draws, to tell a scan's: the pixels per point of the finest
/// image that covers it, and whether it draws anything else.
struct Scan {
    /// The page's width and height in points.
    size: (f64, f64),
    scale: Option<(f64, f64)>,
    /// A path, visible text, or an image that leaves part of the page bare.
    /// A scan's OCR text is invisible.
    other: bool,
}

impl<'a> Device<'a> for Scan {
    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {
        self.other = true;
    }

    fn push_clip_path(&mut self, _: &ClipPath) {}

    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }

    fn draw_glyph_run(&mut self, _: &GlyphRun<'_, 'a>, _: DrawProps<'a>, mode: &DrawMode) {
        self.other |= !matches!(mode, DrawMode::Invisible);
    }

    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        // The transform is from the image's pixels. Upright or turned a
        // quarter, they run along the page's axes.
        let scale = match props.transform.as_coeffs() {
            [a, 0.0, 0.0, d, _, _] => (1.0 / a.abs(), 1.0 / d.abs()),
            [0.0, b, c, 0.0, _, _] => (1.0 / c.abs(), 1.0 / b.abs()),
            _ => {
                self.other = true;
                return;
            }
        };
        // To within one of its pixels at each edge.
        let (width, height) = (f64::from(image.width()), f64::from(image.height()));
        let bounds = props
            .transform
            .transform_rect_bbox(Rect::new(0.0, 0.0, width, height));
        let covers = bounds.x0 * scale.0 <= 1.0
            && bounds.y0 * scale.1 <= 1.0
            && (self.size.0 - bounds.x1) * scale.0 <= 1.0
            && (self.size.1 - bounds.y1) * scale.1 <= 1.0;
        if !covers {
            self.other = true;
            return;
        }
        self.scale = Some(
            self.scale
                .map_or(scale, |(x, y)| (x.max(scale.0), y.max(scale.1))),
        );
    }

    fn pop_clip(&mut self) {}

    fn pop_transparency_group(&mut self) {}
}

/// A PDF's pages, each rendered with hayro, in parallel. A page that draws
/// nothing but images that cover it, as a scan's does, comes in at its finest
/// image's own pixels, as Acrobat's Export All Images gives it; any other at
/// `PDF_SCALE`. hayro's caches aren't thread-safe, so each thread keeps its
/// own. A page's name is the file's and its number.
fn render_pdf(path: &Path) -> anyhow::Result<Vec<NamedImage>> {
    let pdf = Pdf::new(fs_err::read(path)?)
        .map_err(|error| anyhow::anyhow!("failed to parse {}: {error:?}", path.display()))?;
    let pages = pdf.pages();
    if pages.is_empty() {
        bail!("{} has no pages", path.display());
    }
    let file = stem(path);
    let digits = pages.len().to_string().len().max(3);
    pages
        .par_iter()
        .enumerate()
        .map_init(
            || (RenderCache::new(), InterpreterCache::new()),
            |(cache, scans), (index, page)| {
                let (width, height) = page.render_dimensions();
                let (width, height) = (f64::from(width), f64::from(height));
                let initial = page.initial_transform(true).to_kurbo();
                let mut scan = Scan {
                    size: (width, height),
                    scale: None,
                    other: false,
                };
                interpret_page(
                    page,
                    &mut Context::new(
                        initial,
                        Rect::new(0.0, 0.0, width, height),
                        scans,
                        page.xref(),
                        InterpreterSettings::default(),
                    ),
                    &mut scan,
                );
                let (x_scale, y_scale) = scan
                    .scale
                    .filter(|_| !scan.other)
                    .unwrap_or((f64::from(PDF_SCALE), f64::from(PDF_SCALE)));
                // As `hayro::render`, but rounding the size where it truncates, so
                // a scan's page keeps its last row and column of pixels.
                let mut context = RenderContext::new(
                    (width * x_scale).round().max(1.0) as u16,
                    (height * y_scale).round().max(1.0) as u16,
                );
                render_into(
                    page,
                    cache,
                    &InterpreterSettings::default(),
                    &RenderSettings::default(),
                    &mut context,
                    Affine::scale_non_uniform(x_scale, y_scale) * initial,
                );
                context.flush();
                let mut rendered = Pixmap::new(context.width(), context.height());
                context.render_with(
                    &mut rendered,
                    &mut Resources::default(),
                    RasterizerSettings {
                        target_init: TargetInit::Clear(WHITE),
                        ..Default::default()
                    },
                );
                let (width, height) = (rendered.width().into(), rendered.height().into());
                let (pixels, color) = match rendered.try_take_rgb8(ImageAlphaType::Alpha) {
                    Pixels::Rgb8(pixels) => (pixels, ExtendedColorType::Rgb8),
                    Pixels::Rgba8(pixels) => (pixels, ExtendedColorType::Rgba8),
                };
                let mut png = Vec::new();
                PngEncoder::new(&mut png)
                    .write_image(&pixels, width, height, color)
                    .with_context(|| {
                        format!("failed to encode page {} of {}", index + 1, path.display())
                    })?;
                let name = file
                    .as_ref()
                    .map(|file| format!("{file}-{:0digits$}", index + 1));
                Ok((name, png))
            },
        )
        .collect()
}
