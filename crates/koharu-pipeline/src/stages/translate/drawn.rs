//! Translation by an image model, which draws the page's translation rather
//! than writing it. In [`Mode::Page`] it redraws the scan. In
//! [`Mode::Filtered`] it redraws the page's lettering alone, what the blocks'
//! masks cover laid on white, so the art stays here, and its lettering goes
//! over the blocks' clean-ups. Either is a raster on top of the page, in place
//! of the one drawn before.

use std::io::Cursor;

use anyhow::{Result, ensure};
use image::{GrayImage, ImageFormat, Luma, Pixel as _, Rgb, Rgba, RgbaImage, imageops::FilterType};
use indoc::{formatdoc, indoc};
use koharu_scene::{
    Block, Content, Layer, LayerId, Op, Page, PageId, Project, Rect, Ref, Session, locked_inside,
};
use kurbo::Point;
use serde_json::{Value, json};
use tracing::{Instrument as _, info_span};

use super::{Mode, alignment, instructed, name};
use crate::{
    PipelineConfig, Stage,
    stages::{Failed, Member, Stopped, Task, action, inpaint::masked, writable},
};

/// The darkest a drawn sheet's paper comes back, with the noise a JPEG leaves
/// on it.
const PAPER: u8 = 245;

/// What the model draws again: the scan, or a sheet of its letterings.
struct Original {
    png: Vec<u8>,
    size: (u32, u32),
    /// The letterings on the sheet; `None` for the scan.
    letterings: Option<Vec<Lettering>>,
    reference: Option<GrayImage>,
}

/// A block's lettering on the sheet.
struct Lettering {
    block: LayerId,
    bounds: kurbo::Rect,
    /// Its source's, which the sheet has dark whatever it is.
    ink: Rgb<u8>,
}

pub(super) async fn translate(task: &Task, config: &PipelineConfig) -> Result<()> {
    let member = &task.members[0];
    let translator = &config.translator;
    let prompt = prompt(config)?;
    task.started(&[member]);
    let (read, mode) = (member.clone(), translator.mode);
    let original = tokio::task::spawn_blocking(move || {
        let _span = info_span!("read", stage = %Stage::Translate, page = read.index + 1).entered();
        original(&read, mode)
    })
    .await??;
    let Some(Original {
        png,
        size: (width, height),
        letterings,
        reference,
    }) = original
    else {
        return Ok(());
    };
    let drawing = koharu_llm::generate_image(&translator.model, png, &prompt)
        .instrument(info_span!("image", model = translator.model));
    // A vendor refuses a page in more ways than can be told from its other
    // failures, so each is the page's alone.
    let drawn = tokio::select! {
        drawn = drawing => drawn.map_err(Failed)?,
        () = member.cancel.cancelled() => return Err(Stopped.into()),
    };
    let (pixels, blocks) = tokio::task::spawn_blocking(move || {
        let drawn = image::load_from_memory(&drawn).map_err(|error| Failed(error.into()))?;
        if reference.is_some() {
            let ratio = f64::from(drawn.width()) * f64::from(height)
                / (f64::from(drawn.height()) * f64::from(width));
            if !(0.92..=1.08).contains(&ratio) {
                return Err(Failed(anyhow::anyhow!(
                    "the image model changed the page aspect ratio; keep the original framing or use filtered translation"
                )).into());
            }
        }
        let drawn = drawn.resize_exact(width, height, FilterType::Lanczos3);
        let Some(letterings) = letterings else {
            let rgba = drawn.into_rgba8();
            let pixels = if let Some(reference) = reference {
                alignment::align_page(&reference, rgba)
            } else {
                rgba
            };
            return Ok((pixels, Vec::new()));
        };
        let pixels = inked(&drawn.into_luma8(), &letterings);
        let blocks = letterings.into_iter().map(|it| it.block).collect();
        anyhow::Ok((pixels, blocks))
    })
    .await??;
    let page = member.page;
    let name = format!("{} · {}", translator.model, translator.target);
    let parameters = json!({"targetLanguage": translator.target, "mode": translator.mode});
    let made = action("c2pa.translated", &translator.model, Some(parameters));
    member
        .apply(Stage::Translate, move |session| {
            written(&session.project(), page, pixels, &blocks, &name, &made)
        })
        .await
}

/// What the model is asked, with the user's own instructions after it.
fn prompt(config: &PipelineConfig) -> Result<String> {
    let translator = &config.translator;
    let mode = match translator.mode {
        Mode::Filtered => indoc! {"
            The image has the page's lettering alone. Draw the translated lettering alone, dark on pure white, each text centred where it was.
            Leave empty areas empty. Draw no balloons, borders or artwork."}
        .to_owned(),
        _ => formatdoc! {"
            Tell who is speaking from the artwork, and fit the lettering inside each balloon. {effects}
            Keep the artwork, borders, balloons, colours and screentones unchanged.",
            effects = match config.detector.onomatopoeia {
                true => "Translate sound effects too, keeping their emphasis and angle.",
                false => "Leave sound effects as they are.",
            },
        },
    };
    let template = formatdoc! {"
        Translate this manga page into natural {target}. Keep names, tone, emphasis and reading order.
        Typeset each text once, where it was, reflowing its lines to fit.
        {mode}
        Return one image with the same framing. Write none of these instructions on it.",
        target = name(&translator.target)?,
        mode = mode,
    };
    Ok(instructed(template, &translator.instructions))
}

/// What the model draws again for `mode`, or `None` when the page has nothing
/// to translate.
fn original(member: &Member, mode: Mode) -> Result<Option<Original>> {
    let Some((_, scan)) = member.scan()? else {
        return Ok(None);
    };
    let size = (scan.width(), scan.height());
    let mut png = Cursor::new(Vec::new());
    let letterings = match mode {
        Mode::Filtered => {
            let (sheet, letterings) = sheet(member, &scan.to_luma8())?;
            if letterings.is_empty() {
                return Ok(None);
            }
            sheet.write_to(&mut png, ImageFormat::Png)?;
            Some(letterings)
        }
        _ => {
            scan.write_to(&mut png, ImageFormat::Png)?;
            None
        }
    };
    Ok(Some(Original {
        png: png.into_inner(),
        size,
        reference: (mode == Mode::Page).then(|| alignment::thumbnail(&scan.to_luma8())),
        letterings,
    }))
}

/// What the masks of the page's blocks cover of `scan`, dark on a white sheet
/// its size, and the letterings there.
fn sheet(member: &Member, scan: &GrayImage) -> Result<(GrayImage, Vec<Lettering>)> {
    let session = member.session.lock();
    let project = session.project();
    lettering_sheet(&session, scan, member.blocks(&project))
}

fn lettering_sheet(
    session: &Session,
    scan: &GrayImage,
    blocks: Vec<(LayerId, &Block)>,
) -> Result<(GrayImage, Vec<Lettering>)> {
    let (width, height) = scan.dimensions();
    let mut sheet = GrayImage::from_pixel(width, height, Luma([255]));
    let mut letterings = Vec::new();
    for (id, block) in blocks {
        let tiles = session.tiles(block.mask.id, None)?;
        let Some((rect, mask)) = tiles.coverage(width, height) else {
            continue;
        };
        let ink = source_ink(block);
        let light = ink.to_luma().0[0] > 127;
        for (x, y) in masked(rect, &mask) {
            let mut tone = *scan.get_pixel(x, y);
            if light {
                tone.invert();
            }
            sheet.put_pixel(x, y, tone);
        }
        letterings.push(Lettering {
            block: id,
            bounds: rect.into(),
            ink,
        });
    }
    Ok((sheet, letterings))
}

/// The lettering of a drawn `sheet`, as opaque as it's dark, in the ink of the
/// lettering it's nearest, as a translation runs past its original.
fn inked(sheet: &GrayImage, letterings: &[Lettering]) -> RgbaImage {
    RgbaImage::from_fn(sheet.width(), sheet.height(), |x, y| {
        let tone = sheet.get_pixel(x, y).0[0];
        if tone >= PAPER {
            return Rgba([0; 4]);
        }
        let at = Point::new(f64::from(x), f64::from(y));
        let away = |it: &Lettering| {
            let x = at.x.clamp(it.bounds.x0, it.bounds.x1);
            let y = at.y.clamp(it.bounds.y0, it.bounds.y1);
            at.distance_squared(Point::new(x, y))
        };
        let nearest = letterings
            .iter()
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .expect("a sheet has a lettering");
        let [red, green, blue] = nearest.ink.0;
        Rgba([red, green, blue, 255 - tone])
    })
}

/// The same white sheet used by filtered image translation, for an offline round trip.
/// A page without a scan or a nonempty editable mask has nothing to export.
pub fn export_lettering(session: &Session, page: PageId) -> Result<Option<GrayImage>> {
    let project = session.project();
    let found = project.page(page)?;
    let Some(background) = found.background else {
        return Ok(None);
    };
    let blocks = editable_blocks(&project, page)?;
    if blocks.is_empty() {
        return Ok(None);
    }
    let scan = koharu_renderer::Renderer::get()
        .decoded(background.file, || Ok(session.file(&background.file)?))?;
    let crop;
    let source = if background.region.is_some() {
        crop = background.crop(&scan);
        &crop
    } else {
        &*scan
    };
    let (sheet, letterings) = lettering_sheet(session, &source.to_luma8(), blocks)?;
    Ok((!letterings.is_empty()).then_some(sheet))
}

/// Export the original lettering as transparent pixels; unlike the white sheet,
/// this retains the source ink colour, including light glyphs.
pub fn export_lettering_transparent(session: &Session, page: PageId) -> Result<Option<RgbaImage>> {
    let project = session.project();
    let found = project.page(page)?;
    let Some(background) = found.background else { return Ok(None) };
    let blocks = editable_blocks(&project, page)?;
    if blocks.is_empty() { return Ok(None) }
    let scan = koharu_renderer::Renderer::get()
        .decoded(background.file, || Ok(session.file(&background.file)?))?;
    let (sheet, letterings) = lettering_sheet(session, &background.crop(&scan).to_luma8(), blocks)?;
    if letterings.is_empty() { return Ok(None) }
    Ok(Some(inked(&sheet, &letterings)))
}

fn editable_blocks(project: &Project, page: PageId) -> Result<Vec<(LayerId, &Block)>> {
    let mut blocks = project.blocks(page)?;
    blocks.retain(|(id, _)| project.locked_at(*id).is_none());
    Ok(blocks)
}

/// Prepare one undoable filtered translation using a returned sheet. Paper
/// stays transparent, and the sheet is not clipped to the original masks.
pub fn import_lettering(
    session: &Session,
    page: PageId,
    drawing: &RgbaImage,
    label: &str,
) -> Result<Vec<Op>> {
    let project = session.project();
    let found = project.page(page)?;
    let (width, height) = (found.size.width, found.size.height);
    let mut letterings = Vec::new();
    for (id, block) in editable_blocks(&project, page)? {
        let Some((rect, _)) = session.tiles(block.mask.id, None)?.coverage(width, height) else {
            continue;
        };
        ensure!(
            !session.tiles(block.cleanup.id, None)?.tiles.is_empty(),
            "clean up the source lettering before importing"
        );
        letterings.push(Lettering {
            block: id,
            bounds: rect.into(),
            ink: source_ink(block),
        });
    }
    ensure!(
        !letterings.is_empty(),
        "the page has no editable lettering masks"
    );
    let pixels = inked_return(drawing, &letterings, (width, height));
    ensure!(
        pixels.pixels().any(|px| px[3] > 0),
        "the returned image has no lettering"
    );
    let blocks: Vec<_> = letterings.iter().map(|it| it.block).collect();
    let made = action("c2pa.translated", "external lettering", None);
    written(&project, page, pixels, &blocks, label, &made)
}

fn inked_return(drawing: &RgbaImage, letterings: &[Lettering], size: (u32, u32)) -> RgbaImage {
    let (width, height) = drawing.dimensions();
    let paper = GrayImage::from_fn(width, height, |x, y| {
        let pixel = drawing.get_pixel(x, y);
        let tone = u16::from(pixel.to_rgb().to_luma()[0]);
        let alpha = u16::from(pixel[3]);
        Luma([((tone * alpha + 255 * (255 - alpha) + 127) / 255) as u8])
    });
    // The same page-local fit as a response from a filtered image model.
    if paper.dimensions() == size {
        inked(&paper, letterings)
    } else {
        inked(
            &image::imageops::resize(&paper, size.0, size.1, FilterType::Lanczos3),
            letterings,
        )
    }
}

fn source_ink(block: &Block) -> Rgb<u8> {
    block.source.style.chars.fill.map_or(Rgb([0; 3]), |fill| {
        let [red, green, blue, _] = fill.0.map(|channel| (channel * 255.0).round() as u8);
        Rgb([red, green, blue])
    })
}

/// The ops putting `pixels` on top of the page in place of what was drawn
/// before, with each of `blocks` showing its clean-up under them and no
/// translation of its own.
fn written(
    project: &Project,
    page: PageId,
    pixels: RgbaImage,
    blocks: &[LayerId],
    name: &str,
    made: &Value,
) -> Result<Vec<Op>> {
    let Ok(found) = project.page(page) else {
        return Ok(Vec::new());
    };
    let mut ops = vec![
        serde_json::from_value(json!({
            "op": "add_layer",
            "id": "$drawn",
            "page": page,
            "index": found.layers.len(),
            "layer": {"kind": "raster", "name": name, "attributes": {
                "c2pa": {"translation": made},
            }},
        }))?,
        Op::WritePixels {
            layer: Ref::try_from("$drawn".to_owned()).map_err(anyhow::Error::msg)?,
            rect: Rect {
                x: 0,
                y: 0,
                width: pixels.width(),
                height: pixels.height(),
            },
            pixels: pixels.into_raw(),
        },
    ];
    ops.extend(removals(found));
    for &block in blocks {
        if writable(project, block).is_some() {
            ops.push(Op::UpdateLayer {
                layer: block.into(),
                patch: json!({"translation": null, "cleanup": {"visible": true}}),
            });
        }
    }
    Ok(ops)
}

/// The ops removing what an image model drew on `page`, for another
/// translation of it, but what's locked.
pub(super) fn removals(page: &Page) -> impl Iterator<Item = Op> + '_ {
    let drawn = |layer: &&Layer| match (&layer.content, locked_inside(layer)) {
        (Content::Raster(_), None) => layer
            .attributes
            .get("c2pa")
            .is_some_and(|actions| actions.contains_key("translation")),
        _ => false,
    };
    page.layers
        .iter()
        .filter(drawn)
        .map(|layer| Op::RemoveLayer {
            layer: layer.id.into(),
        })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use anyhow::Context as _;
    use koharu_scene::{Edit, Session};
    use parking_lot::Mutex;
    use petgraph::stable_graph::NodeIndex;
    use tokio_util::sync::CancellationToken;

    use super::*;
    use crate::RunId;

    #[test]
    fn a_sheet_has_no_art_and_its_drawing_replaces_the_last_one() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut session =
            Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())?;
        session.apply(Edit {
            label: "test".to_owned(),
            ops: serde_json::from_value(json!([
                {"op": "add_page", "id": "$p", "index": 0, "size": {"width": 64, "height": 64}},
                {"op": "add_layer", "id": "$b", "page": "$p", "index": 0, "layer": {"kind": "block",
                    "source": {"content": "猫", "style": {"chars": {"fill": [1.0, 1.0, 1.0, 1.0]}}},
                    "translation": {"content": "Cat"}}},
                {"op": "write_pixels", "layer": "$b.mask", "pixels": vec![255; 64],
                    "rect": {"x": 8, "y": 8, "width": 8, "height": 8}},
            ]))?,
        })?;
        let page = session.project().pages().next().context("a page")?.id;
        let member = Member {
            run: RunId(0),
            job: NodeIndex::new(0),
            page,
            index: 0,
            blocks: None,
            session: Arc::new(Mutex::new(session)),
            cancel: CancellationToken::new(),
            started: Default::default(),
        };

        // White lettering on art of one grey.
        let mut scan = GrayImage::from_pixel(64, 64, Luma([100]));
        scan.put_pixel(10, 10, Luma([255]));
        let (sheet, letterings) = sheet(&member, &scan)?;
        assert_eq!(sheet.get_pixel(10, 10), &Luma([0]));
        assert_eq!(sheet.get_pixel(9, 9), &Luma([155]));
        assert_eq!(sheet.pixels().filter(|tone| tone.0[0] != 255).count(), 64);

        // Its translation runs past it.
        let mut drawn = GrayImage::from_pixel(64, 64, Luma([250]));
        drawn.put_pixel(30, 10, Luma([0]));
        let pixels = inked(&drawn, &letterings);
        assert_eq!(pixels.get_pixel(30, 10), &Rgba([255; 4]));
        assert_eq!(pixels.pixels().filter(|pixel| pixel.0[3] != 0).count(), 1);

        let mut session = member.session.lock();
        for _ in 0..2 {
            let project = session.project();
            let blocks = [letterings[0].block];
            let ops = written(&project, page, pixels.clone(), &blocks, "", &json!({}))?;
            session.apply(Edit {
                label: "translate".to_owned(),
                ops,
            })?;
        }
        let project = session.project();
        let [block, raster] = &project.page(page)?.layers[..] else {
            anyhow::bail!("a block and one raster");
        };
        assert!(matches!(&block.content, Content::Block(block) if block.translation.is_none()));
        assert!(matches!(raster.content, Content::Raster(_)));
        Ok(())
    }

    #[test]
    fn a_local_round_trip_keeps_the_scan_and_rejects_invalid_returns() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut session =
            Session::create(dir.path().join("local.khr"), koharu_scene::Meta::default())?;
        let mut original = RgbaImage::from_pixel(64, 64, Rgba([130, 100, 80, 255]));
        original.put_pixel(10, 10, Rgba([0, 0, 0, 255]));
        let mut png = Cursor::new(Vec::new());
        original.write_to(&mut png, ImageFormat::Png)?;
        let png = png.into_inner();
        let hash = koharu_scene::Hash::of(&png);
        session.apply(Edit {
            label: "test page".to_owned(),
            ops: serde_json::from_value(json!([
                {"op":"add_file","bytes":png},
                {"op":"add_page","id":"$p","index":0,"background":hash},
                {"op":"add_layer","id":"$b","page":"$p","index":0,"layer":{"kind":"block",
                    "source":{"content":"猫"}, "translation":{"content":"Cat"}}},
                {"op":"write_pixels","layer":"$b.mask","pixels":vec![255; 64],
                    "rect":{"x":8,"y":8,"width":8,"height":8}}
            ]))?,
        })?;
        let project = session.project();
        let page = project.pages().next().context("a page")?.id;
        let sheet = export_lettering(&session, page)?.context("a filtered sheet")?;
        assert_eq!(sheet.get_pixel(10, 10), &Luma([0]));
        assert_eq!(sheet.get_pixel(24, 24), &Luma([255]));
        let mut returned = RgbaImage::from_pixel(64, 64, Rgba([255; 4]));
        returned.put_pixel(29, 10, Rgba([0, 0, 0, 255]));
        assert!(import_lettering(&session, page, &returned, "test").is_err());
        let block = project.blocks(page)?[0].0;
        let cleanup = project.blocks(page)?[0].1.cleanup.id;
        session.apply(Edit {
            label: "test cleanup".to_owned(),
            ops: vec![Op::WritePixels {
                layer: cleanup.into(),
                rect: Rect {
                    x: 8,
                    y: 8,
                    width: 8,
                    height: 8,
                },
                pixels: [130, 100, 80, 255].repeat(64),
            }],
        })?;
        let resized = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 255]));
        assert!(!import_lettering(&session, page, &resized, "test")?.is_empty());
        assert!(import_lettering(&session, page, &RgbaImage::new(64, 64), "test").is_err());
        for _ in 0..2 {
            let ops = import_lettering(&session, page, &returned, "test")?;
            session.apply(Edit {
                label: "test".into(),
                ops,
            })?;
        }
        let project = session.project();
        let found = project.page(page)?;
        assert_eq!(found.background.unwrap().file, hash);
        assert_eq!(found.layers.len(), 2);
        assert!(writable(&project, block).unwrap().translation.is_none());
        let raster = &found.layers[1];
        let tiles = session.tiles(raster.id, None)?;
        assert_eq!(tiles.tiles[0].pixels[(10 * 64 + 29) * 4 + 3], 255);
        assert_eq!(tiles.tiles[0].pixels[(10 * 64 + 30) * 4 + 3], 0);
        session.undo()?;
        assert_eq!(session.project().page(page)?.layers.len(), 2);
        Ok(())
    }
}
