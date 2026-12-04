//! Retained content: pixels, shapes and text built from the scene, kept by
//! what changes them, so a render after an edit rebuilds only what it
//! touched.

use std::{io::Cursor, sync::Arc};

use anyhow::{Context as _, Result, anyhow};
use image::{DynamicImage, ImageReader};
use koharu_scene::{Background, FillRule, Hash, LayerId, Offset, Project, Session, Shape, Text};
use kurbo::{BezPath, Cap, Join, Shape as _, Stroke};
use vello_gpu::peniko::{Color, Fill};

use super::Renderer;
use crate::{
    fonts,
    frame::{Content, ShapeVector},
    pixels::{Pixels, assemble, check_size},
    text,
};

/// Each source's content, by the hash of what it's built from: an image's
/// file, a picture's tiles, or a text's or shape's canonical JSON (RFC
/// 8785), which stays the same for equal values whatever order a map's keys
/// come in. No two kinds hash the same bytes: a file is an image, the tiles
/// hash binary, a text's JSON is an array, and a shape's an object. `None`
/// for a source that draws nothing.
pub(super) type Cache = quick_cache::sync::Cache<Hash, Option<Content>, Weight>;

/// What retained content may take, in bytes: pixels count with their levels;
/// a text's layout or a shape counts as a kilobyte.
const CACHE_BYTES: u64 = 2 << 30;

#[derive(Clone)]
pub(super) struct Weight;

impl quick_cache::Weighter<Hash, Option<Content>> for Weight {
    fn weight(&self, _: &Hash, content: &Option<Content>) -> u64 {
        match content {
            Some(Content::Pixels(pixels)) => pixels.bytes(),
            _ => 1024,
        }
    }
}

/// Imported files decoded, by hash, for the regions pages show of them: the
/// pages a long strip was cut into each show part of one file, which decodes
/// once for all of them rather than once a page.
pub(super) type Files = quick_cache::sync::Cache<Hash, Arc<DynamicImage>, FileWeight>;

/// What decoded files may take, in bytes: two strips as long as any seen,
/// 800 by about 150,000 pixels.
const FILE_BYTES: u64 = 1 << 30;

#[derive(Clone)]
pub(super) struct FileWeight;

impl quick_cache::Weighter<Hash, Arc<DynamicImage>> for FileWeight {
    fn weight(&self, _: &Hash, image: &Arc<DynamicImage>) -> u64 {
        image.as_bytes().len() as u64
    }
}

pub(super) fn cache() -> Cache {
    one_shard(1024, CACHE_BYTES, Weight)
}

pub(super) fn files() -> Files {
    one_shard(8, FILE_BYTES, FileWeight)
}

/// A cache of `bytes` in one shard. A shard keeps nothing heavier than its
/// share of the bytes, so with one, a large page's pixels and a whole strip
/// stay.
fn one_shard<V: Clone, W: quick_cache::Weighter<Hash, V> + Clone>(
    items: usize,
    bytes: u64,
    weighter: W,
) -> quick_cache::sync::Cache<Hash, V, W> {
    quick_cache::sync::Cache::with_options(
        quick_cache::OptionsBuilder::new()
            .estimated_items_capacity(items)
            .weight_capacity(bytes)
            .shards(1)
            .build()
            .expect("both capacities are set"),
        weighter,
        Default::default(),
        Default::default(),
    )
}

fn canonical(value: &impl serde::Serialize) -> Result<Hash> {
    let bytes = serde_json_canonicalizer::to_vec(value)
        .map_err(|error| anyhow!("a value has no canonical JSON: {error}"))?;
    Ok(Hash::of(&bytes))
}

/// Text layer `id`'s text laid out, falling back on `families`; `None` when
/// it has no characters.
pub(super) fn laid(
    id: LayerId,
    layer: &Text,
    families: &[String],
) -> Result<Option<text::TextLayout>> {
    text::layout(layer, |style, characters| {
        fonts::chain(style, families, characters, &layer.language)
    })
    .with_context(|| format!("text layer {id} couldn't be laid out"))
}

impl Renderer {
    /// What `key` holds, `build` building it when nothing does, and keeping
    /// it unless the renderer is passing. Two renders may both build it: one
    /// waiting on the other's build inside rayon could deadlock.
    fn retain(
        &self,
        key: Hash,
        build: impl FnOnce() -> Result<Option<Content>>,
    ) -> Result<Option<Content>> {
        if let Some(retained) = self.cache.get(&key) {
            return Ok(retained);
        }
        let retained = build()?;
        if self.keep {
            self.cache.insert(key, retained.clone());
        }
        Ok(retained)
    }

    /// Text layer `id`'s text laid out in its kernel's face, as `project`
    /// sets it, retained; `None` when it has no characters.
    pub(super) fn text(
        &self,
        project: &Project,
        id: LayerId,
        layer: &Text,
    ) -> Result<Option<Content>> {
        let (layer, families) = super::lettered(project, layer);
        // The transform places the layout when it's drawn, so moving a text
        // keeps its layout. Naming every field fails to build when one is
        // added, until the key says whether it counts.
        let Text {
            content,
            style,
            frame,
            direction,
            language,
            transform: _,
        } = &*layer;
        let key = canonical(&(content, style, frame, direction, language, &families))?;
        self.retain(key, || {
            let layout = laid(id, &layer, &families)?;
            Ok(layout.map(|layout| Content::Text(Arc::new(layout))))
        })
    }

    /// A shape layer's path, fill, and stroke: centred on the path, with
    /// miter joins and butt caps.
    pub(super) fn shape(&self, shape: &Shape) -> Result<Option<Content>> {
        self.retain(canonical(shape)?, || {
            let path = BezPath::from(&shape.path);
            let mut bounds = path.bounding_box();
            let stroke = shape.stroke.as_ref().map(|stroke| {
                bounds = bounds.inflate(stroke.width * 2.0, stroke.width * 2.0);
                (
                    Stroke::new(stroke.width)
                        .with_join(Join::Miter)
                        .with_caps(Cap::Butt),
                    Color::from(stroke.color),
                )
            });
            Ok(Some(Content::Shape(Arc::new(ShapeVector {
                path,
                fill_rule: match shape.fill_rule {
                    FillRule::NonZero => Fill::NonZero,
                    FillRule::EvenOdd => Fill::EvenOdd,
                },
                fill: shape.fill.map(Color::from),
                stroke,
                bounds,
            }))))
        })
    }

    /// Imported file `file` decoded, its size checked before any pixel is.
    pub(super) fn image(&self, session: &Session, file: Hash) -> Result<Option<Content>> {
        self.retain(file, || {
            let bytes = session.file(&file)?;
            let unsupported = || format!("file {file} is not a supported image");
            let reader = || {
                let mut reader = ImageReader::new(Cursor::new(&bytes))
                    .with_guessed_format()
                    .with_context(unsupported)?;
                // As much as `check_size` allows, a gigabyte, its largest
                // image in RGBA, where image's default of 512 MiB refused
                // images it allows.
                let mut limits = image::Limits::default();
                limits.max_alloc = Some(4 << 28);
                reader.limits(limits);
                anyhow::Ok(reader)
            };
            let (width, height) = reader()?.into_dimensions().with_context(unsupported)?;
            check_size(width, height)?;
            let image = reader()?.decode().with_context(unsupported)?.into_rgba8();
            Ok(Some(Content::Pixels(Arc::new(Pixels::new(
                Offset::default(),
                image,
            )))))
        })
    }

    /// What `background` shows of its file, decoded. Only the region's size
    /// is held to the renderer's limits, so a strip past them still draws as
    /// the pages it was cut into.
    pub(super) fn background(
        &self,
        session: &Session,
        background: Background,
    ) -> Result<Option<Content>> {
        let Some(region) = background.region else {
            return self.image(session, background.file);
        };
        let file = background.file;
        self.retain(canonical(&(file, region))?, || {
            check_size(region.width, region.height)?;
            let image = self.decoded(file, || Ok(session.file(&file)?))?;
            Ok(Some(Content::Pixels(Arc::new(Pixels::new(
                Offset::default(),
                background.crop(&image).into_rgba8(),
            )))))
        })
    }

    /// Imported file `file` decoded, its bytes read with `read` only the
    /// first time, for the regions of it pages show.
    pub fn decoded(
        &self,
        file: Hash,
        read: impl FnOnce() -> Result<Vec<u8>>,
    ) -> Result<Arc<DynamicImage>> {
        if let Some(image) = self.files.get(&file) {
            return Ok(image);
        }
        let image = Arc::new(
            image::load_from_memory(&read()?)
                .with_context(|| format!("file {file} is not a supported image"))?,
        );
        self.files.insert(file, Arc::clone(&image));
        Ok(image)
    }

    /// The picture of the layer or block part `layer`, cropped to what it
    /// paints; `None` when it paints nothing.
    pub(super) fn tiles(&self, session: &Session, layer: LayerId) -> Result<Option<Content>> {
        self.retain(session.tiles_hash(layer)?, || {
            Ok(assemble(session.tiles(layer, None)?)?
                .map(|pixels| Content::Pixels(Arc::new(pixels))))
        })
    }
}
