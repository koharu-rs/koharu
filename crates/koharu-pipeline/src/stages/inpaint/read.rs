//! What a run inpaints: every block's mask, with the fill tiers run over the
//! scan first, or a painted area over the page as the app draws it.

use std::collections::HashMap;

use anyhow::Result;
use image::{DynamicImage, GrayImage, Luma, RgbImage, imageops};
use imageproc::region_labelling::{Connectivity, connected_components};
use koharu_renderer::Renderer;
use koharu_scene::{Content, Layer, LayerId, PageId, Project, Rect};
use kurbo::{BezPath, Shape as _};

use super::{
    Cleanup, Target, Work,
    flat::{self, Place, Verdict},
    masked,
    windows::Region,
};
use crate::{Area, stages::Member};

/// Every block's mask, the fill tiers run, and the regions they left for the
/// model.
pub(super) fn blocks(member: &Member) -> Result<Option<Work>> {
    let Some((_, scan)) = member.scan()? else {
        return Ok(None);
    };
    let mut image = scan.to_rgb8();
    let (width, height) = image.dimensions();
    let (project, mut cleanups, left) = cleanups(member, width, height)?;
    if cleanups.is_empty() {
        return Ok(None);
    }
    let places = places(&project, member.page, width, height);
    let (mask, regions) = tiers(&mut image, left, &mut cleanups, &places);
    Ok(Some(Work {
        image,
        mask,
        regions,
        target: Target::Blocks(cleanups),
        windows: Vec::new(),
    }))
}

/// The painted area, all of it for the model, over its page as the app draws
/// it but for its lettering: the clean-ups, paint, and fills already there
/// show, as Photoshop's Remove tool samples all layers, so another stroke
/// builds on them. Text is left out, as Clip Studio Paint's tools that refer
/// to other layers can leave out text layers, since it changes after and
/// would stay baked into the fill. A page without a scan has nothing to fill.
pub(super) fn area(member: &Member, area: &Area) -> Result<Option<Work>> {
    let Some(image) = drawn(member)? else {
        return Ok(None);
    };
    let (width, height) = image.dimensions();
    let Some((rect, mask)) = painted(area, width, height) else {
        return Ok(None);
    };
    let limit =
        imageops::crop_imm(&mask, rect.x as u32, rect.y as u32, rect.width, rect.height).to_image();
    Ok(Some(Work {
        image,
        mask,
        regions: vec![Region { rect, panel: None }],
        target: Target::Area { rect, mask: limit },
        windows: Vec::new(),
    }))
}

/// The project as it is once the scan is decoded, and its page's blocks with
/// a mask: each the run cleans, with its mask's coverage and its clean-up's
/// tiles, and the masks of the others, whose lettering the run leaves on the
/// scan. A clean-up locked by itself is left.
fn cleanups(
    member: &Member,
    width: u32,
    height: u32,
) -> Result<(Project, Vec<Cleanup>, GrayImage)> {
    let session = member.session.lock();
    let project = session.project();
    let cleaned: Vec<LayerId> = member
        .blocks(&project)
        .into_iter()
        .filter(|(_, block)| !block.cleanup.locked)
        .map(|(id, _)| id)
        .collect();
    let mut cleanups = Vec::new();
    let mut left = GrayImage::new(width, height);
    for (id, block) in project.blocks(member.page).unwrap_or_default() {
        let tiles = session.tiles(block.mask.id, None)?;
        let Some((rect, mask)) = tiles.coverage(width, height) else {
            continue;
        };
        if !cleaned.contains(&id) {
            stamp(&mut left, rect, &mask);
            continue;
        }
        cleanups.push(Cleanup {
            block: id,
            cleanup: block.cleanup.id,
            old: session.tiles(block.cleanup.id, None)?,
            rect,
            mask,
            fill: None,
            region: None,
        });
    }
    Ok((project, cleanups, left))
}

/// Runs the fill tiers over `image`, recording each tier that filled a
/// lettering; the rest, the model's, come back as its mask over the page and
/// a region each. The letterings the run leaves, `left`, are held out of what
/// the tiers read, and shown to the model as its own are.
fn tiers(
    image: &mut RgbImage,
    left: GrayImage,
    cleanups: &mut [Cleanup],
    places: &HashMap<LayerId, Place>,
) -> (GrayImage, Vec<Region>) {
    let mut covered = left.clone();
    for cleanup in cleanups.iter() {
        stamp(&mut covered, cleanup.rect, &cleanup.mask);
    }
    let mut mask = left;
    let mut regions = Vec::new();
    let _span = tracing::info_span!("fill", letterings = cleanups.len()).entered();
    let mut pending = Vec::new();
    {
        let mut page = flat::Page::new(image, &covered);
        for (idx, cleanup) in cleanups.iter_mut().enumerate() {
            let place = places.get(&cleanup.block).cloned().unwrap_or_default();
            match page.fill(cleanup.rect, &cleanup.mask, &place) {
                Verdict::Filled(fill) => {
                    cleanup.fill = Some(fill);
                }
                Verdict::Model(redrawn) => {
                    pending.push((idx, place, redrawn));
                }
            }
        }
    }
    for (idx, place, redrawn) in pending {
        let cleanup = &mut cleanups[idx];
        let (rect, final_mask) = if place.balloon.is_none() {
            let (rect, expanded) = absorb_sfx_halos(image, cleanup.rect, &redrawn, &mask);
            cleanup.rect = rect;
            cleanup.mask = expanded.clone();
            (rect, expanded)
        } else {
            (cleanup.rect, redrawn)
        };
        stamp(&mut mask, rect, &final_mask);
        cleanup.region = Some(regions.len());
        regions.push(Region {
            rect,
            panel: place.panel,
        });
    }
    (mask, regions)
}

/// Absorbs unmasked dark-ink rims and bright white outline halos around
/// non-balloon text/SFX masks over artwork before neural inpainting runs.
fn absorb_sfx_halos(
    image: &RgbImage,
    rect: Rect,
    mask: &GrayImage,
    keep_out: &GrayImage,
) -> (Rect, GrayImage) {
    let (img_w, img_h) = image.dimensions();
    if img_w == 0 || img_h == 0 || !mask.pixels().any(|p| p.0[0] > 0) {
        return (rect, mask.clone());
    }

    const ROI_PAD: i32 = 36;
    let rx0 = (rect.x - ROI_PAD).clamp(0, img_w as i32) as u32;
    let ry0 = (rect.y - ROI_PAD).clamp(0, img_h as i32) as u32;
    let rx1 = (rect.x + rect.width as i32 + ROI_PAD).clamp(0, img_w as i32) as u32;
    let ry1 = (rect.y + rect.height as i32 + ROI_PAD).clamp(0, img_h as i32) as u32;
    let rw = (rx1 - rx0) as usize;
    let rh = (ry1 - ry0) as usize;
    if rw == 0 || rh == 0 {
        return (rect, mask.clone());
    }

    let len = rw * rh;
    let mut base = vec![0_u8; len];
    let mut blocked = vec![0_u8; len];
    let mut lum = vec![0.0_f32; len];
    let mut chroma = vec![0_u8; len];
    for y in 0..rh {
        let gy = ry0 + y as u32;
        for x in 0..rw {
            let gx = rx0 + x as u32;
            let idx = y * rw + x;
            let [r, g, b] = image.get_pixel(gx, gy).0;
            lum[idx] = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
            chroma[idx] = r.max(g).max(b) - r.min(g).min(b);
            blocked[idx] = u8::from(keep_out.get_pixel(gx, gy).0[0] != 0);
            if gx as i32 >= rect.x
                && (gx as i32) < rect.x + rect.width as i32
                && gy as i32 >= rect.y
                && (gy as i32) < rect.y + rect.height as i32
            {
                let mx = (gx as i32 - rect.x) as u32;
                let my = (gy as i32 - rect.y) as u32;
                if mask.get_pixel(mx, my).0[0] > 0 {
                    base[idx] = 1;
                }
            }
        }
    }

    // Integral images for fast 25x25 and 35x35 local luminance and variance.
    let stride = rw + 1;
    let mut sum = vec![0.0_f64; (rw + 1) * (rh + 1)];
    let mut sq_sum = vec![0.0_f64; (rw + 1) * (rh + 1)];
    for y in 0..rh {
        let mut row_s = 0.0_f64;
        let mut row_sq = 0.0_f64;
        for x in 0..rw {
            let l = f64::from(lum[y * rw + x]);
            row_s += l;
            row_sq += l * l;
            let up = y * stride + (x + 1);
            let cur = (y + 1) * stride + (x + 1);
            sum[cur] = sum[up] + row_s;
            sq_sum[cur] = sq_sum[up] + row_sq;
        }
    }
    let box_stats = |x: usize, y: usize, radius: usize| -> (f32, f32) {
        let x0 = x.saturating_sub(radius);
        let y0 = y.saturating_sub(radius);
        let x1 = (x + radius + 1).min(rw);
        let y1 = (y + radius + 1).min(rh);
        let area = ((x1 - x0) * (y1 - y0)) as f64;
        let s = sum[y1 * stride + x1] - sum[y0 * stride + x1] - sum[y1 * stride + x0]
            + sum[y0 * stride + x0];
        let sq = sq_sum[y1 * stride + x1] - sq_sum[y0 * stride + x1] - sq_sum[y1 * stride + x0]
            + sq_sum[y0 * stride + x0];
        let mean = s / area;
        let var = (sq / area - mean * mean).max(0.0);
        (mean as f32, var as f32)
    };

    // Step 1: Dark-ink rim absorption (35x35 background radius = 17).
    let collar_dark = dilate_ellipse(&base, rw, rh, 6);
    let mut dark_cand = GrayImage::new(rw as u32, rh as u32);
    for (idx, p) in dark_cand.pixels_mut().enumerate() {
        let (x, y) = (idx % rw, idx / rw);
        if collar_dark[idx] > 0 && base[idx] == 0 && blocked[idx] == 0 && lum[idx] <= 108.0 {
            let (bg_lum, _) = box_stats(x, y, 17);
            if bg_lum >= 125.0 {
                p.0[0] = 255;
            }
        }
    }
    if dark_cand.pixels().any(|p| p.0[0] > 0) {
        let labeled = connected_components(&dark_cand, Connectivity::Eight, Luma([0]));
        let max_label = labeled.pixels().map(|p| p.0[0]).max().unwrap_or(0) as usize;
        if max_label > 0 {
            let touch = dilate_ellipse(&base, rw, rh, 1);
            let mut area = vec![0_usize; max_label + 1];
            let mut keep = vec![false; max_label + 1];
            for (idx, p) in labeled.pixels().enumerate() {
                let l = p.0[0] as usize;
                if l > 0 {
                    area[l] += 1;
                    if touch[idx] > 0 {
                        keep[l] = true;
                    }
                }
            }
            let mut dark_abs = vec![0_u8; len];
            let mut any_dark = false;
            for (idx, p) in labeled.pixels().enumerate() {
                let l = p.0[0] as usize;
                if l > 0 && keep[l] && area[l] <= 4500 {
                    dark_abs[idx] = 1;
                    any_dark = true;
                }
            }
            if any_dark {
                let dark_pad = dilate_ellipse(&dark_abs, rw, rh, 2);
                for idx in 0..len {
                    if dark_pad[idx] > 0 && blocked[idx] == 0 {
                        base[idx] = 1;
                    }
                }
            }
        }
    }

    // Step 2: Bright white halo absorption over darker/screentone art (25x25 radius = 12).
    let collar_white = dilate_ellipse(&base, rw, rh, 6);
    let mut white_cand = GrayImage::new(rw as u32, rh as u32);
    for (idx, p) in white_cand.pixels_mut().enumerate() {
        let (x, y) = (idx % rw, idx / rw);
        if collar_white[idx] > 0
            && base[idx] == 0
            && blocked[idx] == 0
            && lum[idx] >= 226.0
            && chroma[idx] <= 20
        {
            let (mean_lum, local_var) = box_stats(x, y, 12);
            if mean_lum < 214.0 || local_var > 18.0 * 18.0 {
                p.0[0] = 255;
            }
        }
    }
    let mut absorbed = vec![0_u8; len];
    let mut any_white = false;
    if white_cand.pixels().any(|p| p.0[0] > 0) {
        let labeled = connected_components(&white_cand, Connectivity::Eight, Luma([0]));
        let max_label = labeled.pixels().map(|p| p.0[0]).max().unwrap_or(0) as usize;
        if max_label > 0 {
            let touch = dilate_ellipse(&base, rw, rh, 1);
            let mut keep = vec![false; max_label + 1];
            for (idx, p) in labeled.pixels().enumerate() {
                let l = p.0[0] as usize;
                if l > 0 && touch[idx] > 0 {
                    keep[l] = true;
                }
            }
            for (idx, p) in labeled.pixels().enumerate() {
                let l = p.0[0] as usize;
                if l > 0 && keep[l] {
                    absorbed[idx] = 1;
                    any_white = true;
                }
            }
        }
    }
    let fringe = if any_white {
        dilate_ellipse(&absorbed, rw, rh, 1)
    } else {
        vec![0_u8; len]
    };

    let mut min_x = rw;
    let mut min_y = rh;
    let mut max_x = 0_usize;
    let mut max_y = 0_usize;
    let mut merged = vec![false; len];
    for y in 0..rh {
        for x in 0..rw {
            let idx = y * rw + x;
            if base[idx] > 0
                || absorbed[idx] > 0
                || (fringe[idx] > 0 && lum[idx] >= 165.0 && blocked[idx] == 0)
            {
                merged[idx] = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x + 1);
                max_y = max_y.max(y + 1);
            }
        }
    }
    if min_x >= max_x || min_y >= max_y {
        return (rect, mask.clone());
    }

    let new_rect = Rect {
        x: rx0 as i32 + min_x as i32,
        y: ry0 as i32 + min_y as i32,
        width: (max_x - min_x) as u32,
        height: (max_y - min_y) as u32,
    };
    let mut out = GrayImage::new(new_rect.width, new_rect.height);
    for y in min_y..max_y {
        for x in min_x..max_x {
            let idx = y * rw + x;
            if merged[idx] {
                let gx = rx0 as i32 + x as i32;
                let gy = ry0 as i32 + y as i32;
                let val = if gx >= rect.x
                    && gx < rect.x + rect.width as i32
                    && gy >= rect.y
                    && gy < rect.y + rect.height as i32
                {
                    let orig = mask.get_pixel((gx - rect.x) as u32, (gy - rect.y) as u32).0[0];
                    if orig > 0 { orig } else { 255 }
                } else {
                    255
                };
                out.put_pixel((x - min_x) as u32, (y - min_y) as u32, Luma([val]));
            }
        }
    }
    (new_rect, out)
}

fn dilate_ellipse(src: &[u8], w: usize, h: usize, radius: isize) -> Vec<u8> {
    let mut dst = vec![0_u8; w * h];
    let r2 = radius * radius;
    for y in 0..h as isize {
        for x in 0..w as isize {
            if src[(y as usize) * w + (x as usize)] == 0 {
                continue;
            }
            for dy in -radius..=radius {
                let ny = y + dy;
                if ny < 0 || ny >= h as isize {
                    continue;
                }
                for dx in -radius..=radius {
                    if dx * dx + dy * dy <= r2 {
                        let nx = x + dx;
                        if nx >= 0 && nx < w as isize {
                            dst[(ny as usize) * w + (nx as usize)] = 1;
                        }
                    }
                }
            }
        }
    }
    dst
}

/// The page as the app draws it without its lettering, or `None` without a
/// scan.
fn drawn(member: &Member) -> Result<Option<RgbImage>> {
    let frame = {
        let session = member.session.lock();
        let scanned = session
            .project()
            .page(member.page)
            .is_ok_and(|page| page.background.is_some());
        if !scanned {
            return Ok(None);
        }
        Renderer::get().render(&session, member.page)?.unlettered()
    };
    Ok(Some(
        DynamicImage::ImageRgba8(frame.rasterize()?.image).to_rgb8(),
    ))
}

/// The area's pixels on a `width` by `height` page: the rectangle they cover
/// and their mask over the page, or `None` when none land on it.
fn painted(area: &Area, width: u32, height: u32) -> Option<(Rect, GrayImage)> {
    let mut mask = GrayImage::new(width, height);
    let (left, top) = (i64::from(area.rect.x), i64::from(area.rect.y));
    let mut covered: Option<kurbo::Rect> = None;
    for (at, value) in area.pixels.iter().enumerate() {
        let x = left + (at % area.rect.width as usize) as i64;
        let y = top + (at / area.rect.width as usize) as i64;
        if *value != 0 && (0..i64::from(width)).contains(&x) && (0..i64::from(height)).contains(&y)
        {
            mask.put_pixel(x as u32, y as u32, Luma([255]));
            let pixel = kurbo::Rect::new(x as f64, y as f64, x as f64 + 1.0, y as f64 + 1.0);
            covered = Some(covered.map_or(pixel, |covered| covered.union(pixel)));
        }
    }
    let rect = Rect::covering(covered?, width, height)?;
    Some((rect, mask))
}

/// Each block of the page and where it sits.
fn places(project: &Project, page: PageId, width: u32, height: u32) -> HashMap<LayerId, Place> {
    fn walk(layers: &[Layer], place: &Place, size: (u32, u32), out: &mut HashMap<LayerId, Place>) {
        for layer in layers {
            let mut inner = place.clone();
            match &layer.content {
                Content::Panel(panel) => {
                    inner.panel = BezPath::from_svg(panel.outline.as_str())
                        .ok()
                        .and_then(|outline| Rect::covering(outline.bounding_box(), size.0, size.1));
                }
                Content::Balloon(balloon) => {
                    inner.balloon = BezPath::from_svg(balloon.outline.as_str()).ok();
                }
                Content::Block(_) => {
                    out.insert(layer.id, place.clone());
                }
                _ => {}
            }
            walk(&layer.children, &inner, size, out);
        }
    }
    let mut out = HashMap::new();
    if let Ok(page) = project.page(page) {
        walk(&page.layers, &Place::default(), (width, height), &mut out);
    }
    out
}

/// `mask`, over `rect`, set on `target`.
fn stamp(target: &mut GrayImage, rect: Rect, mask: &GrayImage) {
    for (x, y) in masked(rect, mask) {
        target.put_pixel(x, y, Luma([255]));
    }
}

#[cfg(test)]
mod tests {
    use std::{io::Cursor, sync::Arc};

    use image::{ImageFormat, Rgb};
    use koharu_renderer::Gpu;
    use koharu_scene::{Edit, Hash, Op, Session};
    use parking_lot::Mutex;
    use petgraph::stable_graph::NodeIndex;
    use serde_json::json;
    use tokio_util::sync::CancellationToken;

    use super::*;
    use crate::RunId;

    /// The Remove brush fills over its page as drawn: a raster painted over
    /// the scan shows to the model, as an earlier removal does, while a
    /// block's translation doesn't.
    #[test]
    fn an_area_is_filled_over_the_page_as_drawn_without_its_lettering() {
        if Gpu::get().is_err() {
            eprintln!("skipped without a GPU");
            return;
        }
        // A white scan; a black square on its left, and a translation in
        // black on its right.
        let mut scan = Vec::new();
        RgbImage::from_pixel(128, 64, Rgb([255; 3]))
            .write_to(&mut Cursor::new(&mut scan), ImageFormat::Png)
            .expect("a PNG");
        let black = [0u8, 0, 0, 255].repeat(48 * 48);
        let ops = vec![
            json!({"op": "add_page", "id": "$page", "index": 0, "background": Hash::of(&scan)}),
            json!({"op": "add_layer", "id": "$paint", "page": "$page", "index": 0, "layer": {"kind": "raster"}}),
            json!({"op": "write_pixels", "layer": "$paint", "rect": {"x": 8, "y": 8, "width": 48, "height": 48},
                "pixels": black}),
            json!({"op": "add_layer", "page": "$page", "index": 1, "layer": {
                "kind": "block", "source": {"content": "やあ"}, "translation": {
                    "content": "HH",
                    "style": {"chars": {"family": "Arial", "size": 48.0}},
                    "frame": {"box": {"bounds": {"x": 0, "y": 0, "width": 64, "height": 64}, "fit": "none"}},
                    "transform": [[1.0, 0.0, 64.0], [0.0, 1.0, 0.0]],
                },
            }}),
        ];
        let mut ops: Vec<Op> = ops
            .into_iter()
            .map(|op| serde_json::from_value(op).expect("an op"))
            .collect();
        ops.insert(0, Op::AddFile { bytes: scan });
        let dir = tempfile::tempdir().expect("a temporary directory");
        let mut session =
            Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())
                .expect("a project");
        let change = session
            .apply(Edit {
                label: "test".to_owned(),
                ops,
            })
            .expect("an edit");
        let page = change.pages.added[0];
        let dark = |image: &RgbImage, left: u32| {
            (left..left + 64)
                .flat_map(|x| (0..64).map(move |y| (x, y)))
                .filter(|&(x, y)| image.get_pixel(x, y).0[0] < 128)
                .count()
        };
        let drawn = DynamicImage::ImageRgba8(
            Renderer::get()
                .render(&session, page)
                .and_then(|frame| frame.rasterize())
                .expect("the page drawn")
                .image,
        )
        .to_rgb8();
        assert!(dark(&drawn, 64) > 100, "the translation draws");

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
        let area = Area {
            rect: Rect {
                x: 0,
                y: 0,
                width: 128,
                height: 64,
            },
            pixels: vec![255; 128 * 64],
        };
        let work = super::area(&member, &area)
            .expect("the area read")
            .expect("work on a page with a scan");
        assert_eq!(work.image.get_pixel(32, 32).0, [0; 3], "the paint shows");
        assert_eq!(dark(&work.image, 64), 0, "the translation is left out");
    }

    #[test]
    fn absorbs_white_halo_over_screentone_but_not_flat_white() {
        let mut dark_bg = RgbImage::from_pixel(100, 100, image::Rgb([70, 70, 70]));
        for y in 42..58 {
            for x in 42..58 {
                dark_bg.put_pixel(x, y, image::Rgb([245, 245, 245]));
            }
        }
        let mut mask = GrayImage::new(8, 8);
        mask.fill(255);
        let rect = Rect {
            x: 46,
            y: 46,
            width: 8,
            height: 8,
        };
        let keep_out = GrayImage::new(100, 100);
        let (out_rect, out_mask) = absorb_sfx_halos(&dark_bg, rect, &mask, &keep_out);
        assert!(out_rect.width >= 14 && out_rect.height >= 14);
        assert!(out_mask.pixels().filter(|p| p.0[0] > 0).count() > 64);

        let flat_white = RgbImage::from_pixel(100, 100, image::Rgb([250, 250, 250]));
        let (white_rect, white_mask) = absorb_sfx_halos(&flat_white, rect, &mask, &keep_out);
        assert_eq!(white_rect, rect);
        assert_eq!(white_mask.pixels().filter(|p| p.0[0] > 0).count(), 64);
    }
}
