//! The brush tools, draw, eraser, remove, and clone stamp: a stroke's
//! outline, which the preview and the coverage both fill, and paint, copies,
//! and erasure on a raster's straight-alpha pixels.

use std::f64::consts::TAU;

use image::{RgbaImage, imageops};
use koharu_renderer::Frame;
use koharu_scene::{Content, Edit, Layer, LayerId, Op, PixelFormat, Raster, Ref, Rgba};
use kurbo::{Affine, Arc, BezPath, Circle, Point, Shape as _, Size, Vec2};
use vello_cpu::{Pixmap, RenderContext, Resources, color::palette::css::WHITE};

use super::added;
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

/// A brush tool's press starts a stroke: the draw tool's and the remove
/// tool's onto the one selected raster or a new one, the eraser's and the
/// clone stamp's onto the one selected. The clone stamp paints only the
/// selected layer, as Photoshop's does, a selected block meaning its
/// clean-up, the one picture a block holds.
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
    let notice = |notice| Press::answers(vec![Effect::Notice(notice)]);
    if tool == Tool::Eraser && target.is_none() {
        return notice(Notice::EraserNeedsRaster);
    }
    let cloning = match tool {
        Tool::CloneStamp => {
            let Some(source) = cx.source else {
                return notice(Notice::CloneNeedsSource);
            };
            let Some(target) = target else {
                return notice(Notice::CloneNeedsLayer);
            };
            let frame = cx.snapshot.frame();
            Some(Cloning {
                page: frame.unlettered(),
                offset: source.offset(sample.page, cx.stamp),
                over: frame.above(target),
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

/// A brush stroke through the pointer's samples, onto `target` or, for the
/// draw tool and the remove tool with none, a new raster.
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
    /// What draws over the stroke's target, which the preview draws over the
    /// copy, as it will be once the copy lands under it.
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

    /// The remove tool's inpaint request, with the raster it adds when it has
    /// none, or the draw tool's, the eraser's, or the clone stamp's edit.
    pub fn finish(self, cx: &Context) -> anyhow::Result<Vec<Effect>> {
        let page = cx.snapshot.page().id;
        let Some((rect, coverage)) = coverage(&self.outline, cx.snapshot.size()) else {
            return Ok(Vec::new());
        };
        if self.tool == Tool::Remove {
            let mut effects = Vec::new();
            let layer = self.target.unwrap_or_else(|| {
                // Added at once, so a stroke made while this one is redrawn
                // goes onto it too.
                let raster = Content::Raster(Raster::default());
                let (id, add) = added(cx.snapshot.page(), None, raster);
                let edit = Edit {
                    label: "add_layer".to_owned(),
                    ops: vec![add],
                };
                effects = vec![Effect::Edit(edit), Effect::Selection(vec![id])];
                id
            });
            effects.push(Effect::Inpaint {
                page,
                layer,
                rect,
                mask: coverage,
            });
            return Ok(effects);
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
    /// as one write to its raster, clean-up, or mask, read and composited in
    /// its own coordinates; painting with no target adds a raster at the top
    /// of the page, selected. A mask takes coverage on an alpha scale, as
    /// Clip Studio Paint's does: a stroke of any colour uncovers the
    /// clean-up, and the eraser hides it.
    fn stroked(
        &self,
        cx: &Context,
        rect: koharu_scene::Rect,
        coverage: &[u8],
    ) -> anyhow::Result<Vec<Effect>> {
        let label = match self.tool {
            Tool::Draw => "paint",
            Tool::CloneStamp => "clone_stamp",
            _ => "erase",
        };
        let target = self
            .target
            .and_then(|layer| Some((layer, cx.snapshot.writable(layer)?)));
        let (ops, created) = match target {
            Some((layer, (offset, format))) => {
                let own = koharu_scene::Rect {
                    x: rect.x - offset.x,
                    y: rect.y - offset.y,
                    ..rect
                };
                let mut pixels = cx.session.lock().pixels(layer, own)?;
                match (self.tool, format) {
                    (Tool::Draw, PixelFormat::Rgba8) => {
                        pixels = over(pixels, own, &paint(rect, coverage, cx.brush.color))?;
                    }
                    (Tool::Draw, PixelFormat::Gray8) => {
                        uncovered(&mut pixels, coverage, cx.brush.color.0[3]);
                    }
                    (Tool::CloneStamp, _) => {
                        pixels = over(pixels, own, &self.copied(rect, coverage)?)?
                    }
                    (_, PixelFormat::Rgba8) => erased(&mut pixels, coverage, 4),
                    (_, PixelFormat::Gray8) => erased(&mut pixels, coverage, 1),
                }
                let write = Op::WritePixels {
                    layer: Ref::from(layer),
                    rect: own,
                    pixels,
                };
                (vec![write], None)
            }
            None if self.tool == Tool::Draw => {
                let pixels = paint(rect, coverage, cx.brush.color).into_raw();
                let raster = Content::Raster(Raster::default());
                let (id, add) = added(cx.snapshot.page(), None, raster);
                let write = Op::WritePixels {
                    layer: Ref::from(id),
                    rect,
                    pixels,
                };
                (vec![add, write], Some(id))
            }
            None => return Ok(Vec::new()),
        };
        let edit = Effect::Edit(Edit {
            label: label.to_owned(),
            ops,
        });
        Ok(std::iter::once(edit)
            .chain(created.map(|id| Effect::Selection(vec![id])))
            .collect())
    }

    /// The clone stamp's copy for the page pixels `rect`: what lies its
    /// offset away, as opaque as `coverage` says of it, and nothing from off
    /// the page.
    fn copied(&self, rect: koharu_scene::Rect, coverage: &[u8]) -> anyhow::Result<RgbaImage> {
        let cloning = (self.cloning.as_ref())
            .ok_or_else(|| anyhow::anyhow!("a clone stamp stroke copies a page"))?;
        let corner = Point::new(f64::from(rect.x), f64::from(rect.y)) + cloning.offset;
        let size = (f64::from(rect.width), f64::from(rect.height));
        let from = kurbo::Rect::from_origin_size(corner, size);
        let mut copy = cloning.page.rasterize_rect(from)?;
        for (pixel, &covered) in copy.pixels_mut().zip(coverage) {
            let alpha = u16::from(pixel.0[3]) * u16::from(covered);
            pixel.0[3] = ((alpha + 127) / 255) as u8;
        }
        Ok(copy)
    }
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
pub(crate) fn coverage(outline: &BezPath, page: Size) -> Option<(koharu_scene::Rect, Vec<u8>)> {
    let rect = koharu_scene::Rect::covering(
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
fn paint(rect: koharu_scene::Rect, coverage: &[u8], Rgba([r, g, b, a]): Rgba) -> RgbaImage {
    let [r, g, b] = [r, g, b].map(|channel| (channel * 255.0).round() as u8);
    let pixels = coverage
        .iter()
        .flat_map(|&covered| [r, g, b, (f32::from(covered) * a).round() as u8])
        .collect();
    RgbaImage::from_raw(rect.width, rect.height, pixels).expect("coverage covers `rect`")
}

/// A raster's RGBA `pixels` over `own`, in its own coordinates, with `top`
/// composited over them.
fn over(pixels: Vec<u8>, own: koharu_scene::Rect, top: &RgbaImage) -> anyhow::Result<Vec<u8>> {
    let mut under = RgbaImage::from_raw(own.width, own.height, pixels)
        .ok_or_else(|| anyhow::anyhow!("a raster's pixels are RGBA"))?;
    imageops::overlay(&mut under, top, 0, 0);
    Ok(under.into_raw())
}

/// `pixels`, `bytes` to a pixel, with their last channel, a raster's alpha
/// or a mask's grey, taken away where `coverage` says.
fn erased(pixels: &mut [u8], coverage: &[u8], bytes: usize) {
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
