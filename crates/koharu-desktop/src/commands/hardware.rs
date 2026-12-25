//! The machine's GPUs, as Settings → Hardware and the page rail show them.

use koharu_runtime::Gpu;

/// Every GPU the runtime found, best first, once it started on the best,
/// which it does as Koharu launches, or failed to.
#[tauri::command]
#[specta::specta]
pub async fn get_hardware() -> Vec<Gpu> {
    koharu_runtime::hardware().await
}
