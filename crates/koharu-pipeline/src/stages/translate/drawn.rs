//! Translation by an image model, which draws the page's translation rather
//! than writing it. In [`Mode::Page`] it redraws the scan. In
//! [`Mode::Filtered`] it redraws the page's lettering alone, what the blocks'
//! masks cover laid on white, so the art stays here, and its lettering goes
//! over the blocks' clean-ups. Either is a raster on top of the page, in place
//! of the one drawn before.

use std::io::Cursor;

use anyhow::{Context as _, Result, ensure};
use image::{
    DynamicImage, GenericImageView as _, GrayImage, ImageBuffer, ImageFormat, Luma, Pixel as _,
    Rgb, Rgba, RgbaImage,
    imageops::{self, FilterType},
};
use indoc::{formatdoc, indoc};
use koharu_scene::{
    Block, Content, Edit, Layer, LayerId, Op, Page, PageId, Project, Rect, Ref, Session,
    locked_inside,
};
use kurbo::Point;
use serde_json::{Value, json};
use tracing::{Instrument as _, info_span};

use super::{Mode, instructed, name};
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
        let drawn = image::load_from_memory(&drawn)
            .map_err(|error| Failed(error.into()))?
            .resize_exact(width, height, FilterType::Lanczos3);
        let Some(letterings) = letterings else {
            return Ok((drawn.into_rgba8(), Vec::new()));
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
            let session = member.session.lock();
            let (sheet, letterings) = sheet(
                &session,
                &scan.to_luma8(),
                member.blocks(&session.project()),
                false,
            )?;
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
        letterings,
    }))
}

/// What the masks of the page's blocks cover of `scan`, dark on a white sheet
/// its size, and the letterings there.
fn sheet(
    session: &Session,
    scan: &GrayImage,
    blocks: Vec<(LayerId, &Block)>,
    require_cleanup: bool,
) -> Result<(GrayImage, Vec<Lettering>)> {
    let (width, height) = scan.dimensions();
    let mut sheet = GrayImage::from_pixel(width, height, Luma([255]));
    let mut letterings = Vec::new();
    for (id, block) in blocks {
        let tiles = session.tiles(block.mask.id, None)?;
        let Some((rect, mask)) = tiles.coverage(width, height) else {
            continue;
        };
        ensure!(
            !require_cleanup || !session.tiles(block.cleanup.id, None)?.tiles.is_empty(),
            "clean the current page before exchanging its lettering"
        );
        let ink = block.source.style.chars.fill.map_or(Rgb([0; 3]), |fill| {
            let [red, green, blue, _] = fill.0.map(|channel| (channel * 255.0).round() as u8);
            Rgb([red, green, blue])
        });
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

/// Export the current page’s masked lettering on white, at the scan’s pixel dimensions.
pub fn export_lettering(session: &Session, page: PageId) -> Result<Vec<u8>> {
    let (sheet, _) = external_sheet(session, page)?;
    let mut png = Cursor::new(Vec::new());
    sheet.write_to(&mut png, ImageFormat::Png)?;
    Ok(png.into_inner())
}

/// Build one undoable edit from returned lettering, without changing the project.
pub fn import_lettering(session: &Session, page: PageId, drawing: DynamicImage) -> Result<Edit> {
    let (sheet, letterings) = external_sheet(session, page)?;
    ensure!(
        (drawing.width(), drawing.height()) == sheet.dimensions(),
        "the translated image must have the same dimensions as the exported sheet ({} × {})",
        sheet.width(),
        sheet.height(),
    );
    // Treat transparent pixels as paper, even if their stored RGB is black.
    let paper = GrayImage::from_fn(sheet.width(), sheet.height(), |x, y| {
        let tone = drawing.get_pixel(x, y).to_luma_alpha().0;
        Luma([255 - ((u16::from(255 - tone[0]) * u16::from(tone[1]) + 127) / 255) as u8])
    });
    let pixels = inked(&paper, &letterings);
    ensure!(
        pixels.pixels().any(|pixel| pixel.0[3] != 0),
        "the translated sheet contains no dark lettering"
    );
    let blocks: Vec<_> = letterings
        .into_iter()
        .map(|lettering| lettering.block)
        .collect();
    Ok(Edit {
        label: "pasteLettering".to_owned(),
        ops: written(
            &session.project(),
            page,
            pixels,
            &blocks,
            "External lettering",
            &json!({"action": "c2pa.translated"}),
        )?,
    })
}

/// Draw the staged letterings on the trial scene without adding a history step.
pub fn render_lettering_preview(
    session: &mut Session,
    page: PageId,
    edit: &Edit,
) -> Result<RgbaImage> {
    // Trial edits don't expose new pixel blobs to the renderer. Preview its
    // scene changes, then composite the new top layer from its in-memory pixels.
    let [
        Op::AddLayer { .. },
        Op::WritePixels { rect, pixels, .. },
        changes @ ..,
    ] = edit.ops.as_slice()
    else {
        anyhow::bail!("the lettering edit has no raster");
    };
    let trial = session.preview(&Edit {
        label: edit.label.clone(),
        ops: changes.to_vec(),
    })?;
    let renderer = koharu_renderer::Renderer::get().passing();
    let frame = renderer.render_project(session, &trial, page)?;
    let area = frame.area();
    ensure!(!area.is_zero_area(), "the page is empty");
    let scale = (1200.0 / area.width().max(area.height())).min(1.0);
    let width = (area.width() * scale).round().max(1.0) as u32;
    let height = (area.height() * scale).round().max(1.0) as u32;
    let mut preview = frame.rasterize_scaled(width, height)?;
    let overlay = ImageBuffer::<Rgba<u8>, _>::from_raw(rect.width, rect.height, pixels.as_slice())
        .context("invalid lettering pixels")?;
    let overlay = imageops::resize(&overlay, width, height, imageops::FilterType::Triangle);
    imageops::overlay(&mut preview, &overlay, 0, 0);
    Ok(preview)
}

fn external_sheet(session: &Session, page: PageId) -> Result<(GrayImage, Vec<Lettering>)> {
    let project = session.project();
    let background = project
        .page(page)?
        .background
        .as_ref()
        .context("the current page has no scan")?;
    let scan = koharu_renderer::Renderer::get()
        .decoded(background.file, || Ok(session.file(&background.file)?))?;
    let scan = match background.region {
        Some(_) => background.crop(&scan).into_luma8(),
        None => scan.to_luma8(),
    };
    let mut blocks = project.blocks(page)?;
    blocks.retain(|(id, _)| project.locked_at(*id).is_none());
    let result = sheet(session, &scan, blocks, true)?;
    ensure!(
        !result.1.is_empty(),
        "detect and clean the current page first"
    );
    Ok(result)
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
    fn external_lettering_roundtrip() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut session = Session::create(
            dir.path().join("external.khr"),
            koharu_scene::Meta::default(),
        )?;
        let mut scan = RgbaImage::from_pixel(64, 64, Rgba([42, 152, 201, 255]));
        scan.put_pixel(10, 10, Rgba([0, 0, 0, 255]));
        let mut png = Cursor::new(Vec::new());
        scan.write_to(&mut png, ImageFormat::Png)?;
        let bytes = png.into_inner();
        let mut ops = vec![Op::AddFile {
            bytes: bytes.clone(),
        }];
        ops.extend(serde_json::from_value::<Vec<Op>>(json!([
            {"op": "add_page", "id": "$p", "index": 0, "background": koharu_scene::Hash::of(&bytes)},
            {"op": "add_layer", "id": "$b", "page": "$p", "index": 0, "layer": {
                "kind": "block", "source": {"content": "猫"}
            }},
            {"op": "write_pixels", "layer": "$b.mask", "pixels": [255],
                "rect": {"x": 10, "y": 10, "width": 1, "height": 1}},
            {"op": "write_pixels", "layer": "$b.cleanup", "pixels": [42, 152, 201, 255],
                "rect": {"x": 10, "y": 10, "width": 1, "height": 1}},
            {"op": "update_layer", "layer": "$b", "patch": {"cleanup": {"visible": false}}},
        ]))?);
        let change = session.apply(Edit {
            label: "test".into(),
            ops,
        })?;
        let page = change.pages.added[0];
        let sheet = image::load_from_memory(&export_lettering(&session, page)?)?.into_luma8();
        assert_eq!(sheet.get_pixel(10, 10), &Luma([0]));
        assert_eq!(sheet.get_pixel(0, 0), &Luma([255]));

        assert!(import_lettering(&session, page, DynamicImage::new_rgba8(32, 32)).is_err());
        let outside = (30, 10);
        let mut returned = RgbaImage::new(64, 64);
        returned.put_pixel(outside.0, outside.1, Rgba([0, 0, 0, 255]));
        let revision = session.revision();
        let edit = import_lettering(&session, page, returned.into())?;
        let preview = if koharu_renderer::Gpu::get().is_ok() {
            Some(render_lettering_preview(&mut session, page, &edit)?)
        } else {
            eprintln!("skipped rasterized preview comparison without a GPU");
            None
        };
        assert_eq!(session.revision(), revision);
        assert_eq!(session.project().page(page)?.layers.len(), 1);
        session.apply(edit)?;
        let project = session.project();
        let raster = &project.page(page)?.layers[1];
        let pixels = session.pixels(
            raster.id,
            Rect {
                x: 0,
                y: 0,
                width: 64,
                height: 64,
            },
        )?;
        let overlay = RgbaImage::from_raw(64, 64, pixels).context("a full-page overlay")?;
        assert_eq!(overlay.get_pixel(0, 0), &Rgba([0; 4]));
        assert_eq!(
            overlay.get_pixel(outside.0, outside.1),
            &Rgba([0, 0, 0, 255])
        );
        let actual = |session: &Session| -> Result<RgbaImage> {
            Ok(koharu_renderer::Renderer::get()
                .passing()
                .render(session, page)?
                .rasterize()?
                .image)
        };
        if let Some(preview) = &preview {
            assert_eq!(preview.get_pixel(10, 10), scan.get_pixel(0, 0));
            assert_eq!(
                preview.get_pixel(outside.0, outside.1),
                &Rgba([0, 0, 0, 255])
            );
            assert_eq!(&actual(&session)?, preview);
        }
        session.undo()?;
        assert_eq!(session.revision(), revision);
        assert_eq!(session.project().page(page)?.layers.len(), 1);
        if preview.is_some() {
            assert_eq!(actual(&session)?, scan);
        }
        Ok(())
    }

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
        let session = member.session.lock();
        let (sheet, letterings) = sheet(&session, &scan, member.blocks(&session.project()), false)?;
        drop(session);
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
}
