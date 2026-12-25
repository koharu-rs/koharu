//! The program, the user's own `agy` or the one Koharu downloads, and the
//! user's sign-in to it.

use std::{
    path::{Path, PathBuf},
    process::Stdio,
};

use anyhow::{Context as _, Result, ensure};
use tokio::process::Command;

/// The user's own program: on the `PATH`, or where its installer puts it,
/// which an app the desktop started may not have on its `PATH`.
fn own() -> Option<PathBuf> {
    let installed = match cfg!(windows) {
        true => dirs::data_local_dir()?.join("agy").join("bin"),
        false => dirs::home_dir()?.join(".local").join("bin"),
    };
    let path = std::env::var_os("PATH").unwrap_or_default();
    let folders = std::env::join_paths(std::env::split_paths(&path).chain([installed])).ok()?;
    which::which_in_global("agy", Some(folders)).ok()?.next()
}

/// The program, if this machine has one: the user's own, or Koharu's.
pub(super) fn installed() -> Option<PathBuf> {
    own().or_else(koharu_runtime::antigravity::installed)
}

/// The program to run, which Koharu downloads unless the user has their own.
pub(super) async fn get() -> Result<PathBuf> {
    match own() {
        Some(program) => Ok(program),
        None => koharu_runtime::antigravity::download().await,
    }
}

/// Whether the user is signed in to the program, if this machine has one.
pub(crate) async fn connected() -> bool {
    match installed() {
        Some(program) => signed_in(&program).await,
        None => false,
    }
}

/// Has the program sign the user in, which opens the browser itself.
pub(crate) async fn sign_in() -> Result<()> {
    let program = get().await?;
    // The user's other Antigravity programs share their sign-in.
    if signed_in(&program).await {
        return Ok(());
    }
    run(&program, &["login"]).await
}

/// Signs the user out of the program, and so of their other Antigravity
/// programs.
pub(crate) async fn sign_out() -> Result<()> {
    let program = installed().context("Antigravity's CLI isn't installed")?;
    run(&program, &["logout"]).await
}

async fn signed_in(program: &Path) -> bool {
    run(program, &["login", "--status"]).await.is_ok()
}

/// Runs `program` to its end, with no console window, and fails with what it
/// says when it does; dropped, it ends.
async fn run(program: &Path, arguments: &[&str]) -> Result<()> {
    let mut command = Command::new(program);
    command
        .args(arguments)
        .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true")
        .stdin(Stdio::null())
        .kill_on_drop(true);
    // `CREATE_NO_WINDOW`.
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    let output = command.output().await?;
    ensure!(
        output.status.success(),
        "Antigravity: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(())
}
