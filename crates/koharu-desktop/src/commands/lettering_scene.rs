//! Read source glyph coverage and build an undoable external-lettering scene edit.
use super::external_lettering::{Area, Patch, recover, white_export};
use image::{DynamicImage, GrayImage, ImageFormat, RgbImage, RgbaImage};
use koharu_scene::{
    Content, Edit, Group, Hash, Image, NewLayer, Op, PageId, Ref, Session, Transform,
};
use std::{
    error::Error,
    fs::OpenOptions,
    io::{BufWriter, Cursor},
    path::Path,
};
pub(super) type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

pub(super) const NAME: &str = "External lettering (round trip)";
const MAX_PIXELS: u64 = 16_777_216;

pub(super) fn encoded(image: impl Into<DynamicImage>) -> Result<Vec<u8>> {
    let mut data = Cursor::new(Vec::new());
    image.into().write_to(&mut data, ImageFormat::Png)?;
    Ok(data.into_inner())
}

pub(super) fn limit(width: u32, height: u32) -> Result<()> {
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err("unsupported page dimensions".into());
    }
    Ok(())
}

pub(super) fn open_picture(path: &Path) -> Result<DynamicImage> {
    let reader = image::ImageReader::open(path)?.with_guessed_format()?;
    let (w, h) = reader.into_dimensions()?;
    limit(w, h)?;
    let mut reader = image::ImageReader::open(path)?.with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(w);
    limits.max_image_height = Some(h);
    limits.max_alloc = Some(MAX_PIXELS * 12);
    reader.limits(limits);
    let picture = reader.decode()?;
    if picture.width() != w || picture.height() != h {
        return Err("image changed while reading".into());
    }
    Ok(picture)
}

pub(super) fn white_rgb(picture: DynamicImage) -> RgbImage {
    let mut rgb = RgbImage::from_pixel(picture.width(), picture.height(), image::Rgb([255; 3]));
    for (dest, src) in rgb.pixels_mut().zip(picture.into_rgba8().pixels()) {
        let alpha = u16::from(src[3]);
        dest.0 = [src[0], src[1], src[2]]
            .map(|v| 255 - (((255 - u16::from(v)) * alpha + 127) / 255) as u8);
    }
    rgb
}

fn gather_masks(session: &Session, id: PageId) -> Result<(GrayImage, Vec<Area>)> {
    let project = session.project();
    let page = project.page(id)?;
    let (w, h) = (page.size.width, page.size.height);
    limit(w, h)?;
    let mut union = GrayImage::new(w, h);
    let mut seeds = Vec::new();
    for layer in project.layers_of(id)? {
        let Content::Block(block) = &layer.content else {
            continue;
        };
        let tiles = session.tiles(block.mask.id, None)?;
        let Some((crop, ink)) = tiles.coverage(w, h) else {
            continue;
        };
        for (x, y, pixel) in ink.enumerate_pixels() {
            if pixel[0] != 0 {
                union.put_pixel(crop.x as u32 + x, crop.y as u32 + y, *pixel);
            }
        }
        seeds.push(Area {
            x: crop.x as u32,
            y: crop.y as u32,
            width: crop.width,
            height: crop.height,
        });
    }
    if seeds.is_empty() {
        return Err("no source glyph masks; detect the page in Koharu first".into());
    }
    Ok((union, seeds))
}

pub(super) fn export(session: &Session, id: PageId) -> Result<RgbImage> {
    let project = session.project();
    let page = project.page(id)?;
    let bg = page.background.ok_or("page has no source image")?;
    let (mask, _) = gather_masks(session, id)?;
    let bytes = session.file(&bg.file)?;
    let rgb = white_rgb(bg.crop(&image::load_from_memory(&bytes)?));
    let source: Vec<_> = rgb.pixels().map(|p| p.0).collect();
    let out = white_export(rgb.width(), rgb.height(), &source, mask.as_raw())
        .map_err(|why| format!("could not export glyph coverage: {why:?}"))?;
    RgbImage::from_raw(
        rgb.width(),
        rgb.height(),
        out.into_iter().flatten().collect(),
    )
    .ok_or_else(|| "invalid exported data".into())
}

pub(super) fn align_return(
    image: DynamicImage,
    width: u32,
    height: u32,
) -> Result<(DynamicImage, bool)> {
    limit(width, height)?;
    limit(image.width(), image.height())?;
    if image.width() == width && image.height() == height {
        return Ok((image, false));
    }
    // A similar aspect ratio permits only a full-canvas resize; it is not page registration.
    let a = f64::from(image.width()) * f64::from(height);
    let b = f64::from(image.height()) * f64::from(width);
    if (a - b).abs() / a.max(b) >= 0.005 {
        return Err("the returned image has a different aspect ratio".into());
    }
    let scaled = image::imageops::resize(
        &white_rgb(image),
        width,
        height,
        image::imageops::FilterType::Lanczos3,
    );
    Ok((DynamicImage::ImageRgb8(scaled), true))
}

pub(super) fn compose_preview(mut base: RgbaImage, patches: &[Patch]) -> Result<RgbaImage> {
    for patch in patches {
        let b = patch.bounds;
        let rgba = RgbaImage::from_raw(
            b.width,
            b.height,
            patch.rgba.iter().flatten().copied().collect(),
        )
        .ok_or("invalid lettering buffer")?;
        image::imageops::overlay(&mut base, &rgba, i64::from(b.x), i64::from(b.y));
    }
    Ok(base)
}

pub(super) fn recover_page(
    session: &Session,
    id: PageId,
    returned: DynamicImage,
) -> Result<(Vec<Patch>, usize)> {
    let project = session.project();
    let page = project.page(id)?;
    let (w, h) = (page.size.width, page.size.height);
    if (returned.width(), returned.height()) != (w, h) {
        return Err("translated page must already be aligned and have the same dimensions".into());
    }
    let (_, seeds) = gather_masks(session, id)?;
    let pixels: Vec<_> = white_rgb(returned).pixels().map(|p| p.0).collect();
    let patches = recover(w, h, &pixels, &seeds)
        .map_err(|why| format!("could not attribute lettering: {why:?}"))?;
    Ok((patches, seeds.len()))
}

pub(super) fn missed_regions(patches: &[Patch], n: usize) -> Vec<usize> {
    let mut found = vec![false; n];
    for patch in patches {
        found[patch.seed] = true;
    }
    found
        .iter()
        .enumerate()
        .filter_map(|(i, &found)| (!found).then_some(i + 1))
        .collect()
}

pub(super) fn print_coverage(patches: &[Patch], n: usize) {
    eprintln!("Lettering regions: {}/{n}.", patches.len());
    let missing = missed_regions(patches, n);
    if !missing.is_empty() {
        eprintln!(
            "Missing regions {missing:?}; verify the match and inspect the preview. Dimensions alone do not identify the page."
        );
    }
}

pub(super) fn layer(name: String, content: Content) -> Box<NewLayer> {
    Box::new(NewLayer {
        name,
        visible: true,
        locked: false,
        opacity: Default::default(),
        blend: None,
        attributes: Default::default(),
        content,
    })
}

pub(super) fn import_edit(session: &Session, id: PageId, patches: Vec<Patch>) -> Result<Edit> {
    let project = session.project();
    let page = project.page(id)?;
    if page.layers.iter().any(|l| l.name == NAME) {
        return Err(
            "a round-trip group already exists; remove or rename it before importing again".into(),
        );
    }
    let group = Ref::try_from("$round-trip".to_owned())?;
    let mut ops = vec![Op::AddLayer {
        id: Some(group.clone()),
        page: id.into(),
        parent: None,
        index: page.layers.len(),
        layer: layer(NAME.to_owned(), Content::Group(Group::default())),
    }];
    for (index, patch) in patches.into_iter().enumerate() {
        let b = patch.bounds;
        let pixels = RgbaImage::from_raw(
            b.width,
            b.height,
            patch.rgba.into_iter().flatten().collect(),
        )
        .ok_or("invalid lettering buffer")?;
        let bytes = encoded(pixels)?;
        let file = Hash::of(&bytes);
        ops.push(Op::AddFile { bytes });
        ops.push(Op::AddLayer {
            id: None,
            page: id.into(),
            parent: Some(group.clone()),
            index,
            layer: layer(
                format!("Lettering {}", patch.seed + 1),
                Content::Image(Image {
                    file,
                    transform: Transform([[1.0, 0.0, b.x as f64], [0.0, 1.0, b.y as f64]]),
                }),
            ),
        });
    }
    Ok(Edit {
        label: NAME.to_owned(),
        ops,
    })
}

pub(super) fn save_new(path: &Path, image: impl Into<DynamicImage>) -> Result<()> {
    let file = OpenOptions::new().write(true).create_new(true).open(path)?;
    image
        .into()
        .write_to(&mut BufWriter::new(file), ImageFormat::Png)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_same_aspect_return_is_resized() -> Result<()> {
        let image = || DynamicImage::new_rgb8(1438, 2047);
        let (scaled, resized) = align_return(image(), 1512, 2150)?;
        assert!(resized);
        assert_eq!((scaled.width(), scaled.height()), (1512, 2150));
        assert!(!align_return(image(), 1438, 2047)?.1);
        assert!(align_return(image(), 1512, 2000).is_err());
        Ok(())
    }
}
