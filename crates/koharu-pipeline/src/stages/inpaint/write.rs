//! The ops a run writes: each block's clean-up, or the area's raster and its
//! mask, or the area of the layers it goes onto, with the C2PA action
//! recording what made them.

use anyhow::{Context as _, Result};
use image::{DynamicImage, GrayImage, RgbImage, imageops};
use koharu_renderer::Renderer;
use koharu_scene::{
    Block, Content, LayerId, Offset, Op, PageId, Project, Rect, Ref, Session, Tile,
};
use serde_json::{Value, json};

use super::{
    Cleanup, Target, Work,
    windows::{self, Window},
};
use crate::{
    Onto,
    stages::{action, writable},
};

/// The ops for `work`; an area's goes `to` where it says, a new layer named
/// `name`, and `made` is the model's action.
pub(super) fn ops(
    session: &Session,
    page: PageId,
    work: Work,
    to: Onto,
    made: &Value,
    name: &str,
) -> Result<Vec<Op>> {
    let Work {
        image,
        target,
        windows,
        ..
    } = work;
    let project = &session.project();
    match target {
        Target::Blocks(cleanups) => Ok(cleanups
            .iter()
            .filter(|cleanup| current(project, cleanup))
            .flat_map(|cleanup| cleaned(cleanup, &image, &windows, made))
            .collect()),
        Target::Area { rect, mask } => {
            let area = Redrawn {
                session,
                page,
                rect,
                mask: &mask,
                image: &image,
                made,
            };
            match to {
                Onto::New => area.alone(name, &windows),
                Onto::Layer(layer) => area.onto(layer),
                Onto::Shown => area.shown(),
            }
        }
    }
}

/// Whether the block still holds the clean-up the run read, as a block
/// detected again since holds another, and neither is locked now.
fn current(project: &Project, cleanup: &Cleanup) -> bool {
    writable(project, cleanup.block)
        .is_some_and(|block| block.cleanup.id == cleanup.cleanup && !block.cleanup.locked)
}

/// The ops replacing a block's clean-up and recording what made it.
fn cleaned(
    cleanup: &Cleanup,
    image: &RgbImage,
    windows: &[(Window, RgbImage)],
    made: &Value,
) -> Vec<Op> {
    let mut ops = cleared(cleanup);
    ops.push(pixels(cleanup, image, windows));
    let made = match cleanup.fill {
        Some(fill) => action(
            "c2pa.created",
            "Koharu",
            Some(json!({"fill": fill.to_string()})),
        ),
        None => made.clone(),
    };
    ops.push(recorded(cleanup.block, made));
    ops
}

/// The op recording on `layer` what inpainted it.
fn recorded(layer: LayerId, made: Value) -> Op {
    Op::SetAttribute {
        layer: layer.into(),
        namespace: "c2pa".to_owned(),
        key: "inpainting".to_owned(),
        value: Some(made),
    }
}

/// The ops clearing every tile the clean-up holds now, in its own
/// coordinates.
fn cleared(cleanup: &Cleanup) -> Vec<Op> {
    let size = Tile::SIZE;
    cleanup
        .old
        .tiles
        .iter()
        .map(|tile| Op::WritePixels {
            layer: cleanup.cleanup.into(),
            rect: Rect {
                x: tile.x * size as i32,
                y: tile.y * size as i32,
                width: size,
                height: size,
            },
            pixels: vec![0; (size * size * 4) as usize],
        })
        .collect()
}

/// The clean-up's new pixels: an edit model's window around the lettering,
/// or the fill under its grown mask.
fn pixels(cleanup: &Cleanup, image: &RgbImage, windows: &[(Window, RgbImage)]) -> Op {
    let rect = cleanup.rect;
    let window = cleanup.region.and_then(|region| {
        windows
            .iter()
            .find(|(window, _)| window.regions.contains(&region))
    });
    let (rect, pixels) = match window {
        Some((Window { rect: window, .. }, drawn)) => {
            let kept = windows::around(rect, *window);
            let corner = Offset {
                x: window.x,
                y: window.y,
            };
            (kept, opaque(&cut(drawn, kept.within(corner))))
        }
        None => (rect, through(&cut(image, rect), &cleanup.mask)),
    };
    Op::WritePixels {
        layer: cleanup.cleanup.into(),
        // A clean-up moved on its own sits at its offset on the page.
        rect: rect.within(cleanup.old.offset),
        pixels,
    }
}

/// An area's result: `image` over the page pixels `rect` where `mask` is set,
/// and the action recording what made it.
struct Redrawn<'a> {
    session: &'a Session,
    page: PageId,
    rect: Rect,
    mask: &'a GrayImage,
    image: &'a RgbImage,
    made: &'a Value,
}

impl Redrawn<'_> {
    /// The ops adding it on top of the page as a raster named after its
    /// prompt, with the area as its mask: an edit model's whole window, or
    /// what's in the area.
    fn alone(&self, name: &str, windows: &[(Window, RgbImage)]) -> Result<Vec<Op>> {
        let project = self.session.project();
        let Ok(page) = project.page(self.page) else {
            return Ok(Vec::new());
        };
        // An area is one region, so an edit model drew it in one window.
        let (rect, pixels) = match windows {
            [(window, drawn)] => (window.rect, opaque(drawn)),
            _ => (self.rect, opaque(&cut(self.image, self.rect))),
        };
        let mut ops = self.raster(name, page.layers.len(), rect, pixels)?;
        ops.push(serde_json::from_value(json!({
            "op": "add_layer",
            "id": "$limit",
            "page": self.page,
            "parent": "$inpainted",
            "index": 0,
            "layer": {"kind": "mask"},
        }))?);
        ops.push(Op::WritePixels {
            layer: label("$limit")?,
            rect: self.rect,
            pixels: self.mask.as_raw().clone(),
        });
        Ok(ops)
    }

    /// The ops adding `$inpainted`, a raster at `index` of the page holding
    /// `pixels` over `rect`.
    fn raster(&self, name: &str, index: usize, rect: Rect, pixels: Vec<u8>) -> Result<Vec<Op>> {
        Ok(vec![
            serde_json::from_value(json!({
                "op": "add_layer",
                "id": "$inpainted",
                "page": self.page,
                "index": index,
                "layer": {"kind": "raster", "name": name, "attributes": {
                    "c2pa": {"inpainting": self.made},
                }},
            }))?,
            Op::WritePixels {
                layer: label("$inpainted")?,
                rect,
                pixels,
            },
        ])
    }

    /// The ops laying it on `layer`, and opening a clean-up's mask there; none
    /// when it was removed meanwhile.
    fn onto(&self, layer: LayerId) -> Result<Vec<Op>> {
        if self.session.tiles(layer, Some(self.rect)).is_err() {
            return Ok(Vec::new());
        }
        let project = self.session.project();
        let block = cleaned_by(&project, self.page, layer)?;
        let drawn = opaque(&cut(self.image, self.rect));
        let mut ops = vec![self.laid(layer, self.mask, &drawn)?];
        if let Some((_, block)) = block {
            ops.push(self.laid(block.mask.id, self.mask, self.mask)?);
        }
        let holder = block.map_or(layer, |(id, _)| id);
        ops.push(recorded(holder, self.made.clone()));
        Ok(ops)
    }

    /// The ops laying it on the layers that show there, each where it does, so
    /// it shows under the page's lettering and covers none; on the bottom
    /// raster where only the scan does, a new one when the page has none. A
    /// locked layer keeps its pixels, and an image or a shape has none to
    /// take it.
    fn shown(&self) -> Result<Vec<Op>> {
        let project = self.session.project();
        let Ok(page) = project.page(self.page) else {
            return Ok(Vec::new());
        };
        let frame = Renderer::get().render(self.session, self.page)?;
        let drawn = cut(self.image, self.rect);
        let mut ops = Vec::new();
        for (layer, share) in frame.shares(self.rect, self.mask, page.bottom_raster())? {
            let share = GrayImage::from_raw(self.rect.width, self.rect.height, share)
                .context("a share covers its area")?;
            let Some(layer) = layer else {
                ops.extend(self.raster("", 0, self.rect, through(&drawn, &share))?);
                continue;
            };
            let (holder, takes) = match cleaned_by(&project, self.page, layer)? {
                Some((id, block)) => (id, !block.cleanup.locked),
                None => {
                    let content = &project.layer(layer)?.content;
                    (layer, matches!(content, Content::Raster(_)))
                }
            };
            if takes && project.locked_at(holder).is_none() {
                ops.push(self.laid(layer, &share, &opaque(&drawn))?);
                ops.push(recorded(holder, self.made.clone()));
            }
        }
        Ok(ops)
    }

    /// The op giving `layer` the pixels `new` over the area, in its own
    /// format, where `mask` is set.
    fn laid(&self, layer: LayerId, mask: &GrayImage, new: &[u8]) -> Result<Op> {
        let bytes = new.len() / mask.len();
        let offset = self.session.tiles(layer, Some(self.rect))?.offset;
        let own = self.rect.within(offset);
        let mut pixels = self.session.pixels(layer, own)?;
        let new = new.chunks_exact(bytes).zip(mask.pixels());
        for (pixel, (new, set)) in pixels.chunks_exact_mut(bytes).zip(new) {
            if set.0[0] != 0 {
                pixel.copy_from_slice(new);
            }
        }
        Ok(Op::WritePixels {
            layer: layer.into(),
            rect: own,
            pixels,
        })
    }
}

/// The block of `page` whose clean-up is `layer`.
fn cleaned_by(
    project: &Project,
    page: PageId,
    layer: LayerId,
) -> Result<Option<(LayerId, &Block)>> {
    let blocks = project.blocks(page)?;
    Ok((blocks.into_iter()).find(|(_, block)| block.cleanup.id == layer))
}

/// A layer the same edit adds, by its label.
fn label(label: &str) -> Result<Ref> {
    Ref::try_from(label.to_owned()).map_err(anyhow::Error::msg)
}

/// `image`'s pixels in `rect`.
fn cut(image: &RgbImage, rect: Rect) -> RgbImage {
    imageops::crop_imm(image, rect.x as u32, rect.y as u32, rect.width, rect.height).to_image()
}

/// `image` as opaque RGBA.
fn opaque(image: &RgbImage) -> Vec<u8> {
    DynamicImage::ImageRgb8(image.clone())
        .into_rgba8()
        .into_raw()
}

/// `image` as RGBA, with `mask` as its alpha.
fn through(image: &RgbImage, mask: &GrayImage) -> Vec<u8> {
    let mut pixels = opaque(image);
    for (pixel, alpha) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(mask.pixels()) {
        pixel[3] = alpha.0[0];
    }
    pixels
}

#[cfg(test)]
mod tests {
    use image::{GrayImage, Luma, Rgb};
    use koharu_scene::{Edit, Session};

    use super::*;

    /// A raster and a clean-up take an area's result in the area only, each
    /// in its own coordinates, and the clean-up's mask opens there.
    #[test]
    fn an_area_goes_onto_the_layer_it_names() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut session =
            Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())?;
        let change = session.apply(Edit {
            label: "test".to_owned(),
            ops: serde_json::from_value(json!([
                {"op": "add_page", "id": "$p", "index": 0, "size": {"width": 64, "height": 64}},
                {"op": "add_layer", "page": "$p", "index": 0,
                    "layer": {"kind": "raster", "offset": {"x": 10, "y": 10}}},
                {"op": "add_layer", "page": "$p", "index": 1,
                    "layer": {"kind": "block", "source": {}}},
            ]))?,
        })?;
        let page = change.pages.added[0];
        let project = session.project();
        let raster = project.layers_of(page)?[0].id;
        let block = project.blocks(page)?[0].1;
        let rect = Rect {
            x: 20,
            y: 20,
            width: 4,
            height: 2,
        };
        // All of it but its first pixel.
        let mut area = GrayImage::from_pixel(4, 2, Luma([255]));
        area.put_pixel(0, 0, Luma([0]));
        for layer in [raster, block.cleanup.id] {
            let work = Work {
                image: RgbImage::from_pixel(64, 64, Rgb([0, 0, 255])),
                mask: GrayImage::new(64, 64),
                regions: Vec::new(),
                target: Target::Area {
                    rect,
                    mask: area.clone(),
                },
                windows: Vec::new(),
            };
            let ops = ops(&session, page, work, Onto::Layer(layer), &json!({}), "")?;
            session.apply(Edit {
                label: "inpaint".to_owned(),
                ops,
            })?;
        }
        let first = |layer, x| {
            let two = Rect {
                x,
                y: x,
                width: 2,
                height: 1,
            };
            session.pixels(layer, two)
        };
        assert_eq!(first(raster, 10)?, [0, 0, 0, 0, 0, 0, 255, 255]);
        assert_eq!(first(block.cleanup.id, 20)?, [0, 0, 0, 0, 0, 0, 255, 255]);
        assert_eq!(first(block.mask.id, 20)?, [0, 255]);
        assert_eq!(session.project().layers_of(page)?.len(), 2);
        Ok(())
    }

    /// With no layer named, an area goes onto what shows there: a clean-up
    /// inside its mask, which stays as it is, and the bottom raster past it,
    /// added once. A locked raster over them keeps its pixels.
    #[test]
    fn an_area_goes_onto_the_layers_that_show() -> Result<()> {
        if koharu_renderer::Gpu::get().is_err() {
            eprintln!("skipped without a GPU");
            return Ok(());
        }
        let dir = tempfile::tempdir()?;
        let mut session =
            Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())?;
        let square = |x| Rect {
            x,
            y: 0,
            width: 8,
            height: 8,
        };
        let change = session.apply(Edit {
            label: "test".to_owned(),
            ops: serde_json::from_value(json!([
                {"op": "add_page", "id": "$p", "index": 0, "size": {"width": 64, "height": 64}},
                {"op": "add_layer", "id": "$b", "page": "$p", "index": 0,
                    "layer": {"kind": "block", "source": {}}},
                {"op": "write_pixels", "layer": "$b.mask", "rect": square(0),
                    "pixels": vec![255u8; 64]},
                {"op": "write_pixels", "layer": "$b.cleanup", "rect": square(0),
                    "pixels": vec![255u8; 256]},
                {"op": "add_layer", "id": "$top", "page": "$p", "index": 1,
                    "layer": {"kind": "raster"}},
                {"op": "write_pixels", "layer": "$top", "rect": square(16),
                    "pixels": vec![255u8; 256]},
                {"op": "update_layer", "layer": "$top", "patch": {"locked": true}},
            ]))?,
        })?;
        let page = change.pages.added[0];
        let project = session.project();
        let block = project.blocks(page)?[0].1;
        let (cleanup, mask) = (block.cleanup.id, block.mask.id);
        let top = project.page(page)?.layers[1].id;
        let rect = Rect {
            width: 24,
            ..square(0)
        };
        for _ in 0..2 {
            let work = Work {
                image: RgbImage::from_pixel(64, 64, Rgb([0, 0, 255])),
                mask: GrayImage::new(64, 64),
                regions: Vec::new(),
                target: Target::Area {
                    rect,
                    mask: GrayImage::from_pixel(24, 8, Luma([255])),
                },
                windows: Vec::new(),
            };
            let ops = ops(&session, page, work, Onto::Shown, &json!({}), "")?;
            session.apply(Edit {
                label: "inpaint".to_owned(),
                ops,
            })?;
        }
        let project = session.project();
        let [bottom, _, _] = &project.page(page)?.layers[..] else {
            anyhow::bail!("one raster added, at the bottom");
        };
        let (blue, white) = ([0, 0, 255, 255].repeat(64), vec![255; 256]);
        assert_eq!(session.pixels(cleanup, square(0))?, blue);
        assert_eq!(session.pixels(bottom.id, square(8))?, blue);
        assert_eq!(session.pixels(top, square(16))?, white);
        assert_eq!(session.pixels(mask, square(8))?, vec![0; 64]);
        let under = session.pixels(bottom.id, rect)?;
        let painted = under.as_chunks::<4>().0.iter().filter(|pixel| pixel[3] > 0);
        assert_eq!(painted.count(), 64, "nothing under what hides it");
        Ok(())
    }

    /// A clean-up moved apart from its mask is redone where the mask is, in
    /// its own coordinates, and none of the old one is left.
    #[test]
    fn a_moved_cleanup_is_redone_under_its_mask() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut session =
            Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())?;
        let change = session.apply(Edit {
            label: "test".to_owned(),
            ops: serde_json::from_value(json!([
                {"op": "add_page", "id": "$p", "index": 0, "size": {"width": 128, "height": 128}},
                {"op": "add_layer", "page": "$p", "index": 0,
                    "layer": {"kind": "block", "source": {}}},
            ]))?,
        })?;
        let page = change.pages.added[0];
        let project = session.project();
        let (id, block) = project.blocks(page)?[0];
        let (mask, cleanup) = (block.mask.id, block.cleanup.id);
        let square = |x, y, side| Rect {
            x,
            y,
            width: side,
            height: side,
        };
        session.apply(Edit {
            label: "setup".to_owned(),
            ops: vec![
                Op::WritePixels {
                    layer: mask.into(),
                    rect: square(8, 8, 16),
                    pixels: vec![255; 16 * 16],
                },
                Op::WritePixels {
                    layer: cleanup.into(),
                    rect: square(0, 0, 64),
                    pixels: [255, 0, 0, 255].repeat(64 * 64),
                },
                Op::TransformLayer {
                    layer: cleanup.into(),
                    transform: serde_json::from_value(json!([[1, 0, 10], [0, 1, 10]]))?,
                },
            ],
        })?;
        let (rect, grown) = session
            .tiles(mask, None)?
            .coverage(128, 128)
            .expect("the mask");
        let work = Work {
            image: RgbImage::from_pixel(128, 128, Rgb([0, 0, 255])),
            mask: GrayImage::new(128, 128),
            regions: Vec::new(),
            target: Target::Blocks(vec![Cleanup {
                block: id,
                cleanup,
                old: session.tiles(cleanup, None)?,
                rect,
                mask: grown,
                fill: None,
                region: None,
            }]),
            windows: Vec::new(),
        };
        let ops = ops(&session, page, work, Onto::New, &json!({}), "")?;
        session.apply(Edit {
            label: "inpaint".to_owned(),
            ops,
        })?;
        // The mask's (8, 8) on the page is the clean-up's own (-2, -2).
        let blue = [0, 0, 255, 255].repeat(16 * 16);
        assert_eq!(session.pixels(cleanup, square(-2, -2, 16))?, blue);
        let held = session.pixels(cleanup, square(-64, -64, 192))?;
        let shown = held
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[3] != 0)
            .count();
        assert_eq!(shown, 16 * 16);
        Ok(())
    }
}
