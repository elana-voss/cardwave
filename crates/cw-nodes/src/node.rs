//! A node (spec sections 5 and 17): its parts, read from its written JSON
//! when it enters the pool by [`Node::read`] or `Node::read_mended` (the
//! reading, mended where it can be, is `node/read.rs`); refused only with no
//! text or a condition that cannot be read ([`NodeRefusal`]). The origin is
//! set by the app, never read.
//!
//! Traps: a node whose name is missing or unreadable has an empty one until
//! the pool gives it one (`Pool::enter`), as it does for a taken name. The
//! effects' item readers (`WrittenValue` and the like) give a `Why`, never a
//! refusal: they serve the director's answer too, where an item naming a
//! character not in the chat is dropped, as a node's is left out. A refusal
//! names its part (`NodeRefusal::part`), the answer's verdict under it. A
//! node read back by serde has its condition unread until `read_again` (the
//! pool's). A whole number written as `3.0` reads as 3.

mod read;

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::condition::{Of, Path, free_name, path};
use crate::state::{Kind, Phase, State, Value};
use crate::turn::Change;
use crate::{Condition, Refusal, Why};

pub(crate) use read::Mend;

/// Who wrote a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// The director.
    Invented,
    /// A card's author (not in version 1).
    Written,
}

/// When a node leaves the pool, and its lasting text with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// It belongs to this scene and leaves when the scene changes.
    Scene,
    /// It fits anywhere and stays.
    Chat,
}

/// What a node changes when it fires.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ts_rs::TS)]
pub struct Effects {
    /// Values, flags, knowledge and the event line, in that order.
    pub changes: Vec<Change>,
    pub goal: Option<String>,
    pub phase: Option<Phase>,
    pub scene_change: bool,
}

/// A node, read and checked. Its serde form keeps the condition as written;
/// read back, the condition is unread until [`Node::read_again`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    name: String,
    origin: Origin,
    kind: Kind,
    chance: f64,
    wait: u32,
    rest: u32,
    lasting: u32,
    lifetime: u32,
    scope: Scope,
    #[serde(with = "crate::condition::as_written")]
    condition: Condition,
    text: String,
    effects: Effects,
    follow_ups: Vec<Node>,
}

/// Why a node was refused when it entered the pool: only these (spec 7); an
/// effect is never one, it is left out (`Why` from the item readers below).
#[derive(Clone, Debug, PartialEq)]
pub enum NodeRefusal {
    /// The node is no JSON object.
    NotAnObject,
    /// The text is missing, null, blank or no text.
    NoText,
    /// The condition is present but no text.
    ConditionNotAText,
    /// The condition cannot be read or names something unknown.
    Condition(Refusal),
}

impl fmt::Display for NodeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NodeRefusal::NotAnObject => write!(f, "not a node: no object"),
            NodeRefusal::NoText => write!(f, "the part text is missing"),
            NodeRefusal::ConditionNotAText => write!(f, "the condition is no text"),
            NodeRefusal::Condition(refusal) => refusal.fmt(f),
        }
    }
}

impl std::error::Error for NodeRefusal {}

impl NodeRefusal {
    /// Its code for the testing view.
    pub(crate) fn why(&self) -> Why {
        match self {
            NodeRefusal::NotAnObject => Why::NotAnObject,
            NodeRefusal::NoText => Why::NoText,
            NodeRefusal::ConditionNotAText => Why::ConditionNotAText,
            NodeRefusal::Condition(refusal) => refusal.into(),
        }
    }

    /// The node's part it was refused for (`text`, `condition`); none when
    /// the whole is no node.
    pub(crate) fn part(&self) -> Option<&'static str> {
        match self {
            NodeRefusal::NotAnObject => None,
            NodeRefusal::NoText => Some("text"),
            NodeRefusal::ConditionNotAText | NodeRefusal::Condition(_) => Some("condition"),
        }
    }
}

impl From<Refusal> for NodeRefusal {
    fn from(refusal: Refusal) -> Self {
        NodeRefusal::Condition(refusal)
    }
}

/// A value's change, a node's or the director's.
#[derive(Deserialize)]
pub(crate) struct WrittenValue {
    pub(crate) path: String,
    pub(crate) change: f64,
}

/// A flag set, a node's or the director's.
#[derive(Deserialize)]
pub(crate) struct WrittenFlag {
    path: String,
    value: Value,
}

/// Knowledge written, a node's or the director's.
#[derive(Deserialize)]
pub(crate) struct WrittenKnow {
    /// The character's number, as a number or a text.
    character: Json,
    topic: String,
    value: Value,
    pub(crate) sure: f64,
}

impl WrittenValue {
    /// The change, its path a character's value in the chat.
    pub(crate) fn read(self, state: &State) -> Result<Change, Why> {
        match path(&self.path, state).map_err(|refusal| Why::from(&refusal))? {
            Path::Character(character, Of::Value(target)) => Ok(Change::Value {
                character,
                target,
                by: self.change,
            }),
            _ => Err(Why::NotAValue),
        }
    }
}

impl WrittenFlag {
    /// The flag, the chat's or a character's in the chat.
    pub(crate) fn read(self, state: &State) -> Result<Change, Why> {
        let (character, name) =
            match path(&self.path, state).map_err(|refusal| Why::from(&refusal))? {
                Path::ChatFlag(name) => (None, name),
                Path::Character(character, Of::Flag(name)) => (Some(character), name),
                _ => return Err(Why::NotAFlag),
            };
        Ok(Change::Flag {
            character,
            name,
            value: self.value,
        })
    }
}

impl WrittenKnow {
    /// The record, its character in the chat and its topic a free name.
    pub(crate) fn read(self, state: &State) -> Result<Change, Why> {
        let character = match self.character {
            Json::String(number) => number,
            Json::Number(number) => whole(&number).ok_or(Why::Unreadable)?.to_string(),
            _ => return Err(Why::Unreadable),
        };
        if state.character(&character).is_none() {
            return Err(Why::NoCharacter);
        }
        Ok(Change::Know {
            character,
            topic: free_name(&self.topic).map_err(|refusal| Why::from(&refusal))?,
            value: self.value,
            sure: self.sure,
        })
    }
}

/// A line of the event log, a node's or the director's.
#[derive(Deserialize)]
pub(crate) struct WrittenEvent {
    pub(crate) text: String,
    pub(crate) weight: f64,
}

impl Node {
    /// Reads a node of section 17's form against `state`'s chat, mended as
    /// spec 7 says; its origin is "invented".
    pub fn read(written: &Json, state: &State) -> Result<Node, NodeRefusal> {
        Node::read_mended(written, state).map(|(node, _)| node)
    }

    /// As [`Node::read`], with what was mended.
    pub(crate) fn read_mended(
        written: &Json,
        state: &State,
    ) -> Result<(Node, Vec<Mend>), NodeRefusal> {
        Node::read_at(written, state, 0, "")
    }

    /// Its name given by the pool.
    pub(crate) fn rename(&mut self, name: String) {
        self.name = name;
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn origin(&self) -> Origin {
        self.origin
    }
    pub fn kind(&self) -> Kind {
        self.kind
    }
    pub fn chance(&self) -> f64 {
        self.chance
    }
    pub fn wait(&self) -> u32 {
        self.wait
    }
    pub fn rest(&self) -> u32 {
        self.rest
    }
    pub fn lasting(&self) -> u32 {
        self.lasting
    }
    pub fn lifetime(&self) -> u32 {
        self.lifetime
    }
    pub fn scope(&self) -> Scope {
        self.scope
    }
    pub fn condition(&self) -> &Condition {
        &self.condition
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn effects(&self) -> &Effects {
        &self.effects
    }
    pub fn follow_ups(&self) -> &[Node] {
        &self.follow_ups
    }

    /// Leaves out the marks of a change of scene of the node and its
    /// follow-ups (spec 7, at Gentle); whether one was there.
    pub(crate) fn without_scene_change(&mut self) -> bool {
        let mut marked = std::mem::take(&mut self.effects.scene_change);
        for follow_up in &mut self.follow_ups {
            marked |= follow_up.without_scene_change();
        }
        marked
    }

    /// Reads a stored node's condition and its follow-ups' again against
    /// `state`, as when it entered the pool.
    pub(crate) fn read_again(&mut self, state: &State) -> Result<(), Refusal> {
        self.condition.read_again(state)?;
        for follow_up in &mut self.follow_ups {
            follow_up.read_again(state)?;
        }
        Ok(())
    }

    /// Whether its condition, effects or follow-ups name the character `id`.
    pub fn names(&self, id: &str) -> bool {
        self.condition.names(id)
            || self.effects.changes.iter().any(|change| match change {
                Change::Value { character, .. } | Change::Know { character, .. } => character == id,
                Change::Flag { character, .. } => character.as_deref() == Some(id),
                Change::Event { .. } => false,
            })
            || self.follow_ups.iter().any(|follow_up| follow_up.names(id))
    }
}
/// A whole number, also one written with a fraction of zero (`3.0`), as
/// models write them; none for a real fraction.
fn whole(number: &serde_json::Number) -> Option<i64> {
    number.as_i64().or_else(|| {
        let float = number.as_f64()?;
        // Within i64's range the cast is exact for a float with no fraction.
        (float.fract() == 0.0 && float.abs() < 9.0e18).then_some(float as i64)
    })
}

/// Nodes for the crate's tests.
#[cfg(test)]
pub(crate) mod testing {
    use serde_json::{Value as Json, json};

    use crate::dice::Dice;
    use crate::{Change, Node, Pool, State};

    /// A chat with the character numbered 3.
    pub(crate) fn chat() -> State {
        let mut state = State::default();
        state.join("3");
        state
    }

    /// Section 17's example node, its parts replaced by `with`'s.
    pub(crate) fn written(with: Json) -> Json {
        let node = json!({
            "name": "knock_at_the_door",
            "kind": "event",
            "chance": 0.25,
            "wait": 2,
            "rest": 0,
            "lasting": 1,
            "lifetime": 12,
            "scope": "scene",
            "condition": "chat.time == \"night\"",
            "text": "Someone knocks at the door, three slow knocks.",
            "effects": {
                "values": [ { "path": "character.3.emotion.fear", "change": 0.2 } ],
                "flags":  [ { "path": "chat.flag.visitor_outside", "value": true } ],
                "knows":  [ { "character": 3, "topic": "visitor", "value": "unknown", "sure": 0.3 } ],
                "goal": "Find out who is at the door without opening it.",
                "phase": "action",
                "scene_change": false,
                "event": { "text": "A stranger knocked at night.", "weight": 0.6 }
            },
            "follow_ups": [ ]
        });
        over(node, with)
    }

    /// `parts` with `with`'s parts put over them, for a test's node.
    pub(crate) fn over(mut parts: Json, with: Json) -> Json {
        if let (Some(parts), Json::Object(with)) = (parts.as_object_mut(), with) {
            parts.extend(with);
        }
        parts
    }

    /// A node of `with`'s parts over the example's, read in `chat()`.
    pub(crate) fn node(with: Json) -> Node {
        Node::read(&written(with), &chat()).expect("the test's node reads")
    }

    /// A node named `name` of `with`'s parts that may always fire.
    pub(crate) fn named(name: &str, with: Json) -> Node {
        let parts =
            json!({ "name": name, "condition": "", "wait": 1, "lifetime": 30, "scope": "chat" });
        node(over(parts, with))
    }

    /// A node named `name` that may always fire and makes exactly `changes`,
    /// set past the reading, which would cut them and want known characters.
    pub(crate) fn firing(name: &str, changes: Vec<Change>) -> Node {
        let mut node = named(name, json!({ "effects": {} }));
        node.effects.changes = changes;
        node
    }

    /// Dice whose every throw is 0: each roll wins and draws the first node
    /// ready.
    pub(crate) fn wins() -> Dice {
        Dice::fixed(&[0.0; 64])
    }

    /// A pool holding `nodes` with two turns' timers passed, so a wait of 1
    /// is over by the first turn played.
    pub(crate) fn pool(nodes: Vec<Node>) -> Pool {
        let mut pool = Pool::default();
        for node in nodes {
            pool.enter(node);
        }
        let mut before = State::default();
        pool.step(&mut before);
        pool.step(&mut before);
        pool
    }
}

#[cfg(test)]
mod tests;
