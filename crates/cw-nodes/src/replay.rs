//! The replay (spec 15), tests without tokens: per level, 1,000 seeded dice
//! of 20 turns each, played through `play_turn` as the app plays a turn.
//! First the roll alone, a ready node always at hand: the share of turns
//! with a firing against the spec's figures, and no node of rest 0 firing
//! twice. Then the roll with the pool's supply: a stand-in director, due by
//! `director::due`, entering nodes of scope "scene" by `director::numbers`
//! (wait 1 to 3 drawn by the same dice, lifetime 12, no condition, rest 0),
//! judged at every reply and printed at every 5th (`--nocapture`).
//!
//! Traps: a node the director enters on a turn is not ready on it (its wait
//! is at least 1), so nothing fires on turn 1 of a chat, which keeps the
//! every-reply shares below the roll alone's (Total chaos 0.812 of 0.86,
//! 2026-12-12). The dice are seeded, so a share repeats only with the same
//! `rand` version.

use serde_json::json;

use crate::director::{due, numbers};
use crate::node::testing::{chat, named, over};
use crate::{Dial, Dice, Node, Pool, Record, Rhythm, State, play_turn};

const SEEDS: u64 = 1_000;
const TURNS: u64 = 20;
const LEVELS: [Dial; 4] = [Dial::Gentle, Dial::Balanced, Dial::Bold, Dial::TotalChaos];
/// Spec 15's shares of turns with a firing, in `LEVELS`' order.
const FIGURES: [f64; 4] = [0.25, 0.41, 0.58, 0.86];

/// A node with nothing to change, of rest 0, its other parts `with`'s.
fn quiet(name: &str, with: serde_json::Value) -> Node {
    let parts = json!({ "kind": "event", "chance": 0.5, "rest": 0, "effects": {} });
    named(name, over(parts, with))
}

/// Whether a turn's record names a firing.
fn fired(record: &Record) -> bool {
    !record.fired.is_empty()
}

/// The roll alone at `dial`: the share of turns with a firing, and the
/// names of rest-0 nodes that fired twice in one chat.
fn roll_alone(dial: Dial) -> (f64, Vec<String>) {
    // 40 nodes of scope "chat", their wait over: at most two fire a turn, so
    // one is ready on every turn of 20.
    let mut stock = Pool::default();
    for at in 0..40 {
        stock.enter(quiet(&format!("n{at}"), json!({ "scope": "chat" })));
    }
    let mut before = State::default();
    stock.step(&mut before);
    stock.step(&mut before);
    let (mut turns, mut twice) = (0u64, Vec::new());
    for seed in 0..SEEDS {
        let (mut state, mut pool, mut dice) = (chat(), stock.clone(), Dice::seeded(seed));
        let mut names: Vec<String> = Vec::new();
        for _ in 0..TURNS {
            let record = play_turn(&mut state, &mut pool, dial, &mut dice, &[], true);
            turns += u64::from(fired(&record));
            for name in record.fired.into_iter().map(|fired| fired.name) {
                if names.contains(&name) {
                    twice.push(name);
                } else {
                    names.push(name);
                }
            }
        }
    }
    (turns as f64 / (SEEDS * TURNS) as f64, twice)
}

/// The roll with the stand-in director at `dial` and `rhythm`: the share of
/// turns with a firing.
fn with_director(dial: Dial, rhythm: Rhythm) -> f64 {
    let mut turns = 0u64;
    let mut made = 0u64;
    for seed in 0..SEEDS {
        let (mut state, mut pool, mut dice) = (chat(), Pool::default(), Dice::seeded(seed));
        for _ in 0..TURNS {
            let directed = due(&state, rhythm);
            if directed {
                // No node marks a change of scene, so only the setup run
                // takes the changed scene's number.
                let room = numbers(dial, rhythm, &state, &pool);
                let count = match state.director_turn() {
                    None => room.changed,
                    Some(_) => room.unchanged,
                };
                for _ in 0..count {
                    let wait = (1 + (dice.throw() * 3.0) as u64).min(3);
                    made += 1;
                    let node = quiet(
                        &format!("s{made}"),
                        json!({ "scope": "scene", "wait": wait, "lifetime": 12 }),
                    );
                    pool.enter(node);
                }
            }
            let record = play_turn(&mut state, &mut pool, dial, &mut dice, &[], directed);
            if directed {
                state.director_ran();
            }
            turns += u64::from(fired(&record));
        }
    }
    turns as f64 / (SEEDS * TURNS) as f64
}

/// The levels whose `shares` lie farther than `within` from `figures`, with
/// both, for the message.
fn off(shares: &[f64; 4], figures: &[f64; 4], within: f64) -> Vec<String> {
    LEVELS
        .iter()
        .zip(shares.iter().zip(figures))
        .filter(|(_, (share, figure))| (*share - *figure).abs() > within)
        .map(|(dial, (share, figure))| format!("{dial:?} {share:.3} (want {figure})"))
        .collect()
}

#[test]
fn the_roll_alone_fires_on_the_specs_share_of_turns_and_a_rest_0_node_once() {
    let mut shares = [0.0; 4];
    for (at, dial) in LEVELS.into_iter().enumerate() {
        let (share, twice) = roll_alone(dial);
        println!("replay, roll alone, {dial:?}: {share:.3}");
        assert!(twice.is_empty(), "{dial:?}: fired twice: {twice:?}");
        shares[at] = share;
    }
    let off = off(&shares, &FIGURES, 0.03);
    assert!(off.is_empty(), "off by more than 0.03: {off:?}");
}

#[test]
fn with_the_director_at_every_reply_the_shares_are_near_the_specs() {
    let shares = LEVELS.map(|dial| with_director(dial, Rhythm::Every1));
    for (dial, share) in LEVELS.iter().zip(shares) {
        println!("replay, director every reply, {dial:?}: {share:.3}");
    }
    let off = off(&shares, &FIGURES, 0.05);
    assert!(off.is_empty(), "off by more than 0.05: {off:?}");
}

#[test]
fn with_the_director_at_every_5th_reply_the_shares_are_printed() {
    for dial in LEVELS {
        let share = with_director(dial, Rhythm::Every5);
        println!("replay, director every 5th reply, {dial:?}: {share:.3}");
    }
}
