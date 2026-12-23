//! Koharu's desktop pets: what each one does, and the picture of her doing it.
//! It opens no window: the desktop shows the pictures, and tells a pet where
//! the pointer is and what Koharu is doing.

mod paint;
mod pet;

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use anyhow::{Context as _, Result, ensure};
use koharu_config::Section;
use serde::{Deserialize, Serialize};
use specta::Type;

pub use paint::{Painter, Picture};
pub use pet::{Area, Mood, Pet, Reaction};

/// Whether a pet is out, which one, and how tall she stands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type)]
#[serde(default)]
pub struct PetsConfig {
    pub enabled: bool,
    pub pet: PetId,
    /// Her height, in the screen's logical pixels.
    pub size: u32,
}

impl Default for PetsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            pet: PetId::default(),
            size: 230,
        }
    }
}

impl Section for PetsConfig {
    const NAME: &'static str = "pets";
}

/// One of a release's pets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum PetId {
    #[default]
    Koharu,
    DeepSeek,
}

impl PetId {
    /// Her key in `pet.json`.
    fn key(self) -> &'static str {
        match self {
            Self::Koharu => "koharu",
            Self::DeepSeek => "whale",
        }
    }
}

/// `pet.json`: the pets of a release, by their keys.
#[derive(Deserialize)]
struct Manifest {
    version: u32,
    pets: BTreeMap<String, Character>,
}

/// One pet, as `pet.json` describes her. Her lengths are in the rig's units,
/// in which she stands 1000 tall.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Character {
    /// Her files, from the folder `pet.json` is in.
    skeleton: String,
    atlas: String,
    idle: String,
    /// The point she hangs from, up and to the right of her feet.
    grip: (f64, f64),
    walk: Walk,
    /// What she does on her own, each as likely as its weight.
    ambient: BTreeMap<String, u32>,
    events: Events,
    /// The clips that play once and don't loop.
    once: BTreeSet<String>,
    /// The drawing each clip moves; a change of drawing plays `swap`.
    drawing: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Walk {
    clip: String,
    units_per_second: f64,
}

/// The clip for each thing that happens, of the ones Koharu tells a pet.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Events {
    greeting: String,
    hover: String,
    pickup: String,
    drop: String,
    click: String,
    click_while_reading: Option<String>,
    clicked_too_much: String,
    woken_up: Option<String>,
    asleep: String,
    translating: String,
    cleaning: String,
    waiting: String,
    done: String,
    failed: String,
}

impl Manifest {
    /// The format this crate reads.
    const VERSION: u32 = 1;

    fn character(folder: &Path, id: PetId) -> Result<Character> {
        let mut manifest: Self = serde_json::from_slice(&fs_err::read(folder.join("pet.json"))?)
            .context("pet.json doesn't read")?;
        ensure!(
            manifest.version == Self::VERSION,
            "pet.json is version {}, not {}",
            manifest.version,
            Self::VERSION
        );
        manifest
            .pets
            .remove(id.key())
            .with_context(|| format!("pet.json has no pet {}", id.key()))
    }
}
