//! What is kept of NODES (spec section 11), as JSON for the store:
//! [`Kept`], kept on each reply made with NODES (the whole state after the
//! turn, the pool, the turn's record and the block as sent), and
//! [`KeptAnswer`], the director's or setup run's answer as it came with its
//! verdicts, kept on the message the reply follows.
//!
//! Traps: the pool is read back against the stored state ([`Pool::from_stored`]),
//! so a node whose condition no longer reads is left out; the rest comes back
//! equal. An answer kept before `unread` became a code (English text) no
//! longer reads and is taken as none (spec 14).

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::turn::Record;
use crate::{Pool, Run, State, Unread, Verdict};

/// A reply's NODES: the state after its turn and what the turn did.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Kept {
    pub state: State,
    pub pool: Pool,
    pub record: Record,
    /// The block as sent with the reply (Continue sends it again).
    pub block: String,
}

/// `Kept`'s stored form, the pool not yet read again.
#[derive(Deserialize)]
struct Stored {
    state: State,
    pool: Json,
    record: Record,
    block: String,
}

impl Kept {
    pub fn to_json(&self) -> String {
        // Every part is plain data with text keys, which serde_json writes.
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Reads a kept reply back; its pool against its state.
    pub fn from_json(json: &str) -> Result<Kept, serde_json::Error> {
        let stored: Stored = serde_json::from_str(json)?;
        Ok(Kept {
            pool: Pool::from_stored(stored.pool, &stored.state)?,
            state: stored.state,
            record: stored.record,
            block: stored.block,
        })
    }
}

/// A director's or setup run's answer as it came, and what of it was cut,
/// refused or dropped; `unread` says why none of it could be read, a code.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct KeptAnswer {
    pub run: Run,
    pub text: String,
    pub verdicts: Vec<Verdict>,
    pub unread: Option<Unread>,
}

impl KeptAnswer {
    pub fn to_json(&self) -> String {
        // Plain data with text keys, which serde_json writes.
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(json: &str) -> Result<KeptAnswer, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::node::testing::{chat, named, written};
    use crate::state::Emotion;
    use crate::{Dial, Dice, Node, play_turn};

    #[test]
    fn a_whole_state_is_read_back_equal() {
        let mut state = chat();
        state.join("4");
        let mut pool = Pool::default();
        let nodes = [
            named(
                "fright",
                json!({ "kind": "event", "chance": 1, "rest": 2, "lasting": 3,
                        "condition": "character.3.emotion.fear < 0.9",
                        "effects": { "values": [ { "path": "character.3.emotion.fear", "change": 0.5 } ],
                                     "scene_change": true },
                        "follow_ups": [ written(json!({ "name": "after" })) ] }),
            ),
            named(
                "later",
                json!({ "kind": "pause", "chance": 0.5, "wait": 4 }),
            ),
        ];
        for node in nodes {
            pool.enter(node);
        }
        // The turn of entry passed, so a wait of 1 is over on the turn played.
        pool.step(&mut State::default());
        let record = play_turn(
            &mut state,
            &mut pool,
            Dial::Balanced,
            &mut Dice::fixed(&[0.0, 0.0]),
            &[],
            true,
        );
        assert!(state.scene_awaits() && !pool.texts().is_empty());
        assert!(state.character("3").unwrap().locked(Emotion::Anger, 2));
        state.line_shown();
        // The state's new parts of spec 4 and 11 come back too.
        assert!(state.due().is_some() && state.happened().len() == 1);
        // The record's draws and the director's run, a cut one too, come back.
        assert!(record.roll.won && record.roll.drawn.is_some());
        let mut record = record;
        record.second = Some(crate::Draw::new(
            (0.35, 0.05),
            false,
            vec!["later".into()],
            None,
        ));
        record.director = Some(crate::Directed {
            run: Run::Director,
            outcome: crate::Outcome::Cut,
            input: 900,
            output: 3_000,
            estimated: true,
        });
        let kept = Kept {
            state,
            pool,
            record,
            block: "[Story direction]".into(),
        };
        assert_eq!(Kept::from_json(&kept.to_json()).unwrap(), kept);
    }

    #[test]
    fn a_node_whose_condition_no_longer_reads_is_left_out() {
        let mut state = chat();
        state.join("4");
        let mut pool = Pool::default();
        let four = written(json!({ "name": "four", "condition": "character.4.emotion.joy > 0.5" }));
        let four = Node::read(&four, &state).unwrap();
        pool.enter(four);
        let mut json: Json = serde_json::from_str(
            &Kept {
                state,
                pool,
                ..Kept::default()
            }
            .to_json(),
        )
        .unwrap();
        json["state"]["characters"]
            .as_object_mut()
            .unwrap()
            .remove("4");
        let back = Kept::from_json(&json.to_string()).unwrap();
        assert_eq!(back.pool.nodes().count(), 0);
    }

    /// A record's director of none means it was not due; a record kept
    /// before the director was noted does not read, so its state counts as
    /// none (spec 14), never as a turn the director was not due.
    #[test]
    fn a_record_kept_before_the_director_was_noted_does_not_read() {
        let kept = Kept::default().to_json();
        assert!(Kept::from_json(&kept).unwrap().record.director.is_none());
        let mut json: Json = serde_json::from_str(&kept).unwrap();
        json["record"].as_object_mut().unwrap().remove("director");
        assert!(Kept::from_json(&json.to_string()).is_err());
    }

    #[test]
    fn a_kept_answer_is_read_back_equal() {
        let answer = KeptAnswer {
            run: Run::Setup,
            text: "<think>…</think>{\"goal\": \"Leave.\"}".into(),
            verdicts: vec![Verdict::Cut {
                part: "goal".into(),
            }],
            unread: None,
        };
        assert_eq!(KeptAnswer::from_json(&answer.to_json()).unwrap(), answer);
    }
}
