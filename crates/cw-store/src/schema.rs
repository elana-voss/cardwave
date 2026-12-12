//! The schema: the steps that make the database what this build reads (in
//! schema/steps/, appended to the last file there), and `migrate`, which runs those
//! not yet run. Its tests are in schema/tests.rs.
//!
//! The floor (`steps::FLOOR`): the oldest release whose database this build reads. A
//! consolidation folds the steps up to it into one that counts as all of them
//! (`steps::FOLDED`); a database that ran some but not all of those is refused,
//! untouched, with the floor to install first (`BELOW_FLOOR`).

use anyhow::{Context, bail};
use cw_core::{Code, Fail};
use rusqlite::Connection;

mod steps;

/// The `what` of the refusal of a database a newer Cardwave wrote.
pub(crate) const NEWER: &str = "newer_database";

/// The `what` of the refusal of a database older than the floor.
pub(crate) const BELOW_FLOOR: &str = "below_floor";

/// The oldest Cardwave release whose database this build reads.
pub(crate) use steps::FLOOR;

pub(super) fn migrate(conn: &mut Connection) -> anyhow::Result<()> {
    let all: Vec<&str> = steps::all().collect();
    run(conn, &all, steps::FOLDED, FLOOR)
}

/// Runs those of `steps` not yet run, the first of which stands for `folded` steps (0: for itself).
fn run(conn: &mut Connection, steps: &[&str], folded: usize, floor: &str) -> anyhow::Result<()> {
    let done = conn.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))? as usize;
    // The first step leaves `folded` in user_version, each after it one more.
    let offset = folded.saturating_sub(1);
    let known = steps.len() + offset;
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
    if done > 0 && done < folded {
        bail!(
            Fail::said(
                Code::NotReadable,
                format!(
                    "the database was written by a Cardwave older than {floor}, which this build cannot read: install Cardwave {floor} first, open it once, then this version"
                )
            )
            .with("what", BELOW_FLOOR)
            .with("floor", floor)
        );
    }
    let from = if done == 0 { 0 } else { done - offset };
    for (i, step) in steps.iter().enumerate().skip(from) {
        let number = i + offset + 1;
        let tx = conn.transaction()?;
        tx.execute_batch(step)
            .with_context(|| format!("schema step {number} failed"))?;
        tx.pragma_update(None, "user_version", number as u32)?;
        tx.commit()?;
    }
    Ok(())
}

/// Number of schema steps this build knows.
pub fn schema_version() -> usize {
    steps::all().count() + steps::FOLDED.saturating_sub(1)
}

#[cfg(test)]
mod tests;
