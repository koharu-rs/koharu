//! Keeps G-SYNC off for Koharu. The window presents only when something
//! changes, so with G-SYNC on for windowed apps the display's refresh rate
//! follows each change and pause, and an OLED display's brightness with it.
//! NVIDIA's driver ships profiles that turn G-SYNC off for many desktop apps,
//! Photoshop among them, but none for Koharu.

use anyhow::{Context as _, Result};
use nvidia_profile::{Error, GSync, Profiles};

/// Adds a profile for Koharu to NVIDIA's driver with G-SYNC off, which the
/// driver takes from Koharu's next start. One that's there already, the user's
/// or NVIDIA's, stays as it is.
pub fn gsync() -> Result<()> {
    let profiles = match Profiles::load() {
        Err(Error::NoDriver) => return Ok(()),
        profiles => profiles?,
    };
    let executable = std::env::current_exe()?;
    if profiles.find(&executable)?.is_some() {
        return Ok(());
    }
    let profile = profiles.create("Koharu")?;
    // The name alone, for Koharu in any folder.
    profile.add(
        executable
            .file_name()
            .context("Koharu's executable has no name")?,
    )?;
    profile.set(GSync::SETTING, GSync::ForceOff as u32)?;
    profiles.save()?;
    tracing::info!("turned G-SYNC off for Koharu in NVIDIA's driver");
    Ok(())
}
