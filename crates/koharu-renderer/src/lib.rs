//! Renders Koharu scene pages with vello: layout, retained layer content,
//! and the GPU passes that draw it.

mod config;
pub mod fonts;
mod frame;
mod gpu;
mod pixels;
mod renderer;
mod script;
mod text;

pub use config::RendererConfig;
pub use frame::{Drawn, Frame, Raster};
pub use gpu::{Drawing, Gpu};
pub use pixels::image_reader;
pub use renderer::{Finding, PreflightCache, PreflightIssue, PreflightSeverity, Renderer};
pub use text::{Label, Lettering, ResolvedText, TextRun};
