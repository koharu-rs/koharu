//! Koharu's Tauri-managed application state, commands, and lifecycle.

mod app;
mod batch;
mod commands;

pub use app::run;
pub use batch::{Batch, batch};
pub use commands::bindings;
