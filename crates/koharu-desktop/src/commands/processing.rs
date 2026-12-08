//! The pipeline's runs on the open project.

use std::{collections::BTreeSet, sync::Arc};

use koharu_pipeline::{Area, Event, Inpainter, PipelineConfig, RunId, Stage, Target};
use koharu_scene::{Change, LayerId};
use tauri::State;

use super::Result;
use crate::app::App;

/// Runs `stages` on `target`; each run's events go out as `pipeline`.
#[tauri::command]
#[specta::specta]
pub fn run_pipeline(app: State<'_, Arc<App>>, target: Target, stages: Vec<Stage>) -> Result<RunId> {
    Ok(app.process(target, stages.into_iter().collect(), None)?)
}

/// Fills the area the marquee, the lasso, and the magic wand marked with
/// `model` after `prompt`, or the inpainter's own prompt when there's none, as
/// Photoshop's Generative Fill does with the model its bar shows; `None` while
/// no area is marked. The model is this run's only, in the settings' place.
#[tauri::command]
#[specta::specta]
pub async fn fill(
    app: State<'_, Arc<App>>,
    prompt: Option<String>,
    model: Inpainter,
) -> Result<Option<RunId>> {
    tracing::info!(prompted = prompt.is_some(), %model, "fill");
    let Some((page, rect, pixels)) = app.screen.area().await.ok().flatten() else {
        return Ok(None);
    };
    let mut config = koharu_config::get::<PipelineConfig>()?;
    config.inpainter.model = model;
    let target = Target::Area {
        page,
        area: Area { rect, pixels },
        prompt,
        layer: None,
    };
    Ok(Some(app.process(
        target,
        BTreeSet::from([Stage::Inpaint]),
        Some(config),
    )?))
}

/// Shows `variation` of its fill and hides the others, as choosing one in
/// Photoshop's Properties panel draws it, decided under the project's lock, so
/// a variation a fill added meanwhile is hidden too.
#[tauri::command]
#[specta::specta]
pub async fn choose_variation(app: State<'_, Arc<App>>, variation: LayerId) -> Result<Change> {
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || {
        app.edit_with("choose_variation", |project| {
            koharu_pipeline::choose_variation(project, variation)
        })
    })
    .await??)
}

/// Deletes `variation` of its fill, showing a neighbour when no other shows,
/// and the fill with its last one, decided under the project's lock.
#[tauri::command]
#[specta::specta]
pub async fn delete_variation(app: State<'_, Arc<App>>, variation: LayerId) -> Result<Change> {
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || {
        app.edit_with("delete_layers", |project| {
            koharu_pipeline::delete_variation(project, variation)
        })
    })
    .await??)
}

/// Stops every run, running and queued; what they finished stays.
#[tauri::command]
#[specta::specta]
pub fn stop_pipeline(app: State<'_, Arc<App>>) {
    app.pipeline.stop();
}

/// Unloads every model the pipeline loaded once the GPU's current call ends,
/// freeing its memory as Photoshop's Edit → Purge frees memory; each loads
/// again when a stage next needs it.
#[tauri::command]
#[specta::specta]
pub fn unload(app: State<'_, Arc<App>>) {
    tracing::info!("unload");
    app.pipeline.unload();
}

/// What every run told so far, for an interface that loaded late.
#[tauri::command]
#[specta::specta]
pub fn get_pipeline_events(app: State<'_, Arc<App>>) -> Vec<Event> {
    app.pipeline.told()
}
