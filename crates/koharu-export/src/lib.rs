//! Export: every page, or some of them, as PNG, JPEG, WebP, or PSD files in a
//! folder, as a CBZ of images, or as a PDF.

use std::{io::Write as _, path::Path};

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
use koharu_psd::Labels;
use koharu_renderer::Renderer;
use koharu_scene::{PageId, Session};
use krilla::{Document, geom::Size, image::Image, page::PageSettings};
use parking_lot::Mutex;
use schemars::JsonSchema;
use serde::Deserialize;
use specta::Type;

/// PDF points to pixels at 300 DPI, which keeps fine lettering and line art.
/// Import renders a PDF at it, so a page read back keeps its pixels.
pub const PDF_SCALE: f32 = 300.0 / 72.0;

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
    pub fn extension(&self) -> Option<&'static str> {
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
                // libwebp's `WEBP_MAX_DIMENSION`.
                ensure!(
                    width.max(height) <= 16383,
                    "a WebP image is at most 16383 pixels a side, and the page is {width}×{height}"
                );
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

/// Held by the export that's writing. Another is refused, not kept waiting,
/// so two never write the same file, and none starts after its caller left.
static EXPORTING: Mutex<()> = Mutex::new(());

/// Writes the project's pages to `destination`, a folder for images and PSDs,
/// made if it isn't there, or the file itself for a CBZ or a PDF: `pages`
/// alone, or every page when it's `None`, in the project's order. A page the
/// project doesn't have fails it before anything is written, and so does
/// another export still writing. Answers the names of the files written. Each
/// page is rendered in turn, so call it off the UI thread.
pub fn export(
    session: &Mutex<Session>,
    renderer: &Renderer,
    pages: Option<&[PageId]>,
    format: ExportFormat,
    destination: &Path,
) -> anyhow::Result<Vec<String>> {
    let order: Vec<PageId> = {
        let session = session.lock();
        let project = session.project();
        for page in pages.into_iter().flatten() {
            project.page(*page)?;
        }
        project.pages().map(|page| page.id).collect()
    };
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
    let draw = |page| -> anyhow::Result<RgbaImage> {
        let frame = renderer.render(&session.lock(), page)?;
        Ok(frame.rasterize()?.image)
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
        ExportFormat::Images(format) => {
            for (number, page) in pages {
                let image = draw(page).and_then(|image| format.encode(image));
                file(format!("{number}.{}", format.extension()), image)?;
            }
        }
        ExportFormat::Psd(labels) => {
            for (number, page) in pages {
                let psd = koharu_psd::export(&session.lock(), renderer, page, &labels);
                file(format!("{number}.psd"), psd.map_err(Into::into))?;
            }
        }
        ExportFormat::Cbz(format) => {
            let mut archive = zip::ZipWriter::new(File::create(destination)?);
            // Already-compressed images gain nothing from deflate.
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            for (number, page) in pages {
                archive.start_file(format!("{number}.{}", format.extension()), options)?;
                archive.write_all(&format.encode(draw(page)?)?)?;
            }
            archive.finish()?;
            written.extend(name(destination));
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
            written.extend(name(destination));
        }
    }
    Ok(written)
}

/// The name of the file at `path`.
fn name(path: &Path) -> Option<String> {
    Some(path.file_name()?.to_string_lossy().into_owned())
}
