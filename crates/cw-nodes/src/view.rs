//! The testing view's data (docs/nodes-spec.md, section 13): a kept reply's
//! goal, phase and scene (place, time, present, details), each character's
//! values (those that stand out first), the pool with its timers and whether
//! each condition holds now, the block as sent (none where none was) and the
//! turn's record (its roll, drawn nodes and director's run, none: not due);
//! plain types the UI reads as they are.
//!
//! Traps: the values are listed under the engine's names (`joy`, `trust`), as
//! data; the record goes out as it is kept, its TypeScript type generated
//! from cw-nodes' types (`TurnRecord` and those it holds).

use serde::Serialize;
use serde_json::Value as Json;
use ts_rs::TS;

use crate::state::{Body, Emotion, Target, Toward};
use crate::{Kept, Record};

/// A kept reply in the testing view.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct View {
    pub turn: u64,
    pub goal: String,
    pub phase: String,
    pub place: String,
    pub time_of_day: String,
    pub present: Vec<String>,
    /// The scene's details, at most two (`consts::DETAILS_MOST`).
    pub details: Vec<String>,
    pub characters: Vec<CharacterView>,
    pub pool: Vec<NodeView>,
    /// The block as it was sent with the reply; none where none was.
    #[ts(type = "string | null")]
    pub block: Option<String>,
    /// The turn's `Record` as kept: its `director` of none means the
    /// director was not due (a record from before it was noted no longer
    /// reads, `Kept`).
    pub record: Record,
}

/// A character by its chat number, its values the largest from zero first.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct CharacterView {
    pub id: String,
    pub values: Vec<ValueView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ValueView {
    pub name: String,
    pub value: f64,
}

/// A node of the pool: its timers as the pool keeps them.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct NodeView {
    pub name: String,
    pub kind: String,
    pub chance: f64,
    pub wait: u32,
    pub lifetime: u32,
    #[ts(type = "number | null")]
    pub quiet_through: Option<u64>,
    pub holds: bool,
}

/// The testing view of a kept reply.
pub fn view(kept: &Kept) -> View {
    let state = &kept.state;
    let scene = state.scene();
    View {
        turn: state.turn(),
        goal: state.goal().to_string(),
        phase: word(&state.phase()),
        place: scene.place().to_string(),
        time_of_day: scene.time_of_day().to_string(),
        present: scene.present().to_vec(),
        details: scene.details().to_vec(),
        characters: (state.characters())
            .map(|(id, character)| CharacterView {
                id: id.to_string(),
                values: values(|target| character.value(target)),
            })
            .collect(),
        pool: (kept.pool.timers())
            .map(|(node, wait, lifetime, quiet_through)| NodeView {
                name: node.name().to_string(),
                kind: word(&node.kind()),
                chance: node.chance(),
                wait,
                lifetime,
                quiet_through,
                holds: node.condition().holds(state),
            })
            .collect(),
        block: Some(kept.block.clone()).filter(|block| !block.is_empty()),
        record: kept.record.clone(),
    }
}

/// Every value of a character, the largest from zero first; a toward value
/// named `toward_<name>`, as its emotion of the same name differs.
fn values(value: impl Fn(Target) -> f64) -> Vec<ValueView> {
    let emotions = Emotion::ALL.map(|e| (word(&e), value(Target::Emotion(e))));
    let body = Body::ALL.map(|b| (word(&b), value(Target::Body(b))));
    let toward = Toward::ALL.map(|t| (format!("toward_{}", word(&t)), value(Target::Toward(t))));
    let mut values: Vec<ValueView> = (emotions.into_iter().chain(body).chain(toward))
        .map(|(name, value)| ValueView { name, value })
        .collect();
    values.sort_by(|a, b| b.value.abs().total_cmp(&a.value.abs()));
    values
}

/// A unit enum's serde name; of a one-field enum (a value's target,
/// `{"emotion": "fear"}`), its field's name.
pub(crate) fn word<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(Json::String(word)) => word,
        Ok(Json::Object(map)) => (map.values().next())
            .and_then(Json::as_str)
            .unwrap_or_default()
            .to_string(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::testing::{chat, written};
    use crate::{Node, Pool, Scene};
    use serde_json::json;

    /// A kept reply shows its scene whole, its character's values the
    /// largest first, and each node's timers and whether its
    /// condition holds now.
    #[test]
    fn a_kept_reply_shows_its_state_and_pool() {
        let mut state = chat();
        let details = vec![
            "rain on the window".to_string(),
            "a cold hearth".to_string(),
        ];
        let present = vec!["3".to_string()];
        state.set_scene(Scene::new(
            "the inn",
            Some(crate::TimeOfDay::Night),
            present.clone(),
            details.clone(),
        ));
        state.set("3", Target::Emotion(Emotion::Fear), 0.3);
        state.set("3", Target::Emotion(Emotion::Joy), 0.6);
        state.set("3", Target::Toward(Toward::Trust), 0.9);
        let mut pool = Pool::default();
        for with in [
            json!({ "name": "knock", "rest": 3 }),
            json!({ "name": "rain", "kind": "environment", "lifetime": 1, "condition": "chat.time == \"day\"" }),
        ] {
            pool.enter(Node::read(&written(with), &state).unwrap());
        }
        pool.fired("knock", &state).unwrap();
        let kept = Kept {
            state,
            pool,
            ..Kept::default()
        };
        let shown = view(&kept);
        assert_eq!(
            (shown.place.as_str(), shown.time_of_day.as_str()),
            ("the inn", "night")
        );
        assert_eq!((shown.present, shown.details), (present, details));
        let values = &shown.characters[0].values;
        let first: Vec<(&str, f64)> = values[..4]
            .iter()
            .map(|v| (v.name.as_str(), v.value))
            .collect();
        assert_eq!(
            first[..3],
            [("toward_trust", 0.9), ("joy", 0.6), ("fear", 0.3)]
        );
        assert_eq!(first[3].1, 0.0);
        assert_eq!(values.len(), 19);
        let timers: Vec<_> = (shown.pool.iter())
            .map(|node| {
                (
                    node.name.as_str(),
                    node.kind.as_str(),
                    node.wait,
                    node.lifetime,
                    node.quiet_through,
                    node.holds,
                )
            })
            .collect();
        // No block was sent; one sent is shown as it was.
        assert_eq!(shown.block, None);
        let sent = Kept {
            block: "[Story direction] The door opens.".into(),
            ..kept.clone()
        };
        assert_eq!(view(&sent).block.as_deref(), Some(sent.block.as_str()));
        assert_eq!(
            timers,
            [
                // Fired on turn 0 at rest 3: a new lifetime of 3 and 12.
                ("knock", "event", 2, 15, Some(3), true),
                // A lifetime of 1 raised to its wait plus 3.
                ("rain", "environment", 2, 5, None, false),
            ]
        );
    }
}
