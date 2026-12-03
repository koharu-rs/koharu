//! What a report of a failure needs besides its message: which Koharu on
//! which system, and what its log last said.

use tauri::{AppHandle, Manager as _};
use tauri_runtime_cef::CefRuntime;

use super::Result;

/// The log's lines a report carries: what led up to a failure, and short
/// enough to paste into an issue.
const LINES: usize = 200;

/// `message`, a failure's, over Koharu's version, the system's name, and the
/// log's last lines, all with the user's home folder written `~`, which keeps
/// their name out of a report.
#[tauri::command]
#[specta::specta]
pub async fn get_report(handle: AppHandle<CefRuntime>, message: String) -> Result<String> {
    let package = handle.package_info();
    // Where tauri-plugin-log writes with no file name of its own.
    let log = handle
        .path()
        .app_log_dir()?
        .join(format!("{}.log", package.name));
    // A log that can't be read leaves the report its message, which is worth
    // pasting alone.
    let log = fs_err::tokio::read(log).await.unwrap_or_default();
    let log = String::from_utf8_lossy(&log);
    // Tauri logs every event it emits, and a download's progress alone fills
    // the log with them.
    let lines: Vec<_> = log
        .lines()
        .filter(|line| !line.contains("[tauri::manager]"))
        .collect();
    let report = format!(
        "Error: {message}\n\nKoharu {} on {} {}\n\nRecent log:\n{}",
        package.version,
        std::env::consts::OS,
        std::env::consts::ARCH,
        lines[lines.len().saturating_sub(LINES)..].join("\n"),
    );
    Ok(match dirs::home_dir() {
        Some(home) => report.replace(&*home.to_string_lossy(), "~"),
        None => report,
    })
}
