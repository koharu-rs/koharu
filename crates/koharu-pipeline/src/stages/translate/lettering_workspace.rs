//! Local editable lettering: imported bytes and controls live in the .khr.
//! Source masks choose cleanup; donor components and their transforms are independent.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::Cursor,
};

use anyhow::{Context as _, Result, ensure};
use image::{
    DynamicImage, GrayImage, ImageFormat, Pixel as _, Rgba, RgbaImage,
    imageops::{self, FilterType},
};
use koharu_scene::{
    Content, Hash, Layer, LayerId, Op, PageId, Rect, Ref, Session, Text, Tile, locked_inside,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    lettering_fiducials::registered_lettering_sheet,
    lettering_ink::{InkOutline, InkPolarity, InkStyle, WhiteCore, render_ink},
    lettering_markerless::register_sparse_sheet,
    lettering_regions::assign_lettering_regions,
};

const NAMESPACE: &str = "koharu_lettering";
const LOOSE: &str = "unassigned";
const MAX_PIXELS: u64 = 28_000_000;
const MAX_REGIONS: usize = 512;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LetteringRegion {
    pub id: String,
    pub name: String,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub enabled: bool,
    pub dx: i32,
    pub dy: i32,
    pub scale: f64,
    pub fill: Option<String>,
    pub outline: Option<String>,
    pub outline_width: u32,
    pub white_core: String,
    pub polarity: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub donor: Option<DonorBounds>,
    /// A manual split/merge region may take ownership from native mask anchors.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_ids: Vec<String>,
    /// Disjoint original sampling areas of a merge (before translated transforms).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anchors: Vec<DonorBounds>,
    /// Derived on the server, never trusted from a submitted row.
    #[serde(default, skip_serializing_if = "is_false")]
    pub superseded: bool,
}
fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DonorBounds {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl LetteringRegion {
    fn new(id: String, name: String, rect: Rect) -> Self {
        Self {
            id,
            name,
            x: rect.x.max(0) as u32,
            y: rect.y.max(0) as u32,
            width: rect.width,
            height: rect.height,
            enabled: true,
            dx: 0,
            dy: 0,
            scale: 1.0,
            fill: None,
            outline: None,
            outline_width: 0,
            white_core: "preserve".into(),
            polarity: "auto".into(),
            donor: None,
            source_ids: Vec::new(),
            anchors: Vec::new(),
            superseded: false,
        }
    }

    fn adopt_controls(&mut self, input: &Self) -> Result<()> {
        ensure!(
            input.scale.is_finite() && (0.25..=3.0).contains(&input.scale),
            "lettering scale outside supported range"
        );
        ensure!(
            input.dx.unsigned_abs() <= 8192 && input.dy.unsigned_abs() <= 8192,
            "lettering displacement outside supported range"
        );
        ensure!(input.outline_width <= 16, "lettering outline exceeds 16 px");
        if let Some(color) = &input.fill {
            parse_color(color)?;
        }
        if let Some(color) = &input.outline {
            parse_color(color)?;
        }
        parse_polarity(&input.polarity)?;
        parse_core(&input.white_core)?;
        self.enabled = input.enabled;
        self.dx = input.dx;
        self.dy = input.dy;
        self.scale = input.scale;
        self.fill.clone_from(&input.fill);
        self.outline.clone_from(&input.outline);
        self.outline_width = input.outline_width;
        self.white_core.clone_from(&input.white_core);
        self.polarity.clone_from(&input.polarity);
        Ok(())
    }

    fn style(&self, automatic: InkPolarity) -> Result<InkStyle> {
        let polarity = if self.polarity == "auto" {
            automatic
        } else {
            parse_polarity(&self.polarity)?
        };
        Ok(InkStyle {
            polarity,
            white_core: parse_core(&self.white_core)?,
            fill: self.fill.as_deref().map(parse_color).transpose()?,
            outline: (self.outline_width > 0)
                .then(|| {
                    Ok::<_, anyhow::Error>(InkOutline {
                        color: parse_color(self.outline.as_deref().unwrap_or("#ffffff"))?,
                        width: self.outline_width,
                    })
                })
                .transpose()?,
        })
    }
}

fn parse_color(text: &str) -> Result<Rgba<u8>> {
    let hex = text.strip_prefix('#').context("expected a #RRGGBB color")?;
    ensure!(hex.len() == 6 && hex.is_ascii(), "expected a #RRGGBB color");
    let component = |i| u8::from_str_radix(&hex[i..i + 2], 16);
    Ok(Rgba([component(0)?, component(2)?, component(4)?, 255]))
}

fn parse_core(v: &str) -> Result<WhiteCore> {
    Ok(match v {
        "preserve" => WhiteCore::Preserve,
        "transparent" => WhiteCore::Transparent,
        "whiteFill" => WhiteCore::WhiteFill,
        _ => anyhow::bail!("unknown lettering white-core mode"),
    })
}

fn parse_polarity(v: &str) -> Result<InkPolarity> {
    Ok(match v {
        "auto" => InkPolarity::Auto,
        "darkOnLight" => InkPolarity::DarkOnLight,
        "lightOnDark" => InkPolarity::LightOnDark,
        _ => anyhow::bail!("unknown lettering polarity"),
    })
}

#[derive(Clone, Serialize, Deserialize)]
struct OriginalBlock {
    id: LayerId,
    translation: Option<Text>,
    cleanup_visible: bool,
}

#[derive(Serialize, Deserialize)]
struct SavedLettering {
    version: u8,
    input: Hash,
    controls: Vec<LetteringRegion>,
    suppressed: Vec<OriginalBlock>,
}

/// Operations commit as a single undo step. Preview never mutates a session.
pub struct LetteringLayout {
    pub ops: Vec<Op>,
    pub preview: RgbaImage,
    pub regions: Vec<LetteringRegion>,
}

fn workspace_group(layers: &[Layer]) -> Option<&Layer> {
    layers.iter().find(|l| {
        matches!(l.content, Content::Group(_))
            && l.attributes
                .get(NAMESPACE)
                .is_some_and(|a| a.contains_key("workspace"))
    })
}

fn repair_layer<'a>(layers: &'a [Layer], workspace: Option<&'a Layer>) -> Option<&'a Layer> {
    layers
        .iter()
        .chain(workspace.into_iter().flat_map(|layer| &layer.children))
        .find(|layer| {
            matches!(layer.content, Content::Raster(_))
                && layer.attributes.get(NAMESPACE).is_some_and(|a| {
                    a.get("baseRepair").and_then(serde_json::Value::as_bool) == Some(true)
                })
        })
}

/// Finds or creates the persistent native raster below the translated glyphs.
/// The native canvas uses its normal undoable brush, eraser, and clone tools.
pub fn lettering_workspace_edit_base(
    session: &Session,
    page: PageId,
    label: &str,
) -> Result<(LayerId, Vec<Op>)> {
    let project = session.project();
    let found = project.page(page)?;
    let group = workspace_group(&found.layers);
    if let Some(existing) = repair_layer(&found.layers, group) {
        ensure!(
            project.locked_at(existing.id).is_none(),
            "unlock the bottom repair layer"
        );
        return Ok((existing.id, Vec::new()));
    }
    if let Some(group) = group {
        ensure!(
            project.locked_at(group.id).is_none(),
            "unlock the lettering group"
        );
    }
    let id = LayerId(koharu_scene::Uuid::now_v7());
    // Existing workspaces have hidden donor first and automatic cleanup second.
    // A repair painted after automatic cleanup stays underneath imported text.
    let index = group.map_or(found.layers.len(), |g| g.children.len().min(2));
    let op = serde_json::from_value(json!({
        "op":"add_layer", "id":id, "page":page, "parent":group.map(|g|g.id), "index":index,
        "layer":{"kind":"raster","name":label,"attributes":{NAMESPACE:{"baseRepair":true}}}
    }))?;
    Ok((id, vec![op]))
}

pub fn lettering_workspace_native_preview(session: &Session, page: PageId) -> Result<RgbaImage> {
    live_frame_without(session, page, &[])
}

fn live_frame_without(session: &Session, page: PageId, ignored: &[LayerId]) -> Result<RgbaImage> {
    let frame = koharu_renderer::Renderer::get()
        .passing()
        .render(session, page)?;
    Ok(frame.without(ignored).rasterize()?.image)
}

/// A newly redrawn layout moves this same layer, never copies its pixels into
/// the import. Paint and erase are ordinary session edits, not donor data.
fn overlay_repair(session: &Session, repair: Option<&Layer>, canvas: &mut RgbaImage) -> Result<()> {
    let Some(layer) = repair.filter(|layer| layer.visible) else {
        return Ok(());
    };
    let tiles = session.tiles(layer.id, None)?;
    let opacity = f32::from(layer.opacity);
    for tile in tiles.tiles {
        for (i, p) in tile
            .pixels
            .chunks_exact(4)
            .enumerate()
            .filter(|(_, p)| p[3] != 0)
        {
            let x = tile.x * Tile::SIZE as i32 + tiles.offset.x + (i as u32 % Tile::SIZE) as i32;
            let y = tile.y * Tile::SIZE as i32 + tiles.offset.y + (i as u32 / Tile::SIZE) as i32;
            if let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y))
                && let Some(out) = canvas.get_pixel_mut_checked(x, y)
            {
                let alpha = (f32::from(p[3]) * opacity).round() as u8;
                out.blend(&Rgba([p[0], p[1], p[2], alpha]));
            }
        }
    }
    Ok(())
}

fn saved_workspace(layers: &[Layer]) -> Result<Option<SavedLettering>> {
    let Some(layer) = workspace_group(layers) else {
        return Ok(None);
    };
    let value = layer
        .attributes
        .get(NAMESPACE)
        .and_then(|ns| ns.get("workspace"))
        .context("missing lettering workspace metadata")?;
    let decoded: SavedLettering = serde_json::from_value(value.clone())?;
    ensure!(
        decoded.version == 1,
        "unsupported lettering workspace version"
    );
    Ok(Some(decoded))
}

fn check_size(w: u32, h: u32) -> Result<()> {
    ensure!(
        w > 0 && h > 0 && u64::from(w) * u64::from(h) <= MAX_PIXELS,
        "lettering page is too large"
    );
    Ok(())
}

pub fn lettering_workspace_base(session: &Session, page: PageId) -> Result<RgbaImage> {
    let project = session.project();
    let found = project.page(page)?;
    check_size(found.size.width, found.size.height)?;
    let Some(background) = found.background else {
        return Ok(RgbaImage::new(found.size.width, found.size.height));
    };
    let raw = koharu_renderer::Renderer::get()
        .decoded(background.file, || Ok(session.file(&background.file)?))?;
    Ok(background.crop(&raw).into_rgba8())
}

pub fn lettering_workspace_return(session: &Session, page: PageId) -> Result<Option<RgbaImage>> {
    let project = session.project();
    let found = project.page(page)?;
    let Some(state) = saved_workspace(&found.layers)? else {
        return Ok(None);
    };
    let bytes = session.file(&state.input)?;
    let reader = image::ImageReader::with_format(Cursor::new(&bytes), ImageFormat::Png);
    let (w, h) = reader.into_dimensions()?;
    check_size(w, h)?;
    Ok(Some(
        image::load_from_memory_with_format(&bytes, ImageFormat::Png)?.into_rgba8(),
    ))
}

pub fn lettering_workspace_regions(
    session: &Session,
    page: PageId,
) -> Result<Vec<LetteringRegion>> {
    region_controls(session, page, true)
}
pub fn lettering_workspace_fresh_regions(
    session: &Session,
    page: PageId,
) -> Result<Vec<LetteringRegion>> {
    region_controls(session, page, false)
}
fn region_controls(
    session: &Session,
    page: PageId,
    load_saved: bool,
) -> Result<Vec<LetteringRegion>> {
    let project = session.project();
    let found = project.page(page)?;
    let (w, h) = (found.size.width, found.size.height);
    check_size(w, h)?;
    let saved = if load_saved {
        saved_workspace(&found.layers)?
    } else {
        None
    };
    let previous: HashMap<_, _> = saved
        .as_ref()
        .into_iter()
        .flat_map(|s| &s.controls)
        .map(|r| (r.id.as_str(), r))
        .collect();
    let mut controls = Vec::new();
    for (id, block) in project.blocks(page)? {
        if project.locked_at(id).is_some() {
            continue;
        }
        let Some((r, _)) = session.tiles(block.mask.id, None)?.coverage(w, h) else {
            continue;
        };
        let key = id.to_string();
        let name = project
            .layer(id)
            .map(|layer| layer.name.clone())
            .unwrap_or_default();
        let mut control = LetteringRegion::new(key.clone(), name, r);
        if let Some(old) = previous.get(key.as_str()) {
            control.adopt_controls(old)?;
            control.donor.clone_from(&old.donor);
        }
        controls.push(control);
    }
    if let Some(previous) = &saved {
        for r in previous
            .controls
            .iter()
            .filter(|r| r.id.starts_with("manual-"))
        {
            let mut control = manual_input(r, w, h)?;
            control.donor.clone_from(&r.donor);
            controls.push(control);
        }
    }
    ensure!(
        controls.len() < MAX_REGIONS,
        "too many editable lettering regions"
    );
    let mut loose = LetteringRegion::new(
        LOOSE.into(),
        String::new(),
        Rect {
            x: 0,
            y: 0,
            width: w,
            height: h,
        },
    );
    if let Some(old) = previous.get(LOOSE) {
        loose.adopt_controls(old)?;
        loose.donor.clone_from(&old.donor);
        if let Some(bounds) = &old.donor {
            loose.x = bounds.x;
            loose.y = bounds.y;
            loose.width = bounds.width;
            loose.height = bounds.height;
        }
    }
    controls.push(loose);
    resolve_layout_links(&mut controls, false)?;
    Ok(controls)
}

/// Resolve links against live native regions only. Re-detection can replace
/// a source block; a stale saved link then becomes an independent manual
/// region. A new edit cannot target an absent or forged native layer.
fn resolve_layout_links(controls: &mut [LetteringRegion], strict: bool) -> Result<Vec<Vec<usize>>> {
    let native: HashMap<_, _> = controls
        .iter()
        .enumerate()
        .filter(|(_, r)| r.id.parse::<LayerId>().is_ok())
        .map(|(i, r)| (r.id.clone(), i))
        .collect();
    let mut derived = vec![Vec::new(); controls.len()];
    for (i, r) in controls.iter_mut().enumerate() {
        r.superseded = false;
        if strict {
            ensure!(
                r.source_ids.iter().all(|id| native.contains_key(id)),
                "a linked source was removed; reload this page"
            );
        }
        r.source_ids.retain(|id| native.contains_key(id));
        for source in &r.source_ids {
            derived[native[source]].push(i);
        }
    }
    for (r, links) in controls.iter_mut().zip(&derived) {
        r.superseded = !links.is_empty();
    }
    Ok(derived)
}

fn in_anchor(region: &LetteringRegion, x: u32, y: u32) -> bool {
    let contains = |l, t, w, h| x >= l && y >= t && x - l < w && y - t < h;
    if region.anchors.is_empty() {
        contains(region.x, region.y, region.width, region.height)
    } else {
        region
            .anchors
            .iter()
            .any(|a| contains(a.x, a.y, a.width, a.height))
    }
}

fn sample_dark(image: &RgbaImage, r: &LetteringRegion) -> bool {
    let mut dark = 0;
    let mut total = 0;
    for y in (r.y..(r.y + r.height).min(image.height())).step_by(4) {
        for x in (r.x..(r.x + r.width).min(image.width())).step_by(4) {
            let p = image.get_pixel(x, y);
            if p[3] < 200 {
                continue;
            }
            total += 1;
            if p.to_rgb().to_luma()[0] < 80 {
                dark += 1;
            }
        }
    }
    total >= 8 && dark * 3 > total * 2
}

/// Turn a dark donor field into light paper before ownership is computed.
/// Preserve ownership of unassigned lettering, even if it lies outside all
/// reference masks. Crop only to the owned donor's actual visible content.
fn matte_footprint(image: &RgbaImage, r: &LetteringRegion) -> Option<(u32, u32, u32, Vec<bool>)> {
    // The original text rectangle is a seed, not a clipping border. Find
    // the actual dark card nearby, then preserve only its enclosed light ink.
    let pad = (r.width.max(r.height) / 5).clamp(28, 120);
    let l = r.x.saturating_sub(pad);
    let t = r.y.saturating_sub(pad);
    let right = (r.x + r.width + pad).min(image.width());
    let bot = (r.y + r.height + pad).min(image.height());
    let (w, h) = (right.checked_sub(l)? as usize, bot.checked_sub(t)? as usize);
    if w < 3 || h < 3 {
        return None;
    }
    let dark: Vec<_> = (0..w * h)
        .map(|i| {
            let p = image.get_pixel(l + (i % w) as u32, t + (i / w) as u32);
            p[3] >= 224 && p.to_rgb().to_luma()[0] < 128
        })
        .collect();
    let mut matte = vec![false; w * h];
    let mut q = VecDeque::new();
    for y in r.y.max(t)..(r.y + r.height).min(bot) {
        for x in r.x.max(l)..(r.x + r.width).min(right) {
            let i = (y - t) as usize * w + (x - l) as usize;
            if dark[i] && !matte[i] {
                matte[i] = true;
                q.push_back(i);
            }
        }
    }
    if q.is_empty() {
        return None;
    }
    let next = |i: usize| {
        let (y, x) = (i / w, i % w);
        [
            if x > 0 { Some(i - 1) } else { None },
            if x + 1 < w { Some(i + 1) } else { None },
            if y > 0 { Some(i - w) } else { None },
            if y + 1 < h { Some(i + w) } else { None },
        ]
    };
    while let Some(i) = q.pop_front() {
        for j in next(i).into_iter().flatten() {
            if dark[j] && !matte[j] {
                matte[j] = true;
                q.push_back(j);
            }
        }
    }
    // Bright pixels connected to paper at the boundary aren't white text.
    let mut paper = vec![false; w * h];
    for i in 0..w * h {
        if (i % w == 0 || i % w + 1 == w || i / w == 0 || i / w + 1 == h) && !matte[i] {
            paper[i] = true;
            q.push_back(i);
        }
    }
    while let Some(i) = q.pop_front() {
        for j in next(i).into_iter().flatten() {
            if !matte[j] && !paper[j] {
                paper[j] = true;
                q.push_back(j);
            }
        }
    }
    Some((l, t, w as u32, paper.into_iter().map(|v| !v).collect()))
}

fn normalized_donor(original: &RgbaImage, controls: &[LetteringRegion]) -> (RgbaImage, Vec<bool>) {
    let mut normalized = original.clone();
    let mut inverted = Vec::with_capacity(controls.len());
    let mut already = vec![false; original.width() as usize * original.height() as usize];
    for r in controls {
        let requested = !r.superseded
            && r.id != LOOSE
            && (r.polarity == "lightOnDark" || (r.polarity == "auto" && sample_dark(original, r)));
        let Some((left, top, w, mask)) = requested.then(|| matte_footprint(original, r)).flatten()
        else {
            inverted.push(false);
            continue;
        };
        inverted.push(true);
        // Estimate the dark paper floor locally. Inverting an off-black
        // JPEG matte directly turns that matte into a faint rectangular layer.
        let mut histogram = [0u32; 128];
        for (i, &on) in mask.iter().enumerate() {
            if on {
                let x = left + (i % w as usize) as u32;
                let y = top + (i / w as usize) as u32;
                let luma = original.get_pixel(x, y).to_rgb().to_luma()[0] as usize;
                if luma < histogram.len() {
                    histogram[luma] += 1;
                }
            }
        }
        let count: u32 = histogram.iter().sum();
        let floor = histogram
            .iter()
            .scan(0, |sum, &n| {
                *sum += n;
                Some(*sum)
            })
            .position(|sum| sum >= count.saturating_mul(85).div_ceil(100))
            .unwrap_or(0);
        let noise_floor = (floor + 4).min(131) as u32;
        for (i, on) in mask.into_iter().enumerate() {
            if !on {
                continue;
            }
            let x = left + (i % w as usize) as u32;
            let y = top + (i / w as usize) as u32;
            let at = y as usize * original.width() as usize + x as usize;
            if already[at] {
                continue;
            }
            already[at] = true;
            let luma = original.get_pixel(x, y).to_rgb().to_luma()[0] as u32;
            let ink = luma.saturating_sub(noise_floor) * 255 / (255 - noise_floor);
            normalized.get_pixel_mut(x, y).0[..3].fill(255 - ink as u8);
        }
    }
    (normalized, inverted)
}

fn restore_ops(block: &koharu_scene::Block, old: &OriginalBlock) -> Result<Vec<Op>> {
    let id = old.id;
    if block.translation.is_some() {
        // A manual edit made after the round trip takes precedence over our snapshot.
        return Ok(Vec::new());
    }
    let mut patch = json!({"cleanup":{"visible":old.cleanup_visible}});
    let mut text = None;
    if let Some(translation) = &old.translation {
        let mut style = serde_json::to_value(translation)?;
        style
            .as_object_mut()
            .context("invalid translation snapshot")?
            .remove("content");
        patch["translation"] = style;
        text = Some(Op::SetRichText {
            layer: id.into(),
            spans: translation.content.0.clone(),
        });
    }
    Ok(std::iter::once(Op::UpdateLayer {
        layer: id.into(),
        patch,
    })
    .chain(text)
    .collect())
}

pub fn lettering_workspace_reset(session: &Session, page: PageId) -> Result<Vec<Op>> {
    let project = session.project();
    let found = project.page(page)?;
    let Some(group) = workspace_group(&found.layers) else {
        return Ok(Vec::new());
    };
    ensure!(
        locked_inside(group).is_none(),
        "unlock the lettering group before resetting it"
    );
    let state = saved_workspace(&found.layers)?.context("missing lettering workspace")?;
    let mut ops = Vec::new();
    for old in &state.suppressed {
        if let Ok(current) = project.layer(old.id)
            && let Content::Block(block) = &current.content
        {
            ensure!(
                project.locked_at(old.id).is_none(),
                "unlock the source lettering before resetting"
            );
            ops.extend(restore_ops(block, old)?);
        }
    }
    if let Some(repair) = repair_layer(&found.layers, Some(group))
        && group.children.iter().any(|l| l.id == repair.id)
    {
        ops.push(Op::MoveLayer {
            layer: repair.id.into(),
            parent: None,
            index: found.layers.len(),
        });
    }
    ops.push(Op::RemoveLayer {
        layer: group.id.into(),
    });
    Ok(ops)
}

fn manual_input(input: &LetteringRegion, w: u32, h: u32) -> Result<LetteringRegion> {
    let suffix = input
        .id
        .strip_prefix("manual-")
        .context("invalid manual region id")?;
    ensure!(
        koharu_scene::Uuid::parse_str(suffix).is_ok(),
        "invalid manual region id"
    );
    ensure!(
        input.width > 0
            && input.height > 0
            && input.x.checked_add(input.width).is_some_and(|v| v <= w)
            && input.y.checked_add(input.height).is_some_and(|v| v <= h),
        "manual donor extent must lie inside the page"
    );
    let mut c = LetteringRegion::new(
        input.id.clone(),
        input.name.chars().take(80).collect(),
        Rect {
            x: input.x as i32,
            y: input.y as i32,
            width: input.width,
            height: input.height,
        },
    );
    c.adopt_controls(input)?;
    ensure!(
        input.source_ids.len() <= 32,
        "too many source regions in one merge"
    );
    let mut unique = HashSet::new();
    for id in &input.source_ids {
        ensure!(
            id.parse::<LayerId>().is_ok() && unique.insert(id),
            "invalid or repeated linked source"
        );
    }
    c.source_ids.clone_from(&input.source_ids);
    ensure!(
        input.anchors.len() <= 32,
        "too many separate sampling rectangles"
    );
    for a in &input.anchors {
        ensure!(
            a.width > 0
                && a.height > 0
                && a.x >= c.x
                && a.y >= c.y
                && a.x.checked_add(a.width).is_some_and(|r| r <= c.x + c.width)
                && a.y
                    .checked_add(a.height)
                    .is_some_and(|b| b <= c.y + c.height),
            "linked sampling rectangles must stay inside the control"
        );
    }
    c.anchors.clone_from(&input.anchors);
    Ok(c)
}

fn include(rect: &mut Option<[u32; 4]>, x: u32, y: u32) {
    match rect {
        Some(b) => {
            b[0] = b[0].min(x);
            b[1] = b[1].min(y);
            b[2] = b[2].max(x + 1);
            b[3] = b[3].max(y + 1);
        }
        None => *rect = Some([x, y, x + 1, y + 1]),
    }
}

fn has_mask_near(mask: &GrayImage, x: i32, y: i32, radius: i32) -> bool {
    if x < -radius
        || y < -radius
        || x >= mask.width() as i32 + radius
        || y >= mask.height() as i32 + radius
    {
        return false;
    }
    if x >= 0
        && y >= 0
        && mask
            .get_pixel_checked(x as u32, y as u32)
            .is_some_and(|p| p[0] != 0)
    {
        return true;
    }
    let max_x = (mask.width() as i32 - 1).min(x + radius);
    let max_y = (mask.height() as i32 - 1).min(y + radius);
    for v in (y - radius).max(0)..=max_y {
        for u in (x - radius).max(0)..=max_x {
            if (u - x).pow(2) + (v - y).pow(2) <= radius.pow(2)
                && mask.get_pixel(u as u32, v as u32)[0] != 0
            {
                return true;
            }
        }
    }
    false
}

fn write_layer_pixels(
    session: &Session,
    mask_id: LayerId,
    cleanup_id: LayerId,
    protected: &GrayImage,
    canvas: &mut RgbaImage,
) -> Result<()> {
    let mask = session.tiles(mask_id, None)?;
    let clean = session.tiles(cleanup_id, None)?;
    let Some((r, coverage)) = mask.coverage(canvas.width(), canvas.height()) else {
        return Ok(());
    };
    for tile in clean.tiles {
        for (i, p) in tile.pixels.chunks_exact(4).enumerate() {
            let x = tile.x * Tile::SIZE as i32 + clean.offset.x + (i as u32 % Tile::SIZE) as i32;
            let y = tile.y * Tile::SIZE as i32 + clean.offset.y + (i as u32 / Tile::SIZE) as i32;
            let (mx, my) = (x - r.x, y - r.y);
            if p[3] == 0
                || x < 0
                || y < 0
                || x >= canvas.width() as i32
                || y >= canvas.height() as i32
            {
                continue;
            }
            // Inpainting can supply valid pixels slightly outside the original
            // glyph mask. Use these for antialias fringes, but never invent
            // replacement pixels or approach an excluded glyph's fringe.
            const FRINGE: i32 = 3;
            if !has_mask_near(&coverage, mx, my, FRINGE) || has_mask_near(protected, x, y, FRINGE) {
                continue;
            }
            canvas
                .get_pixel_mut(x as u32, y as u32)
                .blend(&Rgba([p[0], p[1], p[2], p[3]]));
        }
    }
    Ok(())
}

pub fn lettering_workspace_fit(
    drawing: &RgbaImage,
    w: u32,
    h: u32,
    regions: &[LetteringRegion],
) -> Result<RgbaImage> {
    check_size(w, h)?;
    check_size(drawing.width(), drawing.height())?;
    if let Some(marked) = registered_lettering_sheet(drawing, w, h) {
        return Ok(marked);
    }
    let fitted = if drawing.dimensions() == (w, h) {
        drawing.clone()
    } else {
        imageops::resize(drawing, w, h, FilterType::Lanczos3)
    };
    // Native detections are stationary even if the user has just moved,
    // split, merged, excluded or restyled a returned lettering region.
    let anchors: Vec<_> = regions
        .iter()
        .filter(|region| region.id.parse::<LayerId>().is_ok())
        .map(|r| {
            kurbo::Rect::new(
                f64::from(r.x),
                f64::from(r.y),
                f64::from(r.x + r.width),
                f64::from(r.y + r.height),
            )
        })
        .collect();
    Ok(register_sparse_sheet(&fitted, &anchors).unwrap_or(fitted))
}

pub fn lettering_workspace_render(
    session: &Session,
    page: PageId,
    drawing: &RgbaImage,
    edits: &[LetteringRegion],
    label: &str,
) -> Result<LetteringLayout> {
    let project = session.project();
    let found = project.page(page)?;
    let (w, h) = (found.size.width, found.size.height);
    check_size(w, h)?;
    check_size(drawing.width(), drawing.height())?;
    let old = saved_workspace(&found.layers)?;
    let old_group = workspace_group(&found.layers);
    let repair = repair_layer(&found.layers, old_group);
    if let Some(group) = old_group {
        ensure!(
            locked_inside(group).is_none(),
            "unlock the lettering group before changing it"
        );
    }
    let mut controls = lettering_workspace_regions(session, page)?;
    let mut unique = HashSet::new();
    let mut manual = Vec::new();
    for edit in edits {
        ensure!(
            unique.insert(edit.id.as_str()),
            "duplicate lettering region"
        );
        if edit.id.starts_with("manual-") {
            manual.push(manual_input(edit, w, h)?);
        } else {
            let control = controls
                .iter_mut()
                .find(|r| r.id == edit.id)
                .context("lettering regions changed, reload the page")?;
            ensure!(
                edit.source_ids.is_empty() && edit.anchors.is_empty(),
                "only manual layout regions can link to native masks"
            );
            control.adopt_controls(edit)?;
        }
    }
    // The client sends the complete selection. Detection anchors are never
    // removed here; only explicitly authored donor anchors can be deleted.
    if !edits.is_empty() {
        controls.retain(|c| !c.id.starts_with("manual-"));
        let loose = controls.pop().context("missing unassigned region")?;
        controls.extend(manual);
        controls.push(loose);
    }
    ensure!(
        controls.len() <= MAX_REGIONS,
        "too many editable lettering regions"
    );
    let derived = resolve_layout_links(&mut controls, true)?;
    let fitted = lettering_workspace_fit(drawing, w, h, &controls)?;
    let (donor, inverted) = normalized_donor(&fitted, &controls);
    let guide = render_ink(
        &donor,
        None,
        InkStyle {
            polarity: InkPolarity::DarkOnLight,
            ..Default::default()
        },
    );
    let mut bounds = Vec::new();
    let mut bound_owner = Vec::new();
    let rect = |x, y, w, h| {
        kurbo::Rect::new(
            f64::from(x),
            f64::from(y),
            f64::from(x + w),
            f64::from(y + h),
        )
    };
    for (i, r) in controls
        .iter()
        .enumerate()
        .filter(|(_, r)| !r.superseded && r.id != LOOSE)
    {
        if r.anchors.is_empty() {
            bounds.push(rect(r.x, r.y, r.width, r.height));
            bound_owner.push(i);
        } else {
            for a in &r.anchors {
                bounds.push(rect(a.x, a.y, a.width, a.height));
                bound_owner.push(i);
            }
        }
    }
    ensure!(
        bounds.len() <= MAX_REGIONS * 4,
        "too many sampling rectangles on this page"
    );
    let ownership = assign_lettering_regions(&guide, &bounds);
    let loose = controls.len() - 1;
    let owner_of = |x: u32, y: u32| {
        ownership.owners[y as usize * w as usize + x as usize]
            .map(|idx| bound_owner[idx])
            .unwrap_or(loose)
    };
    let mut packets = vec![None; controls.len()];
    for (x, y, px) in guide.enumerate_pixels() {
        if px[3] == 0 {
            continue;
        }
        include(&mut packets[owner_of(x, y)], x, y);
    }
    let take_ink: Vec<bool> = controls
        .iter()
        .zip(&packets)
        .map(|(r, packet)| !r.superseded && r.enabled && packet.is_some())
        .collect();
    let clean_source: Vec<bool> = take_ink
        .iter()
        .enumerate()
        .map(|(i, &own)| own || derived[i].iter().any(|&j| take_ink[j]))
        .collect();
    let mut protected = GrayImage::new(w, h);
    for (i, region) in controls.iter().enumerate() {
        let linked = &derived[i];
        let fully_excluded = if linked.is_empty() {
            !region.enabled
        } else {
            !clean_source[i]
        };
        if !fully_excluded && !linked.iter().any(|&j| !controls[j].enabled) {
            continue;
        }
        if let Ok(id) = region.id.parse::<LayerId>()
            && let Ok(layer) = project.layer(id)
            && let Content::Block(block) = &layer.content
            && let Some((rect, mask)) = session.tiles(block.mask.id, None)?.coverage(w, h)
        {
            for (x, y, p) in mask.enumerate_pixels() {
                let (x, y) = (x + rect.x as u32, y + rect.y as u32);
                if p[0] != 0
                    && (fully_excluded
                        || linked
                            .iter()
                            .any(|&j| !controls[j].enabled && in_anchor(&controls[j], x, y)))
                {
                    protected.put_pixel(x, y, *p);
                }
            }
        }
    }
    let mut png = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(drawing.clone()).write_to(&mut png, ImageFormat::Png)?;
    let png = png.into_inner();
    let hash = Hash::of(&png);
    let mut ops = vec![Op::AddFile { bytes: png }];
    let saved_originals: HashMap<_, _> = old
        .into_iter()
        .flat_map(|s| s.suppressed)
        .map(|r| (r.id, r))
        .collect();
    let mut suppressed = Vec::new();
    let mut hidden = Vec::new();
    hidden.extend(old_group.map(|g| g.id));
    hidden.extend(repair.map(|r| r.id));
    let mut cleaning = RgbaImage::new(w, h);
    let mut placed_ink = RgbaImage::new(w, h);
    let mut raster_ops = Vec::new();
    let mut raster_index = if repair.is_some() { 3 } else { 2 };
    for (i, control) in controls.iter_mut().enumerate() {
        control.donor = packets[i].map(|[l, t, r, b]| DonorBounds {
            x: l,
            y: t,
            width: r - l,
            height: b - t,
        });

        if i == loose
            && let Some([left, top, right, bottom]) = packets[i]
        {
            control.x = left;
            control.y = top;
            control.width = right - left;
            control.height = bottom - top;
        }
        let block = control.id.parse::<LayerId>().ok().and_then(|id| {
            match &project.layer(id).ok()?.content {
                Content::Block(block) => Some((id, &**block)),
                _ => None,
            }
        });
        if let Some((id, block)) = block {
            if clean_source[i] {
                let restore = saved_originals
                    .get(&id)
                    .cloned()
                    .unwrap_or_else(|| OriginalBlock {
                        id,
                        translation: block.translation.clone(),
                        cleanup_visible: block.cleanup.visible,
                    });
                suppressed.push(restore);
                hidden.extend([id, block.cleanup.id]);
                let clean_exists = !session.tiles(block.cleanup.id, None)?.tiles.is_empty();
                ops.push(Op::UpdateLayer {
                    layer: id.into(),
                    patch: json!({"translation":null,"cleanup":{"visible":false}}),
                });
                if clean_exists {
                    write_layer_pixels(
                        session,
                        block.mask.id,
                        block.cleanup.id,
                        &protected,
                        &mut cleaning,
                    )?;
                }
            } else if let Some(restore) = saved_originals.get(&id) {
                ops.extend(restore_ops(block, restore)?);
            }
        }
        if !take_ink[i] {
            continue;
        }
        let [mut left, mut top, mut right, mut bottom] = packets[i].unwrap();
        let pad = (control.outline_width + 4).min(24);
        left = left.saturating_sub(pad);
        top = top.saturating_sub(pad);
        right = (right + pad).min(w);
        bottom = (bottom + pad).min(h);
        let source_color = block
            .and_then(|(_, b)| b.source.style.chars.fill)
            .map(|c| Rgba(c.0.map(|p| (p.clamp(0.0, 1.0) * 255.0).round() as u8)));
        let tile = RgbaImage::from_fn(right - left, bottom - top, |x, y| {
            let u = x + left;
            let v = y + top;
            let owner = owner_of(u, v);
            if owner != i {
                Rgba([0; 4])
            } else {
                let alpha = guide.get_pixel(u, v)[3];
                if alpha == 0 {
                    Rgba([0; 4])
                } else if inverted[i] {
                    Rgba([255, 255, 255, alpha])
                } else {
                    // Preserve the dematted pigment, not JPEG paper mixed into its edges.
                    *guide.get_pixel(u, v)
                }
            }
        });
        let mut style = control.style(InkPolarity::Auto)?;
        // Donor polarity was already interpreted above; this PNG now has an alpha channel.
        style.polarity = InkPolarity::Auto;
        let styled = render_ink(&tile, source_color, style);
        let nw = ((styled.width() as f64 * control.scale).round() as u32).max(1);
        let nh = ((styled.height() as f64 * control.scale).round() as u32).max(1);
        check_size(nw, nh)?;
        let resized = if (nw, nh) == styled.dimensions() {
            styled
        } else {
            imageops::resize(&styled, nw, nh, FilterType::Lanczos3)
        };
        let x =
            i64::from(left) + (i64::from(right - left) - i64::from(nw)) / 2 + i64::from(control.dx);
        let y =
            i64::from(top) + (i64::from(bottom - top) - i64::from(nh)) / 2 + i64::from(control.dy);
        let (sx, sy) = (x.max(0), y.max(0));
        let (ex, ey) = (
            (x + i64::from(nw)).min(i64::from(w)),
            (y + i64::from(nh)).min(i64::from(h)),
        );
        if ex <= sx || ey <= sy {
            continue;
        }
        let mut cropped = imageops::crop_imm(
            &resized,
            (sx - x) as u32,
            (sy - y) as u32,
            (ex - sx) as u32,
            (ey - sy) as u32,
        )
        .to_image();
        for (px, py, rgba) in cropped.enumerate_pixels_mut() {
            if protected.get_pixel(px + sx as u32, py + sy as u32)[0] != 0 {
                *rgba = Rgba([0; 4]);
            }
        }
        if !cropped.pixels().any(|p| p[3] > 0) {
            continue;
        }
        imageops::overlay(&mut placed_ink, &cropped, sx, sy);
        let id = format!("$lettering_tile_{i}");
        let name = if control.name.is_empty() {
            format!("{label} {}", i + 1)
        } else {
            control.name.clone()
        };
        raster_ops.push(serde_json::from_value(json!({"op":"add_layer","id":id,"page":page,"parent":"$lettering_workspace","index":raster_index,
            "layer":{"kind":"raster","name":name,"attributes":{NAMESPACE:{"region":control.id}}}}))?);
        raster_ops.push(Op::WritePixels {
            layer: Ref::try_from(id).map_err(anyhow::Error::msg)?,
            rect: Rect {
                x: sx as i32,
                y: sy as i32,
                width: cropped.width(),
                height: cropped.height(),
            },
            pixels: cropped.into_raw(),
        });
        raster_index += 1;
    }
    // Keep the old group until after insertion so indices match the page snapshot.
    let saved = SavedLettering {
        version: 1,
        input: hash,
        controls: controls.clone(),
        suppressed,
    };
    ops.push(serde_json::from_value(
        json!({"op":"add_layer","id":"$lettering_workspace","page":page,"index":found.layers.len(),
        "layer":{"kind":"group","name":label,"attributes":{NAMESPACE:{"workspace":saved}}}}),
    )?);
    // A normal, hidden Image child makes the attachment a first-class blob
    // reference in .khr, including any future export/compaction operation.
    ops.push(serde_json::from_value(
        json!({"op":"add_layer","page":page,"parent":"$lettering_workspace","index":0,
        "layer":{"kind":"image","name":"Returned lettering source","file":hash,"visible":false}}),
    )?);
    let mut preview = live_frame_without(session, page, &hidden)?;
    imageops::overlay(&mut preview, &cleaning, 0, 0);
    overlay_repair(session, repair, &mut preview)?;
    imageops::overlay(&mut preview, &placed_ink, 0, 0);
    ops.push(serde_json::from_value(json!({"op":"add_layer","id":"$lettering_cleanup","page":page,"parent":"$lettering_workspace","index":1,
        "layer":{"kind":"raster","name":"Lettering cleanup (protected exclusions)"}}))?);
    if let Some((left, top, right, bottom)) = cleaning
        .enumerate_pixels()
        .filter(|(_, _, p)| p[3] > 0)
        .fold(None, |mut r, (x, y, _)| {
            include(&mut r, x, y);
            r
        })
        .map(|[l, t, r, b]| (l, t, r, b))
    {
        let tile = imageops::crop_imm(&cleaning, left, top, right - left, bottom - top).to_image();
        ops.push(Op::WritePixels {
            layer: Ref::try_from("$lettering_cleanup".to_owned()).map_err(anyhow::Error::msg)?,
            rect: Rect {
                x: left as i32,
                y: top as i32,
                width: right - left,
                height: bottom - top,
            },
            pixels: tile.into_raw(),
        });
    }
    if let Some(repair) = repair {
        ops.push(Op::MoveLayer {
            layer: repair.id.into(),
            parent: Some(
                Ref::try_from("$lettering_workspace".to_owned()).map_err(anyhow::Error::msg)?,
            ),
            index: 2,
        });
    }
    ops.extend(raster_ops);
    if let Some(old) = old_group {
        ops.push(Op::RemoveLayer {
            layer: old.id.into(),
        });
    }
    Ok(LetteringLayout {
        ops,
        preview,
        regions: controls,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_fringe_stops_at_radius_and_respects_local_mask_origin() {
        let mut glyph = GrayImage::new(8, 8);
        glyph.put_pixel(0, 0, image::Luma([255]));
        assert!(has_mask_near(&glyph, -2, 0, 3));
        assert!(has_mask_near(&glyph, 2, 2, 3));
        assert!(!has_mask_near(&glyph, -3, -3, 3));
        assert!(!has_mask_near(&glyph, 4, 0, 3));
        assert!(!has_mask_near(&GrayImage::new(8, 8), 0, 0, 3));
    }
}
