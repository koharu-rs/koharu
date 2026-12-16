//! The open document's last scan. Serializing scans, not edits, lets a batch
//! of changes share the work already done for unchanged pages.

use std::sync::Arc;

use anyhow::Context as _;
use koharu_renderer::Finding;
use tauri::State;

use super::Result;
use crate::app::App;

#[tauri::command]
#[specta::specta]
pub async fn preflight(app: State<'_, Arc<App>>) -> Result<Vec<Finding>> {
    let tools = {
        let open = app.project.lock();
        app.tools(open.as_ref().context("no project is open")?)
    };
    Ok(tokio::task::spawn_blocking(move || tools.check_texts(None))
        .await??
        .1)
}
