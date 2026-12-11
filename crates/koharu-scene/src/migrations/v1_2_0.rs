//! 1.2.0: a project holds its `meta`. The write that migrates a file writes
//! its project row whole, `meta` included, since reading filled it in.

use rusqlite::Connection;

use crate::Result;

pub(super) fn migrate(tx: &Connection) -> Result<()> {
    tx.execute(
        "ALTER TABLE project ADD COLUMN meta TEXT NOT NULL DEFAULT '{}'",
        [],
    )?;
    Ok(())
}
