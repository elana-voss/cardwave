//! The schema's steps, in files in order (`first`, `second`, `third`,
//! `fourth`), each
//! step appended at the end of the last file and never changed once released;
//! `schema::migrate` runs those not yet run.

mod first;
mod fourth;
mod second;
mod third;

/// Schema steps, applied in order, as the slices of their files;
/// `user_version` counts how many have run. Append only: a released step
/// never changes.
const MIGRATIONS: &[&[&str]] = &[first::STEPS, second::STEPS, third::STEPS, fourth::STEPS];

/// Every step, in order.
pub(super) fn all() -> impl Iterator<Item = &'static str> + Clone {
    MIGRATIONS.iter().flat_map(|part| part.iter().copied())
}
