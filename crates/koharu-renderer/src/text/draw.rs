//! A text layout drawn: its glyph runs filled, over their strokes, with the
//! bold and slant their faces lack, through an affine or a perspective.

use anyhow::Result;
use koharu_scene::Projection;
use kurbo::{Affine, BezPath, Join, Point, Rect, Stroke, StrokeOpts};
use vello_gpu::{
    PaintType,
    peniko::{Color, Fill, Gradient},
};

use super::{TextLayout, TextRun, arrange::GlyphRun};
use crate::Drawing;

/// How far a perspective's curves may stray from their glyphs' when it
/// flattens them, in output pixels.
const TOLERANCE: f64 = 0.1;

/// Draws `layout`'s glyph runs onto `drawing` through `map`, its strokes too
/// when `strokes` says so. Strokes draw first, under every fill, as
/// Photoshop draws an Outside stroke under its type: as the glyphs grown by
/// the stroke's width with round joins. Through an affine the glyphs draw as
/// glyph runs; through a perspective, which vello_gpu can't draw through,
/// as their outlines placed as glifo places them, grown and stroked there,
/// and then mapped. A glyph that reaches the horizon draws nothing.
#[derive(Clone, Copy)]
enum Pass {
    Shadow,
    OuterStroke,
    Stroke,
    Fill,
}

pub(crate) fn draw(
    drawing: &mut Drawing,
    layout: &TextLayout,
    map: Projection,
    strokes: bool,
) -> Result<()> {
    // A perspective's outlines draw already mapped to output pixels, filled
    // nonzero as glyphs are, flattened to `tolerance` in the text's units.
    let tolerance = match map.affine() {
        Some(transform) => {
            drawing.scene.set_transform(transform);
            None
        }
        None => {
            drawing.scene.set_transform(Affine::IDENTITY);
            drawing.scene.set_fill_rule(Fill::NonZero);
            Some(tolerance(layout, map))
        }
    };
    let passes: &[Pass] = if strokes {
        &[Pass::Shadow, Pass::OuterStroke, Pass::Stroke, Pass::Fill]
    } else {
        &[Pass::Fill]
    };
    for &pass in passes {
        for (glyphs, run) in runs(layout) {
            match pass {
                Pass::Shadow => {
                    let Some(shadow) = run.shadow else { continue };
                    let inner_w = run.stroke.map_or(0.0, |(_, width)| f64::from(width));
                    let outer_w = run.outer_stroke.map_or(0.0, |(_, width)| f64::from(width));
                    let grow = f64::from(glyphs.font.growth(run.size)) + inner_w + outer_w;
                    let stroke =
                        (grow > 0.0).then(|| Stroke::new(2.0 * grow).with_join(Join::Round));
                    let taps: &[(f64, f64, f32)] = if shadow.blur <= 0.5 {
                        &[(0.0, 0.0, 1.0)]
                    } else {
                        let r = f64::from(shadow.blur) * 0.65;
                        &[
                            (0.0, 0.0, 0.36),
                            (-r, 0.0, 0.16),
                            (r, 0.0, 0.16),
                            (0.0, -r, 0.16),
                            (0.0, r, 0.16),
                        ]
                    };
                    let color = Color::from(shadow.color);
                    let base_alpha = color.components[3];
                    for &(jx, jy, weight) in taps {
                        let ox = f64::from(shadow.offset[0]) + jx;
                        let oy = f64::from(shadow.offset[1]) + jy;
                        let alpha = (base_alpha * weight).clamp(0.0, 1.0);
                        if alpha <= 0.001 {
                            continue;
                        }
                        let shift = Affine::translate((ox, oy));
                        if let Some(transform) = map.affine() {
                            drawing.scene.set_transform(transform * shift);
                        }
                        let layered = stroke.is_some() && alpha < 1.0;
                        if layered {
                            drawing.scene.push_opacity_layer(alpha);
                        }
                        let tap_paint = match layered {
                            true => color.with_alpha(1.0),
                            false => color.with_alpha(alpha),
                        };
                        drawing.scene.set_paint(tap_paint);
                        match tolerance {
                            None => drawing.glyphs(
                                font_ref(glyphs),
                                run.size,
                                glyphs.turn(),
                                stroke.clone(),
                                &glyphs.glyphs,
                            ),
                            Some(tolerance) => {
                                let (fills, strokes) = projected_shifted(
                                    glyphs,
                                    run.size,
                                    stroke.clone(),
                                    map,
                                    shift,
                                    tolerance,
                                );
                                for shape in
                                    [fills, strokes].iter().filter(|shape| !shape.is_empty())
                                {
                                    drawing.scene.fill_path(shape);
                                }
                            }
                        }
                        if layered {
                            drawing.scene.pop_layer();
                        }
                    }
                    if let Some(transform) = map.affine() {
                        drawing.scene.set_transform(transform);
                    }
                    continue;
                }
                Pass::OuterStroke | Pass::Stroke | Pass::Fill => {}
            }

            let inner_w = run.stroke.map_or(0.0, |(_, width)| f64::from(width));
            let (paint_type, width, join) = match pass {
                Pass::Shadow => unreachable!(),
                Pass::OuterStroke => {
                    let Some((color, outer_w)) = run.outer_stroke else {
                        continue;
                    };
                    (
                        PaintType::from(Color::from(color)),
                        inner_w + f64::from(outer_w),
                        Join::Round,
                    )
                }
                Pass::Stroke => {
                    let Some((color, width)) = run.stroke else {
                        continue;
                    };
                    (
                        PaintType::from(Color::from(color)),
                        f64::from(width),
                        Join::Round,
                    )
                }
                Pass::Fill => {
                    let paint = match run.gradient_fill {
                        Some(bottom) => {
                            let top_c = Color::from(run.fill);
                            let bot_c = Color::from(bottom);
                            let (p0, p1) = match map.affine() {
                                Some(_) => (
                                    Point::new(layout.bounds.center().x, layout.bounds.y0),
                                    Point::new(layout.bounds.center().x, layout.bounds.y1),
                                ),
                                None => {
                                    let cx = layout.bounds.center().x;
                                    let top_pt = map
                                        .map(Point::new(cx, layout.bounds.y0))
                                        .unwrap_or(Point::new(cx, layout.bounds.y0));
                                    let bot_pt = map
                                        .map(Point::new(cx, layout.bounds.y1))
                                        .unwrap_or(Point::new(cx, layout.bounds.y1));
                                    (top_pt, bot_pt)
                                }
                            };
                            PaintType::from(Gradient::new_linear(p0, p1).with_stops([top_c, bot_c]))
                        }
                        None => PaintType::from(Color::from(run.fill)),
                    };
                    (paint, 0.0, Join::Miter)
                }
            };
            let font = &glyphs.font;
            // Glyphs grow under a stroke twice as wide, as Skia fakes a bold,
            // not by glifo's embolden: kurbo 0.13.1's `expand_path` fits one
            // cubic to each segment's offset, so a short handle turning back,
            // as many comic fonts have, sends the outline far off the glyph,
            // and it grows every contour one way, by the glyph's area, so a
            // contour wound against the rest, like some fonts' dots on i and
            // j, shrinks instead (koharu-rs/koharu#1073).
            let grow = f64::from(font.growth(run.size)) + width;
            let stroke = (grow > 0.0).then(|| Stroke::new(2.0 * grow).with_join(join));
            // The stroke overlaps the fill inside the outline, so a
            // translucent paint draws opaque in a layer of its alpha, or the
            // overlap would show darker.
            let (layered, paint_to_set) = match &paint_type {
                PaintType::Solid(color) => {
                    let alpha = color.components[3];
                    let layered = stroke.is_some() && alpha < 1.0;
                    let paint = match layered {
                        true => PaintType::from(color.with_alpha(1.0)),
                        false => paint_type,
                    };
                    (layered, paint)
                }
                _ => (false, paint_type),
            };
            if layered {
                let alpha = Color::from(run.fill).components[3];
                drawing.scene.push_opacity_layer(alpha);
            }
            drawing.scene.set_paint(paint_to_set);
            match tolerance {
                // y runs down where a glyph turns: glifo flips an outline
                // before this transform (`glyph_transform * FLIP_Y` in glifo
                // 0.5's `glyph.rs`).
                None => drawing.glyphs(font, run.size, glyphs.turn(), stroke, &glyphs.glyphs),
                Some(tolerance) => {
                    let (fills, strokes) = projected(glyphs, run.size, stroke, map, tolerance);
                    for shape in [fills, strokes].iter().filter(|shape| !shape.is_empty()) {
                        drawing.scene.fill_path(shape);
                    }
                }
            }
            if layered {
                drawing.scene.pop_layer();
            }
        }
    }
    Ok(())
}

fn font_ref(glyphs: &GlyphRun) -> &crate::fonts::Font {
    &glyphs.font
}

/// Each of `layout`'s glyph runs with what it resolved to: its text's runs,
/// then its ruby's, and then its emphasis marks'.
fn runs(layout: &TextLayout) -> impl Iterator<Item = (&GlyphRun, &TextRun)> {
    let resolved = &layout.resolved;
    let runs = (resolved.runs.iter())
        .chain(&resolved.ruby)
        .chain(&resolved.emphasis);
    layout.runs.iter().zip(runs)
}

/// A glyph's outline as glifo places it: flipped to y down, then put at
/// its origin through its run's turn by `at`, with where it inks in the
/// text, through `at`.
struct Placed {
    flipped: BezPath,
    at: Affine,
    ink: Rect,
}

/// `glyphs`' outlines at `size`, placed; a glyph with none, such as a
/// colour bitmap, or one that inks nothing, has none.
fn placed(glyphs: &GlyphRun, size: f32) -> impl Iterator<Item = Placed> + '_ {
    let turn = glyphs.turn().unwrap_or_default();
    glyphs.glyphs.iter().filter_map(move |glyph| {
        let flipped = Affine::FLIP_Y * glyphs.font.outline(glyph.id, size)?;
        let at = Affine::translate((f64::from(glyph.x), f64::from(glyph.y))) * turn;
        let ink = at.transform_rect_bbox(flipped.control_box());
        (!flipped.is_empty()).then_some(Placed { flipped, at, ink })
    })
}

/// `glyphs`' outlines at `size`, and their strokes by `stroke`, each one
/// path of the whole run, mapped by `map` and flattened to `tolerance` in
/// the text's units. A glyph whose ink, grown by the stroke, reaches the
/// horizon is left out.
fn projected(
    glyphs: &GlyphRun,
    size: f32,
    stroke: Option<Stroke>,
    map: Projection,
    tolerance: f64,
) -> (BezPath, BezPath) {
    projected_shifted(glyphs, size, stroke, map, Affine::IDENTITY, tolerance)
}

fn projected_shifted(
    glyphs: &GlyphRun,
    size: f32,
    stroke: Option<Stroke>,
    map: Projection,
    shift: Affine,
    tolerance: f64,
) -> (BezPath, BezPath) {
    let grow = stroke.as_ref().map_or(0.0, |stroke| stroke.width / 2.0);
    let (mut fills, mut strokes) = (BezPath::new(), BezPath::new());
    for Placed { flipped, at, ink } in placed(glyphs, size) {
        let shifted_ink = shift.transform_rect_bbox(ink.inflate(grow, grow));
        if map.map_rect(shifted_ink).is_none() {
            continue;
        }
        // Stroked before its turn, as glifo strokes a glyph, so a squeeze
        // or a lean narrows or leans its stroke too.
        if let Some(stroke) = &stroke {
            let stroked = kurbo::stroke(flipped.iter(), stroke, &StrokeOpts::default(), tolerance);
            strokes.extend(
                map.map_path(&(shift * at * stroked), tolerance)
                    .unwrap_or_default(),
            );
        }
        fills.extend(
            map.map_path(&(shift * at * flipped), tolerance)
                .unwrap_or_default(),
        );
    }
    (fills, strokes)
}

/// The tolerance in `layout`'s own units that keeps `map`'s flattening to
/// `TOLERANCE` output pixels: a projective map's scale grows toward its
/// horizon, so it's taken where it's largest, at the layout's corners.
fn tolerance(layout: &TextLayout, map: Projection) -> f64 {
    const STEP: f64 = 1e-3;
    let Rect { x0, y0, x1, y1 } = layout.bounds;
    let scale = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
        .into_iter()
        .filter_map(|corner| {
            let corner = Point::from(corner);
            let at = map.map(corner)?;
            let across = map.map(corner + (STEP, 0.0))?;
            let down = map.map(corner + (0.0, STEP))?;
            Some((across - at).hypot().max((down - at).hypot()) / STEP)
        })
        .fold(0.0, f64::max);
    match scale > 0.0 {
        true => TOLERANCE / scale,
        false => TOLERANCE,
    }
}

/// Where `layout` draws through `map`, in its output: the box of its
/// bounds, or, for a layout that reaches the horizon, of its glyphs that
/// draw, each grown by its run's stroke and bold.
pub(crate) fn bounds(layout: &TextLayout, map: Projection) -> Option<Rect> {
    if let Some(bounds) = map.map_rect(layout.bounds) {
        return Some(bounds);
    }
    runs(layout)
        .flat_map(|(glyphs, run)| {
            let grow = f64::from(glyphs.font.growth(run.size))
                + run.stroke.map_or(0.0, |(_, width)| f64::from(width))
                + run.outer_stroke.map_or(0.0, |(_, width)| f64::from(width));
            let shadow_pad = run.shadow.map_or(0.0, |s| f64::from(s.blur));
            let shadow_off = run.shadow.map_or((0.0, 0.0), |s| {
                (f64::from(s.offset[0]), f64::from(s.offset[1]))
            });
            placed(glyphs, run.size).flat_map(move |placed| {
                let main = placed.ink.inflate(grow, grow);
                let shad = (main + kurbo::Vec2::new(shadow_off.0, shadow_off.1))
                    .inflate(shadow_pad, shadow_pad);
                [main, shad]
            })
        })
        .filter_map(|ink| map.map_rect(ink))
        .reduce(|a, b| a.union(b))
}

#[cfg(test)]
mod tests {
    use image::RgbaImage;
    use koharu_scene::{CharStyle, Rgba, Text, TextStyle};

    use super::*;
    use crate::{Gpu, fonts::Library};

    #[test]
    fn strokes_widen_a_text_and_draw_under_its_fill() -> Result<()> {
        let mut library = Library::new();
        let font = ["Arial", "DejaVu Sans", "Helvetica"]
            .into_iter()
            .find_map(|family| library.family(family).ok())
            .expect("an installed sans-serif");
        let laid = |stroke_width| -> Result<TextLayout> {
            let text = Text {
                content: "Stroked".into(),
                style: TextStyle {
                    chars: CharStyle {
                        stroke: Some(Rgba([1.0, 0.0, 0.0, 1.0])),
                        stroke_width,
                        ..CharStyle::default()
                    },
                    ..TextStyle::default()
                },
                ..Text::default()
            };
            Ok(crate::text::layout(&text, |_, _| Ok(vec![font.clone()]))?.expect("a layout"))
        };
        let (plain, stroked) = (laid(None)?, laid(Some(3.0))?);
        assert_eq!(stroked.bounds, plain.bounds.inflate(3.0, 3.0));
        let Ok(gpu) = Gpu::get() else {
            eprintln!("skipped drawing without a GPU");
            return Ok(());
        };
        // Drawn on white, the stroked text is red around a black fill.
        let draw = |layout: &TextLayout| -> Result<RgbaImage> {
            let size = layout.bounds.size();
            let mut drawing = gpu.drawing(size.width.ceil() as u16, size.height.ceil() as u16);
            draw(
                &mut drawing,
                layout,
                Affine::translate((-layout.bounds.x0, -layout.bounds.y0)).into(),
                true,
            )?;
            drawing.read()
        };
        let red = |image: &RgbaImage| {
            image
                .pixels()
                .filter(|pixel| pixel.0[0] > 200 && pixel.0[1] < 60 && pixel.0[3] > 200)
                .count()
        };
        let (plain, stroked) = (draw(&plain)?, draw(&stroked)?);
        assert_eq!(red(&plain), 0);
        assert!(red(&stroked) > 100, "{} red pixels", red(&stroked));
        assert!(
            stroked
                .pixels()
                .any(|pixel| pixel.0[..3] == [0, 0, 0] && pixel.0[3] == 255)
        );
        Ok(())
    }

    #[test]
    fn a_sideways_glyph_turns_a_quarter_clockwise_inside_its_bounds() -> Result<()> {
        let mut library = Library::new();
        let font = ["Arial", "DejaVu Sans", "Helvetica"]
            .into_iter()
            .find_map(|family| library.family(family).ok())
            .expect("an installed sans-serif");
        let text = Text {
            content: "L".into(),
            direction: koharu_scene::Direction::Vertical,
            style: TextStyle {
                chars: CharStyle {
                    orientation: Some(koharu_scene::Orientation::Sideways),
                    ..CharStyle::default()
                },
                ..TextStyle::default()
            },
            ..Text::default()
        };
        let layout = crate::text::layout(&text, |_, _| Ok(vec![font.clone()]))?.expect("a layout");
        assert!(layout.runs[0].sideways);
        let Ok(gpu) = Gpu::get() else {
            eprintln!("skipped drawing without a GPU");
            return Ok(());
        };
        // Drawn with a margin round its bounds, so ink a wrong turn moves out
        // of them still shows.
        let margin = 32.0;
        let size = layout.bounds.size();
        let mut drawing = gpu.drawing(
            (size.width + margin * 2.0).ceil() as u16,
            (size.height + margin * 2.0).ceil() as u16,
        );
        let origin = (margin - layout.bounds.x0, margin - layout.bounds.y0);
        draw(
            &mut drawing,
            &layout,
            Affine::translate(origin).into(),
            false,
        )?;
        let image = drawing.read()?;
        let ink: Vec<(u32, u32)> = image
            .enumerate_pixels()
            .filter(|(_, _, pixel)| pixel.0[3] > 128 && pixel.0[0] < 128)
            .map(|(x, y, _)| (x, y))
            .collect();
        let left = ink.iter().map(|at| at.0).min().expect("ink");
        let right = ink.iter().map(|at| at.0).max().expect("ink");
        let top = ink.iter().map(|at| at.1).min().expect("ink");
        let bottom = ink.iter().map(|at| at.1).max().expect("ink");
        let inside = |low: u32, high: u32, from: f64, length: f64| {
            f64::from(low) >= from - 1.0 && f64::from(high) <= from + length + 1.0
        };
        assert!(
            inside(left, right, margin, size.width),
            "{left}..{right} across"
        );
        assert!(
            inside(top, bottom, margin, size.height),
            "{top}..{bottom} down"
        );
        // An L turned clockwise is a Γ: its stem runs along the top, which
        // turned the other way would be a ┘'s foot at the right.
        let along_top = ink.iter().filter(|at| at.1 <= top + 1).count() as u32;
        assert!(
            along_top * 2 > right - left,
            "{along_top} of {}",
            right - left
        );
        Ok(())
    }

    /// The outlines a perspective draws land where the glyph runs an affine
    /// draws do: drawn through a perspective too slight to see, a text's
    /// fill, stroke, faux bold, squeeze, and sideways glyphs match the glyph
    /// runs' pixels but for antialiasing. A squeeze narrows the stroke too,
    /// as glifo strokes before it.
    #[test]
    fn outlines_draw_where_glyph_runs_do() -> Result<()> {
        let mut library = Library::new();
        let font = ["Arial", "DejaVu Sans", "Helvetica"]
            .into_iter()
            .find_map(|family| library.family(family).ok())
            .expect("an installed sans-serif");
        let laid = |direction, bold: bool, squeeze: f32| -> Result<TextLayout> {
            let text = Text {
                content: "Ink R&g".into(),
                direction,
                style: TextStyle {
                    chars: CharStyle {
                        size: Some(40.0),
                        stroke: Some(Rgba([1.0, 0.0, 0.0, 1.0])),
                        stroke_width: Some(2.0),
                        ..CharStyle::default()
                    },
                    ..TextStyle::default()
                },
                ..Text::default()
            };
            let mut layout =
                crate::text::layout(&text, |_, _| Ok(vec![font.clone()]))?.expect("a layout");
            for run in &mut layout.runs {
                run.font.faux_bold = bold;
                run.squeeze = squeeze;
            }
            Ok(layout)
        };
        let Ok(gpu) = Gpu::get() else {
            eprintln!("skipped drawing without a GPU");
            return Ok(());
        };
        let horizontal = koharu_scene::Direction::Horizontal;
        let vertical = koharu_scene::Direction::Vertical;
        for (name, layout) in [
            ("plain", laid(horizontal, false, 1.0)?),
            ("bold", laid(horizontal, true, 1.0)?),
            ("squeezed", laid(horizontal, false, 0.5)?),
            ("sideways", laid(vertical, false, 1.0)?),
        ] {
            let margin = 8.0;
            let size = layout.bounds.size();
            let (x, y) = (margin - layout.bounds.x0, margin - layout.bounds.y0);
            let draw = |map: Projection| -> Result<RgbaImage> {
                let mut drawing = gpu.drawing(
                    (size.width + margin * 2.0).ceil() as u16,
                    (size.height + margin * 2.0).ceil() as u16,
                );
                draw(&mut drawing, &layout, map, true)?;
                drawing.read()
            };
            let runs = draw(Affine::translate((x, y)).into())?;
            let slight = Projection::try_from(vec![[1.0, 0.0, x], [0.0, 1.0, y], [1e-9, 0.0, 1.0]])
                .expect("a map");
            assert!(slight.affine().is_none());
            let outlines = draw(slight)?;
            let inked = runs.pixels().filter(|pixel| pixel.0[3] > 0).count();
            let apart = runs
                .pixels()
                .zip(outlines.pixels())
                .filter(|(a, b)| a.0.iter().zip(b.0).any(|(a, b)| a.abs_diff(b) > 64))
                .count();
            assert!(inked > 1000, "{name}: {inked} inked");
            assert!(
                apart * 50 <= inked,
                "{name}: {apart} of {inked} pixels apart"
            );
        }
        Ok(())
    }
}
