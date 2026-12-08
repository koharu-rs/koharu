//! What a run is asked to do.

use std::collections::BTreeSet;

use koharu_scene::{LayerId, PageId, Rect};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::{Display, VariantArray};

use crate::PipelineConfig;

/// One run: `stages` on a target, each page's in stage order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub target: Target,
    pub stages: BTreeSet<Stage>,
    /// For this run only; the pipeline's own otherwise.
    #[serde(default)]
    pub config: Option<PipelineConfig>,
}

/// What a run works on. It runs every stage it's given on everything it
/// names, replacing what's there, and never a stage it isn't given.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[derive(specta::Type)]
pub enum Target {
    /// Every page.
    Project,
    Pages(Vec<PageId>),
    /// Recognition, inpainting, or translation on blocks.
    Blocks(Vec<LayerId>),
    /// Inpainting only, onto `layer`, a raster or a block's clean-up, whose
    /// mask opens there, or else as a variation of the area's fill: a group
    /// limited by a layer mask to the area, holding a raster for each result
    /// and showing the newest, which a fill of the same area adds to, as
    /// Photoshop's Generative Fill adds variations to its Generative Layer.
    /// Its prompt goes ahead of the inpainter section's; LaMa, which takes
    /// none, ignores it.
    Area {
        page: PageId,
        area: Area,
        prompt: Option<String>,
        layer: Option<LayerId>,
    },
}

/// A stage, in the order a page's stages run.
#[derive(
    Clone,
    Copy,
    Debug,
    Display,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    Serialize,
    Deserialize,
    JsonSchema,
    VariantArray,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[derive(specta::Type)]
pub enum Stage {
    Detect,
    Recognize,
    Inpaint,
    Translate,
}

/// A painted area of a page: a byte a pixel over `rect`, in page pixels,
/// painted where it isn't 0.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, specta::Type)]
pub struct Area {
    pub rect: Rect,
    pub pixels: Vec<u8>,
}

impl Area {
    /// The BLAKE3 hash of its rectangle and pixels, in hex, which its fill
    /// keeps as `fill.area` and a fill of the same area finds it by.
    pub fn key(&self) -> String {
        let Rect {
            x,
            y,
            width,
            height,
        } = self.rect;
        let mut hasher = blake3::Hasher::new();
        for bytes in [
            x.to_le_bytes(),
            y.to_le_bytes(),
            width.to_le_bytes(),
            height.to_le_bytes(),
        ] {
            hasher.update(&bytes);
        }
        hasher.update(&self.pixels);
        hasher.finalize().to_hex().to_string()
    }
}
