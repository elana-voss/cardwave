//! The schema: the steps that make the database what this build reads (in
//! schema/steps/, appended to the last file there), and `migrate`, which runs those
//! not yet run. Its tests are in schema/tests.rs.

use anyhow::{Context, bail};
use cw_core::{Code, Fail};
use rusqlite::Connection;

mod steps;

/// The `what` of the refusal of a database a newer Cardwave wrote.
pub(crate) const NEWER: &str = "newer_database";

pub(super) fn migrate(conn: &mut Connection) -> anyhow::Result<()> {
    let done = conn.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))? as usize;
    let known = steps::all().count();
    if done > known {
        bail!(
            Fail::said(
                Code::NotReadable,
                format!(
                    "the database was written by a newer Cardwave (schema {done}, this build knows {})",
                    known
                )
            )
            .with("what", NEWER)
        );
    }
    for (i, step) in steps::all().enumerate().skip(done) {
        let tx = conn.transaction()?;
        tx.execute_batch(step)
            .with_context(|| format!("schema step {} failed", i + 1))?;
        tx.pragma_update(None, "user_version", i as u32 + 1)?;
        tx.commit()?;
    }
    Ok(())
}

/// Number of schema steps this build knows.
pub fn schema_version() -> usize {
    steps::all().count()
}

#[cfg(test)]
mod tests;
