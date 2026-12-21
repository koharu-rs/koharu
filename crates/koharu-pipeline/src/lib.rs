//! Koharu's models run over a project's pages: every stage on every page in
//! one click, or one stage by hand on a page, a block, or a painted area. The
//! README is the design.

mod config;
mod error;
mod event;
mod gpu;
mod pipeline;
mod request;
mod scheduler;
mod stages;

pub use config::PipelineConfig;
pub use error::{Error, Result};
pub use event::{Event, Outcome, RunId};
pub use pipeline::Pipeline;
pub use request::{Area, Onto, Request, Stage, Target};
pub use stages::translate::drawn::{
    export_lettering, export_lettering_transparent, import_lettering,
};
pub use stages::translate::lettering_fiducials::frame_lettering_sheet;
pub use stages::translate::lettering_workspace::{
    LetteringLayout, LetteringRegion, lettering_workspace_base, lettering_workspace_edit_base,
    lettering_workspace_fit, lettering_workspace_fresh_regions, lettering_workspace_native_preview,
    lettering_workspace_regions, lettering_workspace_render, lettering_workspace_reset,
    lettering_workspace_return,
};
pub use stages::{
    detect::{Detector, DetectorConfig, Thresholds},
    inpaint::{Inpainter, InpainterConfig},
    recognize::{Recognizer, RecognizerConfig},
    translate::{Mode, TranslatorConfig},
};
