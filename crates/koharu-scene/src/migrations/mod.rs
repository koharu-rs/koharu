//! What a file from an older version takes in this build's first write to
//! it: one module per version that changed the tables, named by that version,
//! run in order, each on a file the ones before it have already migrated.

use rusqlite::Connection;
use semver::Version;

use crate::Result;

mod v1_2_0;

/// What a migration does to a file.
type Migrate = fn(&Connection) -> Result<()>;

/// Each version that changed the tables, oldest first, with its migration.
const MIGRATIONS: [(Version, Migrate); 1] = [(Version::new(1, 2, 0), v1_2_0::migrate)];

/// Runs every migration from after `stored`, in `tx`.
pub(crate) fn migrate(tx: &Connection, stored: &Version) -> Result<()> {
    for (_, migrate) in MIGRATIONS.iter().filter(|(version, _)| stored < version) {
        migrate(tx)?;
    }
    Ok(())
}
