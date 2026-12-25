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
pub use progress::{Progress, ProgressSink};
pub use report::{Committer, Report, RunStatus, StageOutput};
pub use request::{InpaintingMask, Operation, Request, StopToken};
pub use resources::{DeviceResources, ResourceSnapshot};
pub use scope::{Bounds, Scope};
pub use stage::Stage;
pub use stages::{
    Flux2KleinConfig, KoharuLayoutRFDetrSeg2XLConfig, LayoutReadingOrder, RoremMixedConfig,
};

use images::ImageCache;
use model_cell::ModelCell;

#[cfg(test)]
mod tests;
