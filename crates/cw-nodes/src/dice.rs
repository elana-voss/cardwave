//! The dice of NODES (spec section 6): the app's own, from the system in a
//! chat and seeded in a test, so a test repeats exactly. They wrap `rand`'s
//! `StdRng`; a throw lies in [0, 1).
//!
//! Traps: a seed gives the same throws only with the same `rand` version, so
//! tests compare two runs of one seed, never throws written down; a test of
//! this crate that needs a given throw uses `Dice::fixed`, whose throws come
//! first: their queue is compiled only for the crate's tests, never in a chat.
//! `Dice::seeded` stays public for the other crates' tests.

#[cfg(test)]
use std::collections::VecDeque;

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// The dice a turn throws.
#[derive(Clone, Debug)]
pub struct Dice {
    rng: StdRng,
    /// Throws given by a test, thrown before the seeded ones.
    #[cfg(test)]
    fixed: VecDeque<f64>,
}

impl Dice {
    fn new(rng: StdRng) -> Dice {
        Dice {
            rng,
            #[cfg(test)]
            fixed: VecDeque::new(),
        }
    }

    /// Dice whose throws follow from `seed`, for a test.
    pub fn seeded(seed: u64) -> Dice {
        Dice::new(StdRng::seed_from_u64(seed))
    }

    /// Dice throwing `throws` first, then as seeded by 0, for a test.
    #[cfg(test)]
    pub(crate) fn fixed(throws: &[f64]) -> Dice {
        Dice {
            fixed: throws.iter().copied().collect(),
            ..Dice::seeded(0)
        }
    }

    /// One throw, in [0, 1).
    pub(crate) fn throw(&mut self) -> f64 {
        #[cfg(test)]
        if let Some(throw) = self.fixed.pop_front() {
            return throw;
        }
        self.rng.random::<f64>()
    }
}

impl Default for Dice {
    /// Dice seeded from the system, for a chat.
    fn default() -> Dice {
        Dice::new(StdRng::from_os_rng())
    }
}

/// The place in `weights` a throw `at` in [0, 1) falls on, each weighing its
/// own share; evenly when none weighs more than 0. `weights` is not empty.
pub(crate) fn pick(weights: &[f64], at: f64) -> usize {
    let last = weights.len().saturating_sub(1);
    let total: f64 = weights.iter().sum();
    if total <= 0.0 {
        // The throw is below 1, so the place is below the count.
        return ((at * weights.len() as f64) as usize).min(last);
    }
    let mut reached = 0.0;
    for (place, weight) in weights.iter().enumerate() {
        reached += weight;
        if at * total < reached {
            return place;
        }
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draw_weighs_each_by_its_share() {
        let weights = [0.25, 0.75];
        assert_eq!(
            [0.0, 0.2, 0.25, 0.9].map(|at| pick(&weights, at)),
            [0, 0, 1, 1]
        );
    }

    #[test]
    fn a_draw_of_weights_all_0_is_even() {
        let weights = [0.0, 0.0, 0.0];
        assert_eq!(
            [0.1, 0.4, 0.7, 0.999].map(|at| pick(&weights, at)),
            [0, 1, 2, 2]
        );
    }
}
