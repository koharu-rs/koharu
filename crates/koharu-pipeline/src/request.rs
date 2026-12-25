//! What a run is asked to do.

use std::collections::BTreeSet;

use koharu_scene::{LayerId, PageId, Rect};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::{Display, VariantArray};

use crate::PipelineConfig;

#[derive(Clone, Debug)]
pub struct InpaintingMask {
    pub page: EntityId,
    pub png: Arc<[u8]>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, Type)]
#[serde(tag = "operation", rename_all = "snake_case")]
pub enum Operation {
    #[default]
    Full,
    Through {
        stage: Stage,
    },
    Only {
        stage: Stage,
    },
    Stages {
        stages: Vec<Stage>,
    },
}

impl Operation {
    pub(crate) fn stages(&self) -> Result<Vec<Stage>> {
        let stages = match self {
            Self::Full => Stage::ALL.to_vec(),
            Self::Through {
                stage: Stage::Detection,
            } => vec![Stage::Detection],
            Self::Through { stage: Stage::Ocr } => vec![Stage::Detection, Stage::Ocr],
            Self::Through {
                stage: Stage::Scene,
            } => vec![Stage::Detection, Stage::Ocr, Stage::Scene],
            Self::Through {
                stage: Stage::Translation,
            } => {
                vec![Stage::Detection, Stage::Ocr, Stage::Translation]
            }
            Self::Through {
                stage: Stage::Inpainting,
            } => vec![Stage::Detection, Stage::Inpainting],
            Self::Only { stage } => vec![*stage],
            Self::Stages { stages } => Stage::ALL
                .into_iter()
                .filter(|stage| stages.contains(stage))
                .collect(),
        };
        if stages.is_empty() {
            bail!("at least one pipeline stage must be selected");
        }
        Ok(stages)
    }
}

#[derive(Clone)]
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
    /// Inpainting only. Its prompt goes ahead of the inpainter section's;
    /// LaMa, which takes none, ignores it.
    Area {
        page: PageId,
        area: Area,
        prompt: Option<String>,
        onto: Onto,
    },
}

/// Where a painted area's result goes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum Onto {
    /// A new raster on top of the page, limited by a layer mask to the area,
    /// as Photoshop's Generative Fill and Content-Aware Fill write one.
    New,
    /// A raster, or a block's clean-up, whose mask opens there.
    Layer(LayerId),
    /// Each part onto the raster or clean-up that shows there, under the
    /// lettering, and where only the scan does, onto the page's bottom
    /// raster.
    Shown,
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
