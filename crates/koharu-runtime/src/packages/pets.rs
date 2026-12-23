//! The desktop pets, as koharu-rs/pets releases them: every pet, with its
//! artists' credits and terms. No device needs them, so they're downloaded
//! once a pet comes out.

use std::path::PathBuf;

use anyhow::Result;

use super::archive::unpack;
use crate::{store, transfer};

const RELEASE: &str = "v45";

/// The folder of this release, downloaded first if the store doesn't have
/// it.
pub async fn download() -> Result<PathBuf> {
    let version = store::root().join("pets").join(RELEASE);
    let folder = store::put(
        &version,
        version.clone(),
        |folder| folder.join("pet.json").is_file(),
        |stage| async move {
            let url = format!(
                "https://github.com/koharu-rs/pets/releases/download/{RELEASE}/resources.tar.gz"
            );
            let archive = stage.join("pets.tar.gz");
            transfer::fetch(&url, &archive).await?;
            unpack(archive, stage.clone(), &["**/*"]).await?;
            Ok(stage)
        },
    )
    .await?;
    store::remove_others(vec![version]).await;
    Ok(folder)
}
