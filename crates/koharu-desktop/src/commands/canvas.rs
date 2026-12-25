//! What the interface sets on the canvas, and the window as it's composited.
//! The screen tells the camera when one of them moves it.

use std::{io::Cursor, sync::Arc};

use image::ImageFormat;
use koharu_canvas::{Brush, Colors, Grid, Rect, RubyEdit, Stamp, Story, Tool, Vec2, Wand};
use koharu_scene::{CharStyle, LayerId};
use serde::Deserialize;
use specta::Type;
use tauri::{State, ipc::Response};

use crate::app::App;

/// A canvas element's rectangle, in CSS pixels from the window's corner.
#[derive(Clone, Copy, Debug, Deserialize, Type)]
pub struct Viewport {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The canvas element's rectangle, or none while the interface lays out no
/// canvas element.
#[tauri::command]
#[specta::specta]
pub fn set_viewport(app: State<'_, Arc<App>>, viewport: Option<Viewport>) {
    app.screen.set_viewport(viewport.map(|element| {
        Rect::from_origin_size(
            (element.x, element.y),
            (element.width.max(0.0), element.height.max(0.0)),
        )
    }));
}

#[tauri::command]
#[specta::specta]
pub fn set_tool(app: State<'_, Arc<App>>, tool: Tool) {
    tracing::info!(?tool, "tool");
    app.screen.set_tool(Arc::clone(&app), tool);
}

#[tauri::command]
#[specta::specta]
pub fn set_brush(app: State<'_, Arc<App>>, brush: Brush) {
    app.screen.set_brush(brush);
}

#[tauri::command]
#[specta::specta]
pub fn set_wand(app: State<'_, Arc<App>>, wand: Wand) {
    app.screen.set_wand(wand);
}

#[tauri::command]
#[specta::specta]
pub fn set_stamp(app: State<'_, Arc<App>>, stamp: Stamp) {
    app.screen.set_stamp(stamp);
}

#[tauri::command]
#[specta::specta]
pub fn set_colors(app: State<'_, Arc<App>>, colors: Colors) {
    app.screen.set_colors(colors);
}

/// Whether the Story panel shows, and the text whose entry the pointer is
/// on, which the canvas numbers and outlines.
#[tauri::command]
#[specta::specta]
pub fn set_story(app: State<'_, Arc<App>>, story: Story) {
    app.screen.set_story(story);
}

/// Whether the page shows its scan alone, as Lightroom's Before view shows a
/// photo without its edits.
#[tauri::command]
#[specta::specta]
pub fn set_original(app: State<'_, Arc<App>>, original: bool) {
    app.screen.set_original(original);
}

/// Whether the rulers show along the canvas's top and left, as Photoshop's
/// View → Rulers.
#[tauri::command]
#[specta::specta]
pub fn set_rulers(app: State<'_, Arc<App>>, rulers: bool) {
    app.screen.set_rulers(rulers);
}

/// The grid over the page, and whether a drag snaps to it.
#[tauri::command]
#[specta::specta]
pub fn set_grid(app: State<'_, Arc<App>>, grid: Grid) {
    app.screen.set_grid(grid);
}

/// Fits the page in the canvas, as the fit shortcut does.
#[tauri::command]
#[specta::specta]
pub fn fit(app: State<'_, Arc<App>>) {
    app.screen.fit();
}

/// Zooms about the canvas's centre, `zoom` CSS pixels to a page pixel, as
/// the status bar's slider sets it.
#[tauri::command]
#[specta::specta]
pub fn set_zoom(app: State<'_, Arc<App>>, zoom: f64) {
    app.screen.zoom_to(zoom);
}

/// Zooms the whole interface, 1 its own size.
#[tauri::command]
#[specta::specta]
pub fn set_ui_zoom(app: State<'_, Arc<App>>, zoom: f64) {
    app.screen.set_ui_zoom(zoom);
}

/// Puts the view upright, as Photoshop's Reset View and a double click on its
/// Rotate View tool do.
#[tauri::command]
#[specta::specta]
pub fn reset_view(app: State<'_, Arc<App>>) {
    app.screen.reset_turn();
}

/// The selection the Layers panel made.
#[tauri::command]
#[specta::specta]
pub fn select(app: State<'_, Arc<App>>, layers: Vec<LayerId>) {
    app.screen.select(Arc::clone(&app), layers);
}

/// Brings a layer into view at the zoom the canvas has, as Find does with the
/// text it finds.
#[tauri::command]
#[specta::specta]
pub fn reveal(app: State<'_, Arc<App>>, layer: LayerId) {
    app.screen.reveal(layer);
}

/// Moves the selection `dx` and `dy` page pixels with the Move tool, as
/// Photoshop's arrow keys nudge it.
#[tauri::command]
#[specta::specta]
pub fn nudge(app: State<'_, Arc<App>>, dx: f64, dy: f64) {
    app.screen.nudge(Arc::clone(&app), Vec2::new(dx, dy));
}

/// Drops the area the marquee, the lasso, and the magic wand marked, as
/// Photoshop's Deselect does.
#[tauri::command]
#[specta::specta]
pub fn deselect(app: State<'_, Arc<App>>) {
    app.screen.deselect();
}

/// The type bar's character settings for the text being typed: the
/// selected characters take them, or at a caret the next ones typed.
#[tauri::command]
#[specta::specta]
pub fn style_typing(app: State<'_, Arc<App>>, patch: CharStyle) {
    app.screen.style_typing(patch);
}

/// Shows the selected characters of the text being typed with values the type
/// bar is still choosing, as a dragged number, or as they are without any.
#[tauri::command]
#[specta::specta]
pub fn preview_typing(app: State<'_, Arc<App>>, patch: Option<CharStyle>) {
    app.screen.preview_typing(patch);
}

/// What the type bar's ruby field does to the text being typed: it opens on the
/// selected characters, or on the base the caret is in, sets their ruby, and
/// closes.
#[tauri::command]
#[specta::specta]
pub fn annotate_typing(app: State<'_, Arc<App>>, edit: RubyEdit) {
    app.screen.annotate_typing(edit);
}

/// The window as it's composited, as PNG bytes: the canvas and CEF's paint
/// together, which a screenshot of the page alone can't show. A feedback
/// carries it, and checks from outside take it.
#[tauri::command]
pub async fn capture(app: State<'_, Arc<App>>) -> Result<Response, String> {
    let image = app
        .screen
        .capture()
        .await
        .map_err(|_| "the window closed before it drew".to_owned())?;
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    Ok(Response::new(png.into_inner()))
}
