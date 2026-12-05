//! The projects folder and the open projects' tabs.

use std::sync::Arc;

use koharu_scene::ProjectId;
use tauri::State;

use super::Result;
use crate::app::{App, Tabs};

#[tauri::command]
#[specta::specta]
pub fn list_projects(app: State<'_, Arc<App>>) -> Result<Vec<String>> {
    Ok(app.library.list()?)
}

/// Creates a project and opens it in a new tab.
#[tauri::command]
#[specta::specta]
pub async fn create(app: State<'_, Arc<App>>, name: String) -> Result<()> {
    let app = Arc::clone(&app);
    tokio::task::spawn_blocking(move || app.create(&name)).await??;
    Ok(())
}

/// Opens a project in a new tab, or brings its tab forward when it's open.
#[tauri::command]
#[specta::specta]
pub async fn open(app: State<'_, Arc<App>>, name: String) -> Result<()> {
    let app = Arc::clone(&app);
    tokio::task::spawn_blocking(move || app.open(&app.library.path(&name)?)).await??;
    Ok(())
}

/// Deletes a project, closing it first if it's open.
#[tauri::command]
#[specta::specta]
pub async fn delete_project(app: State<'_, Arc<App>>, name: String) -> Result<()> {
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || {
        let open = app.projects.lock().at(&app.library.path(&name)?);
        if let Some(id) = open {
            app.close(id)?;
        }
        app.library.delete(&name)
    })
    .await??)
}

#[tauri::command]
#[specta::specta]
pub async fn bring_forward(app: State<'_, Arc<App>>, project: ProjectId) -> Result<()> {
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || app.bring(project)).await??)
}

#[tauri::command]
#[specta::specta]
pub async fn close(app: State<'_, Arc<App>>, project: ProjectId) -> Result<()> {
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || app.close(project)).await??)
}

/// The open projects' tabs, for an interface that loaded after they opened.
#[tauri::command]
#[specta::specta]
pub fn get_open_projects(app: State<'_, Arc<App>>) -> Tabs {
    app.tabs()
}
