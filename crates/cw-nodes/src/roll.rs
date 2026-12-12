//! Choosing what fires (spec sections 6 and 9): the dial's level and rate,
//! a turn's draw (the likelihood, the dial's rate plus the pressure at most 1,
//! kept with both, its roll, the ready nodes and the one drawn by its chance) and the pressure
//! carried to the next turn.
//!
//! Traps: the roll is thrown on every turn, also with none ready; a second
//! die picks the node only when the roll won and one is ready. The second
//! draw of Total chaos is `play_turn`'s, after the first's effects.

use serde::{Deserialize, Serialize};

use crate::consts::{DIAL_RATE, PRESSURE_MOST, PRESSURE_RISE};
use crate::dice::{Dice, pick};
use crate::{Pool, State};

/// How much NODES stirs a chat; Off is no turn at all, the chat's to keep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Dial {
    Gentle,
    #[default]
    Balanced,
    Bold,
    TotalChaos,
}

/// How often the director runs (spec section 10), the chat's to keep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Rhythm {
    #[default]
    Every1,
    Every2,
    Every3,
    Every5,
}

impl Dial {
    /// How likely a node fires on a turn, before the pressure (spec 9).
    pub fn rate(self) -> f64 {
        DIAL_RATE[self as usize]
    }
}

impl Rhythm {
    /// N: the director runs when its last run is so many turns back.
    pub fn every(self) -> u64 {
        match self {
            Rhythm::Every1 => 1,
            Rhythm::Every2 => 2,
            Rhythm::Every3 => 3,
            Rhythm::Every5 => 5,
        }
    }
}

/// One draw of a turn, for the testing view: its likelihood with the rate
/// and pressure it is made of (spec 13), whether its roll won, the nodes
/// ready then and the one drawn, if any. Kept in `nodes_states`: a changed
/// form here rides on the reset step of the same unreleased build.
/// The likelihood is written out for the view but never read back: it is
/// worked out from rate and pressure, by `new` and when read (`Stored`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[serde(from = "Stored")]
pub struct Draw {
    likelihood: f64,
    pub rate: f64,
    pub pressure: f64,
    pub won: bool,
    pub ready: Vec<String>,
    pub drawn: Option<String>,
}

/// `Draw` as read: its stored likelihood, if any, is left out.
#[derive(Deserialize)]
struct Stored {
    rate: f64,
    pressure: f64,
    won: bool,
    ready: Vec<String>,
    drawn: Option<String>,
}

impl From<Stored> for Draw {
    fn from(stored: Stored) -> Draw {
        Draw::new(
            (stored.rate, stored.pressure),
            stored.won,
            stored.ready,
            stored.drawn,
        )
    }
}

impl Draw {
    /// A draw at `rate` plus `pressure`, its likelihood worked out from them.
    pub fn new(
        (rate, pressure): (f64, f64),
        won: bool,
        ready: Vec<String>,
        drawn: Option<String>,
    ) -> Draw {
        Draw {
            likelihood: likelihood(rate, pressure),
            rate,
            pressure,
            won,
            ready,
            drawn,
        }
    }

    /// The roll's likelihood: the rate plus the pressure, at most 1.
    pub fn likelihood(&self) -> f64 {
        self.likelihood
    }
}

/// A roll's likelihood: its rate plus the pressure, at most 1.
pub(crate) fn likelihood(rate: f64, pressure: f64) -> f64 {
    (rate + pressure).min(1.0)
}

/// A draw at `rate` plus `pressure` among the nodes ready now: the roll,
/// and when it won and one is ready, one drawn, each weighted by its chance.
pub(crate) fn draw(
    state: &State,
    pool: &Pool,
    directed: bool,
    (rate, pressure): (f64, f64),
    dice: &mut Dice,
) -> Draw {
    let (ready, chances): (Vec<String>, Vec<f64>) = pool
        .ready(state, directed)
        .map(|node| (node.name().to_string(), node.chance()))
        .unzip();
    let won = dice.throw() < likelihood(rate, pressure);
    let drawn = (won && !ready.is_empty()).then(|| ready[pick(&chances, dice.throw())].clone());
    Draw::new((rate, pressure), won, ready, drawn)
}

/// After the turn: back at 0 when a node fired, else 0.05 more, at most 0.25.
pub(crate) fn press(state: &mut State, fired: bool) {
    let pressure = if fired {
        0.0
    } else {
        (state.pressure() + PRESSURE_RISE).min(PRESSURE_MOST)
    };
    state.set_pressure(pressure);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::node::testing::{chat, named};

    #[test]
    fn the_likelihood_is_the_dials_rate_plus_the_pressure_at_most_1() {
        let dials = [Dial::Gentle, Dial::Balanced, Dial::Bold, Dial::TotalChaos];
        assert_eq!(dials.map(Dial::rate), [0.15, 0.35, 0.55, 0.85]);
        assert_eq!(likelihood(Dial::Gentle.rate(), 0.1), 0.15 + 0.1);
        assert_eq!(likelihood(Dial::TotalChaos.rate(), 0.25), 1.0);
    }

    /// A pool of a node ready now, one waiting and one whose condition fails.
    fn three() -> (State, Pool) {
        let mut pool = Pool::default();
        for node in [
            named("ready", json!({ "kind": "character", "chance": 1 })),
            named("waiting", json!({ "kind": "event", "wait": 2 })),
            named(
                "unmet",
                json!({ "kind": "pause", "condition": "chat.time == \"night\"" }),
            ),
        ] {
            pool.enter(node);
        }
        let mut state = chat();
        // The turn of entry, then the first on which a wait of 1 is over.
        pool.step(&mut state);
        pool.step(&mut state);
        (state, pool)
    }

    #[test]
    fn a_won_roll_draws_one_of_the_ready_nodes() {
        let (state, pool) = three();
        let drawn = draw(
            &state,
            &pool,
            true,
            (0.25, 0.1),
            &mut Dice::fixed(&[0.34, 0.9]),
        );
        assert_eq!(
            drawn,
            Draw::new(
                (0.25, 0.1),
                true,
                vec!["ready".into()],
                Some("ready".into())
            )
        );
        assert_eq!(drawn.likelihood(), 0.25 + 0.1);
    }

    #[test]
    fn a_draws_likelihood_is_written_out_and_worked_out_again_when_read() {
        let draw = Draw::new((0.75, 0.5), true, vec![], None);
        let mut written = serde_json::to_value(&draw).unwrap();
        assert_eq!(written["likelihood"], 1.0);
        written["likelihood"] = 0.3.into();
        let read: Draw = serde_json::from_value(written).unwrap();
        assert_eq!(read.likelihood(), 1.0);
    }

    #[test]
    fn a_lost_roll_draws_none() {
        let (state, pool) = three();
        let drawn = draw(&state, &pool, true, (0.35, 0.0), &mut Dice::fixed(&[0.35]));
        assert!(!drawn.won);
        assert_eq!(drawn.drawn, None);
    }

    #[test]
    fn the_draw_weighs_each_ready_node_by_its_chance() {
        let mut pool = Pool::default();
        pool.enter(named("light", json!({ "kind": "event", "chance": 0.25 })));
        pool.enter(named("heavy", json!({ "kind": "event", "chance": 0.75 })));
        let mut state = chat();
        pool.step(&mut state);
        pool.step(&mut state);
        let drawn = |at: f64| {
            draw(
                &state,
                &pool,
                true,
                (1.0, 0.0),
                &mut Dice::fixed(&[0.0, at]),
            )
            .drawn
        };
        assert_eq!(drawn(0.2), Some("light".into()));
        assert_eq!(drawn(0.3), Some("heavy".into()));
    }

    #[test]
    fn a_won_roll_with_none_ready_draws_none() {
        let drawn = draw(
            &chat(),
            &Pool::default(),
            true,
            (1.0, 0.0),
            &mut Dice::fixed(&[0.0]),
        );
        assert!(drawn.won);
        assert_eq!(drawn.drawn, None);
    }

    #[test]
    fn the_pressure_rises_each_quiet_turn_to_025_and_a_firing_ends_it() {
        let mut state = chat();
        let mut seen = Vec::new();
        for _ in 0..6 {
            press(&mut state, false);
            seen.push(state.pressure());
        }
        assert_eq!(seen, [0.05, 0.1, 0.15000000000000002, 0.2, 0.25, 0.25]);
        press(&mut state, true);
        assert_eq!(state.pressure(), 0.0);
    }
}
