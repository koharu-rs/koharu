//! Koharu's scene graph: Photoshop's layers, a page background, and the parts
//! of a manga page as typed kinds. The README is the design.

mod change;
mod color;
mod edit;
mod error;
mod ids;
mod kinds;
mod layer;
mod migrations;
mod project;
mod query;
mod session;
mod store;
mod text;
mod tiles;
mod values;

pub use change::{
    Change, ComponentChange, ComponentOwner, EntityChange, RelationChange, ValueChangeKind,
};
pub use component::{Component, ValidationContext};
pub use components::{
    Asset, AssetInput, AssetMetadata, AssetRole, Authored, DetectionAnalysis, DetectionLabel,
    EntityOrigin, FontStyle, Generation, Geometry, Group, LanguageTag, OcrAnalysis, Origin, Page,
    PageDraft, PageScene, Point, Project, RasterLayer, RasterLayerKind, Region, RegionKind, Relation,
    RelationKind, SourceText, TextAlignment, TextContent, TextDirection, TextGroup, TextLayout,
    TextLayoutKind, TextRole, Translation, Typography, Visibility, WritingMode,
};
pub use document::{AnalysisRegionRef, GroupRef, TextContentRef, TextLayerRef};
pub use edit::{At, Edit, RemovePolicy};
pub use error::{Error, Result};
pub use icu_locale_core::{LanguageIdentifier, subtags::Script};
pub use ids::{Hash, LayerId, PageId, ProjectId, Ref, Revision, Uuid};
pub use kinds::*;
pub use layer::{Attributes, Layer, NewLayer, PixelFormat};
pub use project::{Background, Meta, Page, Project, locked_inside};
pub use query::{Answer, PageSummary, PlainText, ProjectAnswer, Query};
pub use session::{EXTENSION, Session};
pub use text::{CharStyle, Emphasis, Face, Kernel, Orientation, RichText, Span, Text, TextStyle};
pub use tiles::{Tile, Tiles};
pub use values::*;
