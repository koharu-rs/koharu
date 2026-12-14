//! The ops adding a page's detected parts: panels, balloons, and blocks, each
//! block with its mask.

use std::collections::BTreeMap;

use anyhow::Result;
use image::{GrayImage, Luma, RgbImage, imageops};
use imageproc::{distance_transform::Norm, morphology::dilate};
use koharu_ml::koharu_layout_highres::{Kind, Layout, Lettering, Mask, Typography};
use koharu_ml::yuzumarker_font_detection::Kernel;
use koharu_scene::{Bounds, Op, PageId, Rect, Ref, Rgba, Transform};
use kurbo::{Affine, Point, Shape as _};
use serde_json::{Value, json};

use super::{
    Detection,
    tree::{Node, Part, Tree},
};
use crate::stages::action;

/// A lettering's mask, grown, over the rectangle it covers.
pub(super) type Grown = (Rect, Vec<u8>);

/// How likely each kernel is to be the font of a lettering.
pub(super) type Kernels = BTreeMap<Kernel, f32>;

/// The margins a lettering's font is read under, as shares of its box on
/// each side: YuzuMarker's training crops take 7%, and its reading moves
/// with the margin, so the readings under these are averaged. On Manga109,
/// moving a single crop's 7% to 3% or 12% changed the style placed for 8% of
/// balloon texts, 17% of free texts, and 18% of sound effects, and for 1%,
/// 4%, and 2% with the five averaged.
/// https://github.com/JeffersonQin/YuzuMarker.FontDetection/blob/0a94e165fe2b08d2800b723290eabd120b2d3d58/detector/data.py#L313-L332
const MARGINS: [f32; 5] = [0.0, 0.03, 0.07, 0.12, 0.2];

/// Each lettering's crops, by its index, for reading its font, a sound
/// effect's as well as a text's: its box with each of the `MARGINS` more on
/// each side.
pub(super) fn crops(layout: &Layout, page: &RgbImage) -> Vec<(usize, RgbImage)> {
    let mut crops = Vec::new();
    for (at, lettering) in layout.lettering.iter().enumerate() {
        let [x0, y0, x1, y1] = lettering.bbox;
        for margin in MARGINS {
            let (across, down) = ((x1 - x0) * margin, (y1 - y0) * margin);
            let (left, top) = ((x0 - across).max(0.0) as u32, (y0 - down).max(0.0) as u32);
            let right = ((x1 + across) as u32).min(page.width());
            let bottom = ((y1 + down) as u32).min(page.height());
            if right > left && bottom > top {
                let crop = imageops::crop_imm(page, left, top, right - left, bottom - top);
                crops.push((at, crop.to_image()));
            }
        }
    }
    crops
}

/// Each of the layout's letterings' masks, grown by `dilation` pixels, or
/// `GROW`; `None` for an empty one.
pub(super) fn masks(
    layout: &Layout,
    typography: &[Option<Typography>],
    dilation: Option<u8>,
) -> Vec<Option<Grown>> {
    let grow = dilation.map_or(GROW, u32::from);
    layout
        .lettering
        .iter()
        .enumerate()
        .map(|(at, lettering)| {
            grown(
                &lettering.mask,
                lettering.bbox,
                // Along its lines: a glyph's size, past either end.
                typography[at]
                    .as_ref()
                    .map_or([0.0; 2], |found| match found.vertical {
                        true => [0.0, found.size],
                        false => [found.size, 0.0],
                    }),
                grow,
                &layout
                    .lettering
                    .iter()
                    .enumerate()
                    .filter(|(other, _)| *other != at)
                    .map(|(_, other)| other.bbox)
                    .collect::<Vec<_>>(),
                layout.width,
                layout.height,
            )
        })
        .collect()
}

/// A page's layout with each of its letterings measured: by its index, its
/// typography, how likely each kernel is to be its font, and its mask,
/// grown.
pub(super) struct Measured {
    pub(super) layout: Layout,
    pub(super) typography: Vec<Option<Typography>>,
    pub(super) kernels: Vec<Option<Kernels>>,
    pub(super) masks: Vec<Option<Grown>>,
}

impl Measured {
    /// Lettering `at`'s block, with what detection records of it, and its
    /// mask, which the block takes.
    pub(super) fn block(&mut self, at: usize, model: &str) -> (Value, Option<Grown>) {
        let lettering = &self.layout.lettering[at];
        let typography = self.typography[at].as_ref();
        let detection = Detection {
            score: lettering.score,
            kernels: self.kernels[at]
                .as_ref()
                .map_or_else(BTreeMap::new, rounded),
            stroke: typography.and_then(stroke),
        };
        let layer = recorded(block(lettering, typography), detection, model);
        (layer, self.masks[at].take())
    }
}

/// The ops adding the layout's parts at the top of the page, before the
/// layers left there, with each block's mask; no block for a lettering one of
/// the `kept` boxes holds.
pub(super) fn additions(
    measured: Measured,
    kept: &[kurbo::Rect],
    page: PageId,
    model: &str,
) -> Result<Vec<Op>> {
    let top = Tree::new(&measured.layout, kept).top;
    let mut adding = Adding {
        measured,
        page,
        model,
        ops: Vec::new(),
        labels: 0,
    };
    adding.add(&top, None)?;
    Ok(adding.ops)
}

struct Adding<'a> {
    measured: Measured,
    page: PageId,
    model: &'a str,
    ops: Vec<Op>,
    labels: usize,
}

impl Adding<'_> {
    fn add(&mut self, nodes: &[Node], parent: Option<&str>) -> Result<()> {
        for (index, node) in nodes.iter().enumerate() {
            let label = format!("d{}", self.labels);
            self.labels += 1;
            let scored = |score| Detection {
                score,
                ..Detection::default()
            };
            let layout = &self.measured.layout;
            let (layer, mask) = match node.part {
                Part::Panel(at) => {
                    let panel = &layout.panels[at];
                    let [x0, y0, x1, y1] = panel.bbox.map(f64::from);
                    let outline = kurbo::Rect::new(x0, y0, x1, y1).to_path(0.0).to_svg();
                    let layer = json!({"kind": "panel", "outline": outline});
                    (recorded(layer, scored(panel.score), self.model), None)
                }
                Part::Bubble(at) => {
                    let bubble = &layout.bubbles[at];
                    let layer = json!({"kind": "balloon", "outline": bubble.outline.to_svg()});
                    (recorded(layer, scored(bubble.score), self.model), None)
                }
                Part::Lettering(at) => self.measured.block(at, self.model),
            };
            self.ops.push(serde_json::from_value(json!({
                "op": "add_layer",
                "id": format!("${label}"),
                "page": self.page,
                "parent": parent.map(|parent| format!("${parent}")),
                "index": index,
                "layer": layer,
            }))?);
            if let Some((rect, pixels)) = mask {
                self.ops.push(Op::WritePixels {
                    layer: Ref::try_from(format!("${label}.mask")).map_err(anyhow::Error::msg)?,
                    rect,
                    pixels,
                });
            }
            self.add(&node.children, Some(&label))?;
        }
        Ok(())
    }
}

/// `layer` with its C2PA action and `detection` in its attributes.
fn recorded(mut layer: Value, detection: Detection, model: &str) -> Value {
    let parameters = match detection.kernels.is_empty() {
        true => None,
        // The font model read the kernels beside the detector.
        false => Some(json!({"fonts": "YuzuMarker.FontDetection"})),
    };
    layer["attributes"] = json!({
        "c2pa": {"detection": action("c2pa.created", model, parameters)},
        "koharu": {"detection": detection},
    });
    layer
}

/// The kernels as a block keeps them: to three places, without those under
/// a hundredth, which no choice of lettering reads.
fn rounded(kernels: &Kernels) -> BTreeMap<Kernel, f64> {
    kernels
        .iter()
        .filter(|(_, probability)| **probability >= 0.01)
        .map(|(&kernel, &probability)| (kernel, thousandths(f64::from(probability))))
        .collect()
}

/// A lettering's glyph stroke over its em size, which compares its weight
/// with another's at any size.
fn stroke(typography: &Typography) -> Option<f64> {
    let width = typography.stroke_width?;
    (typography.size > 0.0).then(|| thousandths(f64::from(width / typography.size)))
}

fn thousandths(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// How far a block's mask reaches past its glyph mask unless the settings
/// give a dilation: the clean-up shows only inside the mask, and slivers of
/// letter outlines lie just outside the glyphs.
const GROW: u32 = 3;

/// `mask` inside `bbox`, or within `reach` of it across and down but in none
/// of `others`, grown by `grow` pixels on a `width` by `height` page, and the
/// rectangle it covers; `None` when it's empty. RF-DETR's mask can spill onto
/// a neighbouring lettering, whose translation this block's clean-up would
/// then paint over: on Manga109 pages masks reached 70 pixels into a
/// neighbour's box, and one three glyphs past its own. The checkpoint learned
/// masks cut to their boxes, but a box can stop short of its lines' ends, as
/// one ended inside a trailing ellipsis, whose rest the inpainter then drew
/// back in; so a mask reaches a glyph past the ends, though not past the
/// sides, where a neighbour's lines stand, nor into another box.
fn grown(
    mask: &Mask,
    bbox: [f32; 4],
    reach: [f32; 2],
    grow: u32,
    others: &[[f32; 4]],
    width: u32,
    height: u32,
) -> Option<Grown> {
    if mask.width == 0 || mask.height == 0 {
        return None;
    }
    let within = |[left, top, right, bottom]: [f32; 4], [across, down]: [f32; 2], (x, y)| {
        (left - across..=right + across).contains(&x) && (top - down..=bottom + down).contains(&y)
    };
    let inside = |x: u32, y: u32| {
        let at = ((mask.x + x) as f32 + 0.5, (mask.y + y) as f32 + 0.5);
        within(bbox, [0.0; 2], at)
            || (within(bbox, reach, at) && !others.iter().any(|other| within(*other, [0.0; 2], at)))
    };
    let mut canvas = GrayImage::new(mask.width + 2 * grow, mask.height + 2 * grow);
    for (at, &value) in mask.pixels.iter().enumerate() {
        let (x, y) = (at as u32 % mask.width, at as u32 / mask.width);
        if inside(x, y) {
            canvas.put_pixel(x + grow, y + grow, Luma([value]));
        }
    }
    let canvas = dilate(&canvas, Norm::LInf, grow as u8);
    // The canvas's corner on the page, and the part of it on the page.
    let (left, top) = (
        i64::from(mask.x) - i64::from(grow),
        i64::from(mask.y) - i64::from(grow),
    );
    let (x0, y0) = (left.max(0), top.max(0));
    let x1 = (left + i64::from(canvas.width())).min(i64::from(width));
    let y1 = (top + i64::from(canvas.height())).min(i64::from(height));
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let rect = Rect {
        x: x0 as i32,
        y: y0 as i32,
        width: (x1 - x0) as u32,
        height: (y1 - y0) as u32,
    };
    let pixels = (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .map(|(x, y)| canvas.get_pixel((x - left) as u32, (y - top) as u32).0[0])
        .collect();
    Some((rect, pixels))
}

/// A block whose source is the lettering: its box turned back by its tilt,
/// and the turn, in its direction, at its size, its ink as its fill and its
/// outline as its stroke.
fn block(lettering: &Lettering, typography: Option<&Typography>) -> Value {
    let [x0, y0, x1, y1] = lettering.bbox;
    let (vertical, tilt) = typography.map_or((y1 - y0 > x1 - x0, 0.0), |found| {
        (found.vertical, found.tilt)
    });
    let (bounds, transform) = turned(lettering.bbox, tilt);
    let opaque = |color: [u8; 3]| {
        let [red, green, blue] = color.map(|channel| f32::from(channel) / 255.0);
        Rgba([red, green, blue, 1.0])
    };
    let fill = typography.and_then(|found| found.ink).map(opaque);
    let outline = typography.and_then(|found| found.outline);
    let stroke = outline.map(|outline| opaque(outline.color));
    json!({
        "kind": "block",
        "role": match lettering.kind {
            Kind::Text => "text",
            Kind::Onomatopoeia => "sfx",
        },
        "source": {
            "frame": {"box": {"bounds": bounds}},
            "direction": if vertical { "vertical" } else { "horizontal" },
            "transform": transform,
            "style": {"chars": {
                "size": typography.map(|found| found.size),
                "fill": fill,
                "stroke": stroke,
                "stroke_width": outline.map(|outline| outline.width),
            }},
        },
    })
}

/// The box that, turned by `tilt` degrees clockwise about its centre, `bbox`
/// bounds, and that turn; `bbox` itself, unturned, when no box does.
fn turned(bbox: [f32; 4], tilt: f32) -> (Bounds, Transform) {
    let [x0, y0, x1, y1] = bbox.map(f64::from);
    let (width, height) = (x1 - x0, y1 - y0);
    let unturned = (
        Bounds {
            x: x0,
            y: y0,
            width,
            height,
        },
        Transform::default(),
    );
    let angle = f64::from(tilt).to_radians();
    let (sin, cos) = angle.sin_cos();
    // Tilts are within ±45°, where cos² − sin² is positive.
    let turn = cos * cos - sin * sin;
    let (inner_width, inner_height) = (
        (width * cos.abs() - height * sin.abs()) / turn,
        (height * cos.abs() - width * sin.abs()) / turn,
    );
    if tilt == 0.0 || turn <= f64::EPSILON || inner_width < 1.0 || inner_height < 1.0 {
        return unturned;
    }
    let centre = Point::new((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    (
        Bounds {
            x: centre.x - inner_width / 2.0,
            y: centre.y - inner_height / 2.0,
            width: inner_width,
            height: inner_height,
        },
        // Clockwise on the page, whose y runs down.
        Transform::from(Affine::rotate_about(angle, centre)),
    )
}

#[cfg(test)]
mod tests {
    use anyhow::Context as _;

    use super::*;

    #[test]
    fn a_mask_grows_past_its_glyphs_within_the_page() -> anyhow::Result<()> {
        // One pixel at the page's corner, and one in the middle.
        let corner = Mask {
            x: 0,
            y: 1,
            width: 1,
            height: 1,
            pixels: vec![255],
        };
        let (rect, pixels) = grown(
            &corner,
            [0.0, 0.0, 100.0, 100.0],
            [0.0; 2],
            GROW,
            &[],
            100,
            100,
        )
        .context("a mask")?;
        assert_eq!((rect.x, rect.y, rect.width, rect.height), (0, 0, 4, 5));
        assert!(pixels.iter().all(|&value| value == 255));
        let middle = Mask {
            x: 50,
            y: 50,
            width: 1,
            height: 1,
            pixels: vec![255],
        };
        let (rect, pixels) = grown(
            &middle,
            [0.0, 0.0, 100.0, 100.0],
            [0.0; 2],
            GROW,
            &[],
            100,
            100,
        )
        .context("a mask")?;
        assert_eq!((rect.x, rect.y, rect.width, rect.height), (47, 47, 7, 7));
        assert_eq!(pixels.iter().filter(|&&value| value == 255).count(), 49);
        Ok(())
    }

    #[test]
    fn a_mask_reaches_a_glyph_past_its_lines_ends_only() -> anyhow::Result<()> {
        // Three pixels on a row: in the box from 0 to 10, 4 past its right
        // edge, and 15 past it.
        let spilled = Mask {
            x: 5,
            y: 5,
            width: 21,
            height: 1,
            pixels: (0..21)
                .map(|at| if matches!(at, 0 | 9 | 20) { 255 } else { 0 })
                .collect(),
        };
        // The pixels each grows to on the row, reaching `reach` with
        // `others` beside the box.
        let covered = |reach: [f32; 2], others: &[[f32; 4]]| -> anyhow::Result<Vec<i32>> {
            let (rect, pixels) = grown(
                &spilled,
                [0.0, 0.0, 10.0, 10.0],
                reach,
                GROW,
                others,
                100,
                100,
            )
            .context("a mask")?;
            Ok((0..rect.width as i32)
                .filter(|&x| pixels[(GROW * rect.width) as usize + x as usize] == 255)
                .map(|x| rect.x + x)
                .collect())
        };
        // Horizontal lines of glyphs 5 across end at the right edge: the
        // pixel 4 past it stays, each grown 3.
        let both: Vec<i32> = (2..=8).chain(11..=17).collect();
        assert_eq!(covered([5.0, 0.0], &[])?, both);
        // Vertical lines have their side there, where a neighbour's stand.
        let own: Vec<i32> = (2..=8).collect();
        assert_eq!(covered([0.0, 5.0], &[])?, own);
        // And no mask reaches into another lettering's box.
        assert_eq!(covered([5.0, 0.0], &[[12.0, 0.0, 30.0, 10.0]])?, own);
        Ok(())
    }

    #[test]
    fn a_tilted_box_turns_back_to_the_box_it_bounds() {
        // A 100 by 20 box turned by 10° about (60, 40).
        let (sin, cos) = 10f64.to_radians().sin_cos();
        let (width, height) = (100.0 * cos + 20.0 * sin, 100.0 * sin + 20.0 * cos);
        let bbox = [
            60.0 - width / 2.0,
            40.0 - height / 2.0,
            60.0 + width / 2.0,
            40.0 + height / 2.0,
        ]
        .map(|value| value as f32);
        let (bounds, Transform([[a, b, _], [d, e, _]])) = turned(bbox, 10.0);
        assert!((bounds.width - 100.0).abs() < 0.01 && (bounds.height - 20.0).abs() < 0.01);
        assert!((a - cos).abs() < 1e-9 && (b + sin).abs() < 1e-9);
        assert!((d - sin).abs() < 1e-9 && (e - cos).abs() < 1e-9);
    }
}
