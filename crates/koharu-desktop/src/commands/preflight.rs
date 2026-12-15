//! The open document's last scan. Serializing scans, not edits, lets a batch
//! of changes share the work already done for unchanged pages.

use std::sync::Arc;

use anyhow::Context as _;
use koharu_renderer::Finding;
use koharu_scene::{PageId, Revision};
use tauri::State;

use super::Result;
use crate::app::App;

impl App {
    pub(super) fn check_texts(
        &self,
        pages: Option<&[PageId]>,
    ) -> anyhow::Result<(Revision, Vec<Finding>)> {
        let (session, cache) = {
            let open = self.project.lock();
            let open = open.as_ref().context("no project is open")?;
            (Arc::clone(&open.session), Arc::clone(&open.preflight))
        };
        let mut cache = cache.lock();
        let (project, revision) = {
            let session = session.lock();
            (session.project(), session.revision())
        };
        let report = cache.scan(&self.renderer, project, pages)?;
        Ok((revision, report))
    }
}

#[tauri::command]
#[specta::specta]
pub async fn preflight(app: State<'_, Arc<App>>) -> Result<Vec<Finding>> {
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || app.check_texts(None))
        .await??
        .1)
}
