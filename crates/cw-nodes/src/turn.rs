//! A turn's changes to the state (spec section 4, "How the values move"): the
//! director's first, then each fired node's in their order, each against the
//! value as it then stands; then lockouts, then fading.
//!
//! One change is first cut to its source's size (the director's 0.3, toward
//! the user 0.1; a node's 0.5 and 0.3), then every value resists it by
//! (1 - value x 0.8), up and down; every value stops at 0 and 1. An emotion
//! risen in a turn by more than 0.4 (its changes added up after resistance)
//! locks its opposite from rising for the next 3 turns. What a turn could not
//! apply is told in its [`Record`], never applied in part; the rest of the
//! record (draws, firings, scopes, follow-ups) is `play_turn`'s. A node's
//! changes apply as it fires (`State::fire`), so a second draw reads them.
//! The turn counter is raised before, by step 3 (`Pool::step`), never here.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::consts::{
    BODY_FADE, DIRECTOR_CHANGE_MOST, DIRECTOR_TOWARD_MOST, EMOTION_FADE, LOCK_RISE, LOCK_TURNS,
    LOWEST, NODE_CHANGE_MOST, NODE_TOWARD_MOST, RESISTANCE,
};
use crate::director::Directed;
use crate::lists::{bounded, flag, know, log};
use crate::roll::Draw;
use crate::state::{Emotion, Target, Value};
use crate::{Effects, Kind, State};

/// One change the director or a node makes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    /// A character's value moved by `by` (negative: down).
    Value {
        character: String,
        target: Target,
        by: f64,
    },
    /// A character learns what `topic` is, as sure as `sure`.
    Know {
        character: String,
        topic: String,
        value: Value,
        sure: f64,
    },
    /// A flag set, the character's or, with none, the chat's.
    Flag {
        character: Option<String>,
        name: String,
        value: Value,
    },
    /// A line of the event log.
    Event { line: String, weight: f64 },
}

/// A change a turn did not apply, and why.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Dropped {
    /// It named a character not in the chat.
    NoCharacter { character: String },
    /// It would have raised an emotion a lockout holds.
    Locked { character: String, emotion: Emotion },
    /// It was a new flag and the list was full.
    FlagsFull {
        character: Option<String>,
        name: String,
    },
}

/// What a turn did, for the testing view and to be kept: what was rolled,
/// what fired, what changed. `State::end_turn` fills `dropped`, `play_turn`
/// the rest.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[ts(rename = "TurnRecord")]
pub struct Record {
    pub turn: u64,
    /// The turn's draw.
    pub roll: Draw,
    /// At Total chaos, after a node fired, the second draw.
    pub second: Option<Draw>,
    /// The nodes that fired, in their order.
    pub fired: Vec<Fired>,
    pub dropped: Vec<Dropped>,
    /// A winner changed the phase.
    pub phase_ended: bool,
    /// A winner marked a change of scene, and its nodes and texts left.
    pub scene_ended: bool,
    /// The follow-ups that entered the pool.
    pub follow_ups: Vec<String>,
    /// The nodes the pool's cap pushed out as the follow-ups entered.
    pub pushed_out: Vec<String>,
    /// The director's or setup run of the turn; none: it was not due. A
    /// record kept before it was noted no longer reads (`Kept::from_json`),
    /// its state counting as none (docs/nodes-spec.md, section 14): its
    /// own `deserialize_with` makes the field required, as serde reads a
    /// missing `Option` as none.
    #[serde(deserialize_with = "Option::deserialize")]
    pub director: Option<Directed>,
}

/// A node that fired, with what it changed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct Fired {
    pub name: String,
    pub kind: Kind,
    pub effects: Effects,
}

impl State {
    /// Step 2's half of the turn: applies the director's changes, before the
    /// roll reads the state; [`State::end_turn`] finishes it.
    pub(crate) fn begin_turn(&mut self, director: &[Change]) -> Turning {
        let mut turning = Turning {
            record: Record {
                turn: self.turn,
                ..Record::default()
            },
            moved: BTreeMap::new(),
        };
        for change in director {
            self.apply(change, Source::Director, &mut turning);
        }
        turning
    }

    /// Step 5: a fired node's changes, in their order, as it fires.
    pub(crate) fn fire(&mut self, turning: &mut Turning, changes: &[Change]) {
        for change in changes {
            self.apply(change, Source::Node, turning);
        }
    }

    /// Step 6: lockouts and fading over what the whole turn moved.
    pub(crate) fn end_turn(&mut self, turning: Turning) -> Record {
        let Turning { record, mut moved } = turning;
        let turn = self.turn;
        for (id, character) in &mut self.characters {
            let its = moved.remove(id).unwrap_or_default();
            for emotion in Emotion::ALL {
                if its.rise[emotion as usize] > LOCK_RISE {
                    character.locked_through[emotion.opposite() as usize] = turn + LOCK_TURNS;
                }
            }
            for (at, value) in character.emotions.iter_mut().enumerate() {
                if !its.emotions[at] {
                    *value = (*value - EMOTION_FADE[at]).max(LOWEST);
                }
            }
            for (at, value) in character.body.iter_mut().enumerate() {
                if !its.body[at] {
                    *value = (*value - BODY_FADE).max(LOWEST);
                }
            }
        }
        record
    }

    fn apply(&mut self, change: &Change, source: Source, turning: &mut Turning) {
        let Turning { record, moved } = turning;
        let turn = self.turn;
        match change {
            Change::Value {
                character: id,
                target,
                by,
            } => {
                let Some(character) = self.characters.get_mut(id) else {
                    record.dropped.push(Dropped::NoCharacter {
                        character: id.clone(),
                    });
                    return;
                };
                if let Target::Emotion(emotion) = *target
                    && *by > 0.0
                    && character.locked(emotion, turn)
                {
                    record.dropped.push(Dropped::Locked {
                        character: id.clone(),
                        emotion,
                    });
                    return;
                }
                let slot = character.slot_mut(*target);
                let before = *slot;
                let by = if by.is_finite() { *by } else { 0.0 };
                let most = source.most(*target);
                let by = by.clamp(-most, most) * (1.0 - before * RESISTANCE);
                *slot = bounded(before + by);
                if by == 0.0 {
                    return; // A change of 0 is no change: the value still fades.
                }
                let its = moved.entry(id.clone()).or_default();
                match *target {
                    Target::Emotion(emotion) => {
                        its.emotions[emotion as usize] = true;
                        its.rise[emotion as usize] += *slot - before;
                    }
                    Target::Body(body) => its.body[body as usize] = true,
                    Target::Toward(_) => {}
                }
            }
            Change::Know {
                character: id,
                topic,
                value,
                sure,
            } => match self.characters.get_mut(id) {
                Some(character) => know(&mut character.knowledge, topic, value.clone(), *sure),
                None => record.dropped.push(Dropped::NoCharacter {
                    character: id.clone(),
                }),
            },
            Change::Flag {
                character: owner,
                name,
                value,
            } => {
                let flags = match owner {
                    None => &mut self.flags,
                    Some(id) => match self.characters.get_mut(id) {
                        Some(character) => &mut character.flags,
                        None => {
                            record.dropped.push(Dropped::NoCharacter {
                                character: id.clone(),
                            });
                            return;
                        }
                    },
                };
                if !flag(flags, name, value.clone()) {
                    record.dropped.push(Dropped::FlagsFull {
                        character: owner.clone(),
                        name: name.trim().to_string(),
                    });
                }
            }
            Change::Event { line, weight } => log(&mut self.events, line, turn, *weight),
        }
    }
}

/// Where a change comes from, which sets its size (spec 4, "Size").
#[derive(Clone, Copy)]
enum Source {
    Director,
    Node,
}

impl Source {
    /// The most one change of this source moves `target`, up or down.
    fn most(self, target: Target) -> f64 {
        match (self, target) {
            (Source::Director, Target::Toward(_)) => DIRECTOR_TOWARD_MOST,
            (Source::Director, _) => DIRECTOR_CHANGE_MOST,
            (Source::Node, Target::Toward(_)) => NODE_TOWARD_MOST,
            (Source::Node, _) => NODE_CHANGE_MOST,
        }
    }
}

/// A turn begun by the director's changes and not yet ended: its record so
/// far and what it moved.
pub(crate) struct Turning {
    record: Record,
    moved: BTreeMap<String, Moved>,
}

/// What a turn's changes moved of one character: which values (they do not
/// fade) and each emotion's rise, added up after resistance.
#[derive(Default)]
struct Moved {
    emotions: [bool; 8],
    body: [bool; 6],
    rise: [f64; 8],
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::{FLAGS_MOST, LOCK_TURNS};
    use crate::node::testing::{firing, pool, wins};
    use crate::state::{Body, Toward};
    use crate::{Dial, play_turn};

    const NEAR: f64 = 1e-9;

    /// A turn played as the chat plays it, with the director's changes and,
    /// when `fired` holds them, a node making those changes that fires.
    fn run(state: &mut State, director: &[Change], fired: Option<Vec<Change>>) -> Record {
        let nodes: Vec<_> = fired
            .map(|changes| firing("fired", changes))
            .into_iter()
            .collect();
        let fires = nodes.len();
        let mut pool = pool(nodes);
        let record = play_turn(
            state,
            &mut pool,
            Dial::Balanced,
            &mut wins(),
            director,
            true,
        );
        assert_eq!(record.fired.len(), fires, "the test's node fired");
        record
    }

    fn by(target: Target, by: f64) -> Change {
        Change::Value {
            character: "mira".into(),
            target,
            by,
        }
    }

    fn joy(change: f64) -> Change {
        by(Target::Emotion(Emotion::Joy), change)
    }

    /// A state with one character, "mira", `target` set to `value`.
    fn at(target: Target, value: f64) -> State {
        let mut state = State::default();
        state.join("mira");
        state.set("mira", target, value);
        state
    }

    fn value(state: &State, target: Target) -> f64 {
        state
            .character("mira")
            .map_or(f64::NAN, |mira| mira.value(target))
    }

    /// `target` at `from` after one turn of `change`.
    fn moved(target: Target, from: f64, change: f64) -> f64 {
        let mut state = at(target, from);
        run(&mut state, &[], Some(vec![by(target, change)]));
        value(&state, target)
    }

    #[test]
    fn a_value_stops_at_its_limits() {
        let fear = Target::Emotion(Emotion::Fear);
        assert!((moved(fear, 0.9, 0.5) - 1.0).abs() < NEAR);
        assert!((moved(fear, 0.1, -0.5)).abs() < NEAR);
        assert!((moved(fear, 1.0, 0.3) - 1.0).abs() < NEAR);
    }

    #[test]
    fn emotions_and_body_values_resist_by_their_value_up_and_down() {
        let fear = Target::Emotion(Emotion::Fear);
        let pain = Target::Body(Body::Pain);
        assert!((moved(fear, 0.0, 0.3) - 0.3).abs() < NEAR);
        assert!((moved(pain, 0.0, 0.3) - 0.3).abs() < NEAR);
        // At 1 a fifth: a fall of 0.5 gives 0.1.
        assert!((moved(fear, 1.0, -0.5) - 0.9).abs() < NEAR);
        assert!((moved(fear, 0.5, 0.2) - (0.5 + 0.2 * 0.6)).abs() < NEAR);
        assert!((moved(pain, 0.5, -0.2) - (0.5 - 0.2 * 0.6)).abs() < NEAR);
    }

    #[test]
    fn values_toward_the_user_resist_too() {
        let trust = Target::Toward(Toward::Trust);
        assert!((moved(trust, 0.0, 0.2) - 0.2).abs() < NEAR);
        assert!((moved(trust, 0.5, 0.2) - (0.5 + 0.2 * 0.6)).abs() < NEAR);
        assert!((moved(trust, 1.0, -0.2) - (1.0 - 0.2 * 0.2)).abs() < NEAR);
    }

    #[test]
    fn one_change_is_cut_to_its_sources_size() {
        let joy = Target::Emotion(Emotion::Joy);
        let trust = Target::Toward(Toward::Trust);
        let directed = |target: Target, change: f64| {
            let mut state = at(target, 0.5);
            run(&mut state, &[by(target, change)], None);
            value(&state, target)
        };
        // At 0.5 a change takes 0.6 of itself.
        assert!((directed(joy, 0.9) - (0.5 + 0.3 * 0.6)).abs() < NEAR);
        assert!((directed(joy, -0.9) - (0.5 - 0.3 * 0.6)).abs() < NEAR);
        assert!((directed(trust, 0.9) - (0.5 + 0.1 * 0.6)).abs() < NEAR);
        assert!((moved(joy, 0.5, 0.9) - (0.5 + 0.5 * 0.6)).abs() < NEAR);
        assert!((moved(trust, 0.5, -0.9) - (0.5 - 0.3 * 0.6)).abs() < NEAR);
    }

    #[test]
    fn the_directors_changes_come_first_then_each_nodes_against_the_value_then() {
        let mut state = at(Target::Emotion(Emotion::Joy), 0.0);
        run(&mut state, &[joy(0.3)], Some(vec![joy(0.3)]));
        assert!((value(&state, Target::Emotion(Emotion::Joy)) - 0.528).abs() < NEAR);
    }

    #[test]
    fn a_value_nothing_changed_fades_by_its_rate_not_below_zero() {
        let surprise = Target::Emotion(Emotion::Surprise);
        let anger = Target::Emotion(Emotion::Anger);
        let hunger = Target::Body(Body::Hunger);
        let mut state = at(surprise, 0.5);
        state.set("mira", anger, 0.05);
        state.set("mira", hunger, 0.5);
        run(&mut state, &[], None);
        assert!((value(&state, surprise) - 0.2).abs() < NEAR);
        assert_eq!(value(&state, anger), 0.0);
        assert!((value(&state, hunger) - 0.45).abs() < NEAR);
    }

    #[test]
    fn a_value_changed_this_turn_does_not_fade() {
        let mut state = at(Target::Emotion(Emotion::Joy), 0.0);
        run(&mut state, &[joy(0.2)], None);
        assert!((value(&state, Target::Emotion(Emotion::Joy)) - 0.2).abs() < NEAR);
    }

    #[test]
    fn a_change_of_0_is_no_change_and_the_value_fades() {
        let mut state = at(Target::Emotion(Emotion::Fear), 0.5);
        run(&mut state, &[by(Target::Emotion(Emotion::Fear), 0.0)], None);
        let faded = 0.5 - EMOTION_FADE[Emotion::Fear as usize];
        assert!((value(&state, Target::Emotion(Emotion::Fear)) - faded).abs() < NEAR);
    }

    #[test]
    fn values_toward_the_user_never_fade() {
        let trust = Target::Toward(Toward::Trust);
        let mut state = at(trust, 0.7);
        run(&mut state, &[], None);
        assert_eq!(value(&state, trust), 0.7);
    }

    /// Whether sadness is locked after joy took `changes` in one turn from 0.
    fn sadness_locked_after(changes: &[f64]) -> bool {
        let mut state = at(Target::Emotion(Emotion::Joy), 0.0);
        let changes: Vec<Change> = changes.iter().map(|&change| joy(change)).collect();
        run(&mut state, &[], Some(changes));
        let record = run(
            &mut state,
            &[by(Target::Emotion(Emotion::Sadness), 0.1)],
            None,
        );
        record.dropped.contains(&Dropped::Locked {
            character: "mira".into(),
            emotion: Emotion::Sadness,
        })
    }

    #[test]
    fn a_rise_over_the_limit_locks_the_opposite_and_one_at_it_does_not() {
        assert!(sadness_locked_after(&[0.41]));
        assert!(!sadness_locked_after(&[0.40]));
    }

    #[test]
    fn a_turns_rises_add_up_after_resistance_to_lock() {
        assert!(sadness_locked_after(&[0.25, 0.25]));
    }

    #[test]
    fn a_lock_holds_three_turns_and_the_fourth_is_free() {
        let sadness = Target::Emotion(Emotion::Sadness);
        let mut state = at(Target::Emotion(Emotion::Joy), 0.0);
        run(&mut state, &[], Some(vec![joy(0.5)]));
        for _ in 0..LOCK_TURNS {
            let record = run(&mut state, &[by(sadness, 0.2)], None);
            assert_eq!(record.dropped.len(), 1);
            assert_eq!(value(&state, sadness), 0.0);
        }
        let record = run(&mut state, &[by(sadness, 0.2)], None);
        assert!(record.dropped.is_empty());
        assert!((value(&state, sadness) - 0.2).abs() < NEAR);
    }

    #[test]
    fn a_locked_emotion_still_falls() {
        let sadness = Target::Emotion(Emotion::Sadness);
        let mut state = at(sadness, 0.5);
        run(&mut state, &[], Some(vec![joy(0.5)]));
        let faded = 0.5 - EMOTION_FADE[Emotion::Sadness as usize];
        let record = run(&mut state, &[by(sadness, -0.25)], None);
        assert!(record.dropped.is_empty());
        let fallen = faded - 0.25 * (1.0 - faded * RESISTANCE);
        assert!((value(&state, sadness) - fallen).abs() < NEAR);
    }

    #[test]
    fn a_new_flag_in_a_full_list_is_dropped_and_noted() {
        let mut state = State::default();
        let flags: Vec<Change> = (0..=FLAGS_MOST)
            .map(|at| Change::Flag {
                character: None,
                name: format!("flag {at}"),
                value: Value::YesNo(true),
            })
            .collect();
        let record = run(&mut state, &flags, None);
        assert_eq!(state.flags().len(), FLAGS_MOST);
        let last = format!("flag {FLAGS_MOST}");
        assert_eq!(
            record.dropped,
            vec![Dropped::FlagsFull {
                character: None,
                name: last
            }]
        );
    }

    #[test]
    fn a_change_to_a_character_not_in_the_chat_is_dropped_and_noted() {
        let mut state = State::default();
        let record = run(&mut state, &[joy(0.2)], None);
        assert_eq!(
            record.dropped,
            vec![Dropped::NoCharacter {
                character: "mira".into()
            }]
        );
    }

    #[test]
    fn knowledge_and_event_lines_reach_the_state_with_the_turn() {
        let mut state = State::default();
        state.join("mira");
        let know = Change::Know {
            character: "mira".into(),
            topic: "the key".into(),
            value: Value::YesNo(true),
            sure: 0.7,
        };
        let event = Change::Event {
            line: "The ledger is gone".into(),
            weight: 0.8,
        };
        run(&mut state, &[know], Some(vec![event]));
        assert_eq!(
            state.character("mira").map(|mira| mira.knowledge().len()),
            Some(1)
        );
        assert_eq!(
            state
                .events()
                .first()
                .map(|event| (event.line(), event.turn())),
            Some(("The ledger is gone", 1))
        );
    }
}
