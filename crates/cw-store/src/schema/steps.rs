//! The schema's steps, in files in order (`first`, `second`, `third`,
//! `fourth`), each
//! step appended at the end of the last file and never changed once released;
//! `schema::migrate` runs those not yet run. A consolidation release folds the
//! steps up to the floor into one, sets `FOLDED` and raises `FLOOR`.

mod first;
mod fourth;
mod second;
mod third;

/// Schema steps, applied in order, as the slices of their files;
/// `user_version` counts how many have run. Append only: a released step
/// never changes.
const MIGRATIONS: &[&[&str]] = &[first::STEPS, second::STEPS, third::STEPS, fourth::STEPS];

/// The floor: the oldest release whose database this build reads, which the release's feed names
/// (tools/release_feed.py) and below which a `legacy(<version>)` mark fails the check (tools/legacy.py).
pub(crate) const FLOOR: &str = "0.1.0";

/// How many steps the first one stands for since a consolidation folded them into it; 0 while none has.
pub(super) const FOLDED: usize = 0;

/// Every step, in order.
pub(super) fn all() -> impl Iterator<Item = &'static str> + Clone {
    MIGRATIONS.iter().flat_map(|part| part.iter().copied())
}
