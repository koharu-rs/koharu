//! The brush tools, draw, eraser, remove, and clone stamp: a stroke's
//! outline, which the preview and the coverage both fill, and paint, copies,
//! and erasure on a raster's straight-alpha pixels.

use std::f64::consts::TAU;

use image::{RgbaImage, imageops};
use koharu_renderer::Frame;
use koharu_scene::{Content, Edit, Layer, LayerId, Op, Page, PixelFormat, Raster, Rect, Ref, Rgba};
use kurbo::{Affine, Arc, BezPath, Circle, Point, Shape as _, Size, Vec2};
use vello_cpu::{Pixmap, RenderContext, Resources, color::palette::css::WHITE};

use super::added_at;
use crate::{
    Effect, Notice, Stamp, Tool,
    draw::overlay::Overlay,
    gesture::{Context, Gesture, GestureLook, Press},
    view::Sample,
};

/// How closely a stroke's outline follows its round caps and joins, in page
/// pixels.
const TOLERANCE: f64 = 0.1;

/// Where the clone stamp copies from: the page point an Alt-click set, and,
/// with Aligned on, the offset the first stroke after it took, which later
/// strokes keep, as Photoshop's does.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Source {
    at: Point,
    kept: Option<Vec2>,
}

impl Source {
    pub fn new(at: Point) -> Self {
        Self { at, kept: None }
    }

    /// The offset from a point a stroke starting at `at` paints to the point
    /// it copies: the kept one with Aligned on, else from `at` to the
    /// source, in whole pixels, so a copy is never resampled.
    fn offset(&self, at: Point, stamp: Stamp) -> Vec2 {
        (self.kept.filter(|_| stamp.aligned)).unwrap_or_else(|| (self.at - at).round())
    }

    /// Keeps the offset of `stroke`, the first since the source was set, for
    /// every later stroke while Aligned is on.
    pub fn started(&mut self, stroke: &Stroke, stamp: Stamp) {
        if let Some(cloning) = &stroke.cloning
            && stamp.aligned
        {
            self.kept.get_or_insert(cloning.offset);
        }
    }
}

/// A brush tool's press starts a stroke onto the one selected raster,
/// clean-up, or mask, as Photoshop's paint the active layer; for the clone
/// stamp, a selected block means its clean-up, the one picture a block holds.
/// With none selected, the draw tool's goes onto a new raster, the remove
/// tool's and the clone stamp's repair the layers that show under it, and the
/// eraser's brings the scan back.
pub(crate) fn press(cx: &Context, tool: Tool, sample: Sample) -> Press {
    let selected = cx
        .selection
        .single()
        .map(|layer| match cx.snapshot.layer(layer) {
            Some(Layer {
                content: Content::Block(block),
                ..
            }) if tool == Tool::CloneStamp => block.cleanup.id,
            _ => layer,
        });
    // A mask takes no colours, which the remove tool's result and the clone
    // stamp's copy are.
    let colored = matches!(tool, Tool::Remove | Tool::CloneStamp);
    let target = selected.filter(|&layer| {
        cx.snapshot
            .writable(layer)
            .is_some_and(|(_, format)| !colored || format == PixelFormat::Rgba8)
    });
    let cloning = match tool {
        Tool::CloneStamp => {
            let Some(source) = cx.source else {
                return Press::answers(vec![Effect::Notice(Notice::CloneNeedsSource)]);
            };
            let frame = cx.snapshot.frame();
            Some(Cloning {
                page: frame.unlettered(),
                offset: source.offset(sample.page, cx.stamp),
                over: target.map_or_else(|| frame.lettering(), |target| frame.above(target)),
            })
        }
        _ => None,
    };
    let points = vec![sample];
    Press::starts(Gesture::Stroke(Stroke {
        tool,
        outline: outline(&points, cx.brush.diameter),
        points,
        target,
        cloning,
    }))
}

/// A brush stroke through the pointer's samples, onto `target` or, with none,
/// where its tool paints then.
pub(crate) struct Stroke {
    tool: Tool,
    /// One a page point: a sample where the last one was adds none.
    points: Vec<Sample>,
    target: Option<LayerId>,
    /// The points' outline, expanded again only when a point arrives.
    outline: BezPath,
    cloning: Option<Cloning>,
}

/// What a clone stamp stroke copies, and what its preview shows over it.
struct Cloning {
    /// The page as drawn without its lettering.
    page: Frame,
    /// From a point the stroke paints to the point it copies.
    offset: Vec2,
    /// What draws over the stroke's target, or with none, the lettering, which
    /// the preview draws over the copy, as it will be once the copy lands
    /// under it.
    over: Frame,
}

impl Stroke {
    pub fn moved(&mut self, cx: &Context, samples: &[Sample]) -> Vec<Effect> {
        let before = self.points.len();
        for &sample in samples {
            if self
                .points
                .last()
                .is_none_or(|last| last.page != sample.page)
            {
                self.points.push(sample);
            }
        }
        if self.points.len() != before {
            self.outline = outline(&self.points, cx.brush.diameter);
        }
        Vec::new()
    }

    /// The remove tool's inpaint request, or the draw tool's, the eraser's, or
    /// the clone stamp's edit.
    pub fn finish(self, cx: &Context) -> anyhow::Result<Vec<Effect>> {
        let page = cx.snapshot.page().id;
        let Some((rect, coverage)) = coverage(&self.outline, cx.snapshot.size()) else {
            return Ok(Vec::new());
        };
        if self.tool == Tool::Remove {
            return Ok(vec![Effect::Inpaint {
                page,
                layer: self.target,
                rect,
                mask: coverage,
            }]);
        }
        self.stroked(cx, rect, &coverage)
    }

    pub fn preview(&self, cx: &Context, overlay: &mut Overlay) -> anyhow::Result<()> {
        if let Some(cloning) = &self.cloning {
            overlay.through(&self.outline, &cloning.page, -cloning.offset)?;
            overlay.through(&self.outline, &cloning.over, Vec2::ZERO)?;
            if let Some(last) = self.points.last() {
                overlay.crosshair(last.page + cloning.offset);
            }
            return Ok(());
        }
        // A mask takes coverage, not colour.
        let colored = self
            .target
            .and_then(|layer| cx.snapshot.writable(layer))
            .is_none_or(|(_, format)| format == PixelFormat::Rgba8);
        let tint = match self.tool {
            Tool::Draw if colored => cx.brush.color,
            _ => {
                let Rgba([r, g, b, _]) = cx.colors.selection;
                Rgba([r, g, b, 0.4])
            }
        };
        overlay.fill(&self.outline, tint);
        Ok(())
    }

    pub fn look(&self) -> GestureLook {
        GestureLook::Stroke {
            points: self.points.len(),
            last: self.points.last().map(|last| last.page).unwrap_or_default(),
        }
    }

    /// A paint, copy, or erase stroke's coverage over the page pixels `rect`
    /// as one edit. Painting with no target adds a raster at the top of the
    /// page, selected.
    fn stroked(&self, cx: &Context, rect: Rect, coverage: &[u8]) -> anyhow::Result<Vec<Effect>> {
        let label = match self.tool {
            Tool::Draw => "paint",
            Tool::CloneStamp => "clone_stamp",
            _ => "erase",
        };
        let mut created = None;
        let ops = match (self.target, self.tool) {
            (Some(layer), _) => Vec::from_iter(self.written(cx, layer, rect, coverage)?),
            (None, Tool::Draw) => {
                let page = cx.snapshot.page();
                let pixels = paint(rect, coverage, cx.brush.color);
                let (id, ops) = raster(page, page.layers.len(), rect, pixels);
                created = Some(id);
                ops.into()
            }
            (None, Tool::CloneStamp) => self.repaired(cx, rect, coverage)?,
            (None, _) => self.uncleaned(cx, rect, coverage)?,
        };
        if ops.is_empty() {
            return Ok(match self.tool {
                Tool::Eraser => vec![Effect::Notice(Notice::EraserNeedsRaster)],
                _ => Vec::new(),
            });
        }
        let edit = Effect::Edit(Edit {
            label: label.to_owned(),
            ops,
        });
        Ok(std::iter::once(edit)
            .chain(created.map(|id| Effect::Selection(vec![id])))
            .collect())
    }

    /// The stroke on `layer`, a raster, a clean-up, or a mask, read and
    /// composited in its own coordinates; none on one no brush can write to.
    /// A mask takes coverage on an alpha scale, as Clip Studio Paint's does:
    /// a stroke of any colour uncovers the clean-up, and the eraser hides it.
    fn written(
        &self,
        cx: &Context,
        layer: LayerId,
        rect: Rect,
        coverage: &[u8],
    ) -> anyhow::Result<Option<Op>> {
        let Some((offset, format)) = cx.snapshot.writable(layer) else {
            return Ok(None);
        };
        let own = rect.within(offset);
        let mut pixels = cx.session.lock().pixels(layer, own)?;
        match (self.tool, format) {
            (Tool::Draw, PixelFormat::Rgba8) => {
                pixels = over(pixels, own, &paint(rect, coverage, cx.brush.color))?;
            }
            (Tool::Draw, PixelFormat::Gray8) => {
                uncovered(&mut pixels, coverage, cx.brush.color.0[3]);
            }
            (Tool::CloneStamp, _) => pixels = over(pixels, own, &self.copied(rect, coverage)?)?,
            _ => erased(&mut pixels, coverage, format),
        }
        Ok(Some(Op::WritePixels {
            layer: Ref::from(layer),
            rect: own,
            pixels,
        }))
    }

    /// The clone stamp's copy on the layers that show under the stroke, each
    /// where it does, as the remove tool's result goes: it shows under the
    /// lettering and covers none. Where only the scan shows, it goes on the
    /// page's bottom raster, or a new one.
    fn repaired(&self, cx: &Context, rect: Rect, coverage: &[u8]) -> anyhow::Result<Vec<Op>> {
        let page = cx.snapshot.page();
        let frame = cx.snapshot.frame();
        let mut ops = Vec::new();
        for (layer, share) in frame.shares(rect, coverage, page.bottom_raster())? {
            match layer {
                Some(layer) => ops.extend(self.written(cx, layer, rect, &share)?),
                None => ops.extend(raster(page, 0, rect, self.copied(rect, &share)?).1),
            }
        }
        Ok(ops)
    }

    /// The eraser's stroke taken out of what cleans the scan under it: the
    /// masks of the clean-ups that show, which stay so when inpainting runs
    /// again, and the page's bottom raster; none where neither holds any.
    fn uncleaned(&self, cx: &Context, rect: Rect, coverage: &[u8]) -> anyhow::Result<Vec<Op>> {
        let page = cx.snapshot.page();
        let blocks = cx.snapshot.project().blocks(page.id)?;
        let masks = blocks
            .iter()
            .filter(|(_, block)| cx.snapshot.writable(block.cleanup.id).is_some())
            .map(|(_, block)| block.mask.id);
        let mut ops = Vec::new();
        for layer in masks.chain(page.bottom_raster()) {
            let Some((offset, format)) = cx.snapshot.writable(layer) else {
                continue;
            };
            let own = rect.within(offset);
            let held = cx.session.lock().pixels(layer, own)?;
            let mut pixels = held.clone();
            erased(&mut pixels, coverage, format);
            if pixels != held {
                ops.push(Op::WritePixels {
                    layer: Ref::from(layer),
                    rect: own,
                    pixels,
                });
            }
        }
        Ok(ops)
    }

    /// The clone stamp's copy for the page pixels `rect`: what lies its
    /// offset away, as opaque as `coverage` says of it, and nothing from off
    /// the page.
    fn copied(&self, rect: Rect, coverage: &[u8]) -> anyhow::Result<RgbaImage> {
        let cloning = (self.cloning.as_ref())
            .ok_or_else(|| anyhow::anyhow!("a clone stamp stroke copies a page"))?;
        let from = kurbo::Rect::from(rect) + cloning.offset;
        let mut copy = cloning.page.rasterize_rect(from)?;
        for (pixel, &covered) in copy.pixels_mut().zip(coverage) {
            let alpha = u16::from(pixel.0[3]) * u16::from(covered);
            pixel.0[3] = ((alpha + 127) / 255) as u8;
        }
        Ok(copy)
    }
}

/// A new raster at `index` of `page`, holding `pixels` over `rect`: its id,
/// and the ops adding it.
fn raster(page: &Page, index: usize, rect: Rect, pixels: RgbaImage) -> (LayerId, [Op; 2]) {
    let (id, add) = added_at(page, None, index, Content::Raster(Raster::default()));
    let write = Op::WritePixels {
        layer: Ref::from(id),
        rect,
        pixels: pixels.into_raw(),
    };
    (id, [add, write])
}

/// A round stroke through `points`, each as wide as its pressure's share of
/// `diameter`, as the outline it fills; a single point is a dot. Each step is
/// the hull of the discs at its ends, which at one width is a stroke with
/// round caps and joins, and every piece winds as kurbo's circles do, so a
/// nonzero fill joins them where they overlap.
fn outline(points: &[Sample], diameter: f64) -> BezPath {
    let disc = |sample: &Sample| Circle::new(sample.page, diameter * 0.5 * sample.pressure);
    let mut path = BezPath::new();
    match points {
        [point] => path.extend(disc(point).path_elements(TOLERANCE)),
        _ => {
            for step in points.windows(2) {
                hull(&mut path, disc(&step[0]), disc(&step[1]));
            }
        }
    }
    path
}

/// The convex hull of two discs: their outer tangents, joined by the arc of
/// each disc away from the other; the larger disc alone when it holds the
/// other.
fn hull(path: &mut BezPath, from: Circle, to: Circle) {
    let step = to.center - from.center;
    let length = step.hypot();
    if length <= (to.radius - from.radius).abs() {
        let larger = if from.radius >= to.radius { from } else { to };
        return path.extend(larger.path_elements(TOLERANCE));
    }
    // The tangents touch each disc this far either side of the step's
    // heading.
    let heading = step.atan2();
    let spread = ((from.radius - to.radius) / length).acos();
    let right = Vec2::from_angle(heading - spread);
    let left = Vec2::from_angle(heading + spread);
    let arc = |disc: Circle, start: f64, sweep: f64| {
        let radii = (disc.radius, disc.radius);
        Arc::new(disc.center, radii, start, sweep, 0.0).append_iter(TOLERANCE)
    };
    path.move_to(from.center + right * from.radius);
    path.line_to(to.center + right * to.radius);
    path.extend(arc(to, heading - spread, 2.0 * spread));
    path.line_to(from.center + left * from.radius);
    path.extend(arc(from, heading + spread, TAU - 2.0 * spread));
    path.close_path();
}

/// `outline`'s antialiased 8-bit coverage over the page pixels it touches.
pub(crate) fn coverage(outline: &BezPath, page: Size) -> Option<(Rect, Vec<u8>)> {
    let rect = Rect::covering(
        outline.bounding_box(),
        page.width as u32,
        page.height as u32,
    )?;
    let (width, height) = (
        u16::try_from(rect.width).ok()?,
        u16::try_from(rect.height).ok()?,
    );
    let mut context = RenderContext::new(width, height);
    context.set_transform(Affine::translate((-f64::from(rect.x), -f64::from(rect.y))));
    context.set_paint(WHITE);
    context.fill_path(outline);
    context.flush();
    let mut pixmap = Pixmap::new(width, height);
    context.render(&mut pixmap, &mut Resources::new());
    Some((rect, pixmap.data().iter().map(|pixel| pixel.a).collect()))
}

/// The brush's `color` over `rect`, as opaque as `coverage` says of it.
fn paint(rect: Rect, coverage: &[u8], Rgba([r, g, b, a]): Rgba) -> RgbaImage {
    let [r, g, b] = [r, g, b].map(|channel| (channel * 255.0).round() as u8);
    let pixels = coverage
        .iter()
        .flat_map(|&covered| [r, g, b, (f32::from(covered) * a).round() as u8])
        .collect();
    RgbaImage::from_raw(rect.width, rect.height, pixels).expect("coverage covers `rect`")
}

/// A raster's RGBA `pixels` over `own`, in its own coordinates, with `top`
/// composited over them.
fn over(pixels: Vec<u8>, own: Rect, top: &RgbaImage) -> anyhow::Result<Vec<u8>> {
    let mut under = RgbaImage::from_raw(own.width, own.height, pixels)
        .ok_or_else(|| anyhow::anyhow!("a raster's pixels are RGBA"))?;
    imageops::overlay(&mut under, top, 0, 0);
    Ok(under.into_raw())
}

/// `pixels` with their last channel, a raster's alpha or a mask's grey, taken
/// away where `coverage` says.
fn erased(pixels: &mut [u8], coverage: &[u8], format: PixelFormat) {
    let bytes = match format {
        PixelFormat::Rgba8 => 4,
        PixelFormat::Gray8 => 1,
    };
    for (pixel, &covered) in pixels.chunks_exact_mut(bytes).zip(coverage) {
        let kept = 1.0 - f32::from(covered) / 255.0;
        pixel[bytes - 1] = (f32::from(pixel[bytes - 1]) * kept).round() as u8;
    }
}

/// A mask's grey `pixels` raised toward white where `coverage` says, as
/// opaque as the brush's `alpha`.
fn uncovered(pixels: &mut [u8], coverage: &[u8], alpha: f32) {
    for (pixel, &covered) in pixels.iter_mut().zip(coverage) {
        let added = f32::from(covered) / 255.0 * alpha;
        let grey = f32::from(*pixel);
        *pixel = (grey + (255.0 - grey) * added).round() as u8;
    }
}
