//! Antigravity's CLI, as Google releases it. It's a program the user signs in
//! to and not a library a device needs, so it's downloaded for the sign-in.

use std::path::PathBuf;

use anyhow::Result;

use super::{Host, archive::unpack};
use crate::{store, transfer};

/// The release, by its version and build:
/// <https://antigravity.google/docs/changelog>.
const RELEASE: &str = "1.6.1-5833254750781440";

const PROGRAM: &str = match cfg!(windows) {
    true => "antigravity.exe",
    false => "antigravity",
};

fn version() -> PathBuf {
    store::root().join("antigravity").join(RELEASE)
}

/// The program in the store: this release, or the one an earlier Koharu
/// downloaded until [`download`] replaces it.
#[must_use]
pub fn installed() -> Option<PathBuf> {
    let version = version();
    let others = store::beside(&version);
    [version]
        .into_iter()
        .chain(others)
        .map(|version| version.join(PROGRAM))
        .find(|program| program.is_file())
}

/// The program of this release, downloaded first if the store doesn't have
/// it.
pub async fn download() -> Result<PathBuf> {
    let version = version();
    let release = match Host::current()? {
        Host::WindowsX64 => "windows-x64/cli_windows_x64.exe",
        Host::LinuxX64 => "linux-x64/cli_linux_x64.tar.gz",
        Host::LinuxArm64 => "linux-arm/cli_linux_arm64.tar.gz",
        Host::MacosArm64 => "darwin-arm/cli_mac_arm64.tar.gz",
    };
    let url = format!(
        "https://storage.googleapis.com/antigravity-public/antigravity-cli/{RELEASE}/{release}"
    );
    store::put(
        &version,
        version.clone(),
        |folder| folder.join(PROGRAM).is_file(),
        |stage| async move {
            // Windows' is the program itself.
            if cfg!(windows) {
                transfer::fetch(&url, &stage.join(PROGRAM)).await?;
            } else {
                let archive = stage.join("antigravity.tar.gz");
                transfer::fetch(&url, &archive).await?;
                unpack(archive, stage.clone(), &[PROGRAM]).await?;
            }
            Ok(stage)
        },
    )
    .await?;
    store::remove_others(vec![version.clone()]).await;
    Ok(version.join(PROGRAM))
}
