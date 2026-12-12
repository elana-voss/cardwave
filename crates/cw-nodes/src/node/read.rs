//! Reading a written node (spec sections 5 and 7): mended where it can be,
//! refused only where it must. A part missing, null, blank or of the wrong
//! type takes spec 5's value; a number outside its limits goes to the nearest
//! (a rest of 1 to 2, a lifetime below wait plus 3 raised, 3.5 rounded); a
//! word that is no kind or scope takes spec 5's. An effect or a follow-up
//! that cannot be read, or of the wrong type, is left out, the node stays.
//! Refused only: not an object, no text, a condition that cannot be read or
//! names something unknown; an effect naming one is left out, never refuses.
//!
//! Traps: a name missing or unreadable is left empty for the pool to give
//! (`Pool::enter`); a nameless follow-up is named after its parent here. A
//! part absent, null or a blank text counts as missing (spec 7 and 17): no
//! mend; one present but unreadable is. An event of blank text is missing.
//! A mend's reason is a code ([`Why`]), never English: the page words it.

use serde::Deserialize;
use serde_json::{Map, Value as Json};

use super::{Effects, Node, NodeRefusal, Origin, Scope};
use crate::condition::{free_name, named};
use crate::consts::{
    CHANCE_DEFAULT, CHANCE_LIMITS, FOLLOW_UP_DEPTH, FOLLOW_UPS_MOST, LASTING_LIMITS,
    LIFETIME_DEFAULT, LIFETIME_LIMITS, LIFETIME_OVER_WAIT, NODE_TEXT_CHARS, REST_LIMITS,
    WAIT_LIMITS,
};
use crate::lists::cut_at_word;
use crate::node::{WrittenEvent, WrittenFlag, WrittenKnow, WrittenValue};
use crate::state::{Kind, Phase, State};
use crate::turn::Change;
use crate::{Condition, Why};

/// What reading a node mended, by its part (`wait`, `effects.values.0`,
/// `follow_ups.1.rest`); shown in the testing view only (spec 7).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Mend {
    /// Present but null, blank or of the wrong type: spec 5's value taken.
    Unreadable { part: String },
    /// A number set to its nearest limit, or raised by a rule of spec 5.
    Limited { part: String },
    /// A word that is none of the part's: spec 5's value taken.
    Unknown { part: String, given: String },
    /// An effect or follow-up left out, and why.
    LeftOut { part: String, why: Why },
}

impl Mend {
    /// Its part and its code for the testing view; the given word stays out
    /// (the answer's text stands beside it).
    pub(crate) fn into_parts(self) -> (String, Why) {
        match self {
            Mend::Unreadable { part } => (part, Why::UsualTaken),
            Mend::Limited { part } => (part, Why::Limited),
            Mend::Unknown { part, .. } => (part, Why::UnknownWord),
            Mend::LeftOut { part, why } => (part, why),
        }
    }
}

/// A node's written parts, each read once and its mends gathered.
struct Parts<'a> {
    object: &'a Map<String, Json>,
    mends: Vec<Mend>,
}

impl Parts<'_> {
    /// The part's value; none when missing, and when not `wanted`'s type,
    /// which is a mend.
    fn part<T>(&mut self, part: &str, wanted: impl FnOnce(&Json) -> Option<T>) -> Option<T> {
        let given = present(self.object, part)?;
        let read = wanted(given);
        if read.is_none() {
            self.mends.push(Mend::Unreadable { part: part.into() });
        }
        read
    }

    fn word(&mut self, part: &str) -> Option<String> {
        self.part(part, |given| {
            given.as_str().map(|word| word.trim().to_string())
        })
    }

    /// One of an enum's values by its serde name, `usual` where none.
    fn one_of<T: for<'a> Deserialize<'a>>(&mut self, part: &str, usual: T) -> T {
        let Some(given) = self.word(part) else {
            return usual;
        };
        named(&given).unwrap_or_else(|| {
            self.mends.push(Mend::Unknown {
                part: part.into(),
                given,
            });
            usual
        })
    }

    /// A number within `limits`, `usual` where none.
    fn number(&mut self, part: &str, (least, most): (f64, f64), usual: f64) -> f64 {
        let Some(given) = self.part(part, Json::as_f64) else {
            return usual;
        };
        let within = given.clamp(least, most);
        if within != given {
            self.limited(part);
        }
        within
    }

    /// A count of turns within `limits`, rounded, `usual` where none.
    fn turns(&mut self, part: &str, (least, most): (u32, u32), usual: u32) -> u32 {
        let limits = (f64::from(least), f64::from(most));
        // Clamped to a u32's range first, so the cast is exact.
        self.number(part, limits, f64::from(usual)).round() as u32
    }

    fn limited(&mut self, part: &str) {
        self.mends.push(Mend::Limited { part: part.into() });
    }

    fn left_out(&mut self, part: String, why: Why) {
        self.mends.push(Mend::LeftOut { part, why });
    }
}

impl Node {
    /// Reads `written` as a node at `depth` (0 for a node, 1 for its
    /// follow-up); `name` stands where its own is missing or unreadable.
    pub(super) fn read_at(
        written: &Json,
        state: &State,
        depth: usize,
        name: &str,
    ) -> Result<(Node, Vec<Mend>), NodeRefusal> {
        let object = written.as_object().ok_or(NodeRefusal::NotAnObject)?;
        let mut parts = Parts {
            object,
            mends: Vec::new(),
        };
        let text = parts.word("text").ok_or(NodeRefusal::NoText)?;
        let condition = match object.get("condition") {
            None | Some(Json::Null) => "",
            Some(Json::String(condition)) => condition.as_str(),
            Some(_) => return Err(NodeRefusal::ConditionNotAText),
        };
        let condition = Condition::read(condition, state)?;
        let name = parts
            .word("name")
            .and_then(|given| {
                free_name(&given).ok().or_else(|| {
                    parts.mends.push(Mend::Unreadable {
                        part: "name".into(),
                    });
                    None
                })
            })
            .unwrap_or_else(|| name.to_string());
        let kind = parts.one_of("kind", Kind::Event);
        let scope = parts.one_of("scope", Scope::Scene);
        let chance = parts.number("chance", CHANCE_LIMITS, CHANCE_DEFAULT);
        let wait = parts.turns("wait", WAIT_LIMITS, WAIT_LIMITS.0);
        let mut rest = parts.turns("rest", (0, REST_LIMITS.1), 0);
        if rest > 0 && rest < REST_LIMITS.0 {
            rest = REST_LIMITS.0;
            parts.limited("rest");
        }
        let lasting = parts.turns("lasting", LASTING_LIMITS, LASTING_LIMITS.0);
        let mut lifetime = parts.turns("lifetime", LIFETIME_LIMITS, LIFETIME_DEFAULT);
        if lifetime < wait + LIFETIME_OVER_WAIT {
            lifetime = wait + LIFETIME_OVER_WAIT;
            parts.limited("lifetime");
        }
        let effects = match parts.part("effects", |given| given.as_object().cloned()) {
            Some(effects) => read_effects(&effects, state, &mut parts),
            None => Effects::default(),
        };
        let written_follow_ups = parts
            .part("follow_ups", |given| given.as_array().cloned())
            .unwrap_or_default();
        let mut follow_ups = Vec::new();
        for (at, follow_up) in written_follow_ups.iter().enumerate() {
            let part = format!("follow_ups.{at}");
            if at >= FOLLOW_UPS_MOST {
                parts.left_out(part, Why::OverFollowUps);
                continue;
            }
            if depth == FOLLOW_UP_DEPTH {
                parts.left_out(part, Why::FollowUpOfFollowUp);
                continue;
            }
            let usual = if name.is_empty() {
                String::new()
            } else {
                format!("{name}_{}", at + 1)
            };
            match Node::read_at(follow_up, state, depth + 1, &usual) {
                Ok((node, mends)) => {
                    follow_ups.push(node);
                    parts
                        .mends
                        .extend(mends.into_iter().map(|mend| under(&part, mend)));
                }
                Err(why) => parts.left_out(part, why.why()),
            }
        }
        let node = Node {
            name,
            origin: Origin::Invented,
            kind,
            chance,
            wait,
            rest,
            lasting,
            lifetime,
            scope,
            condition,
            text: cut_at_word(&text, NODE_TEXT_CHARS),
            effects,
            follow_ups,
        };
        Ok((node, parts.mends))
    }
}

/// A follow-up's mend, its part named under `at` (`follow_ups.0.wait`).
fn under(at: &str, mend: Mend) -> Mend {
    let at = |part: String| format!("{at}.{part}");
    match mend {
        Mend::Unreadable { part } => Mend::Unreadable { part: at(part) },
        Mend::Limited { part } => Mend::Limited { part: at(part) },
        Mend::Unknown { part, given } => Mend::Unknown {
            part: at(part),
            given,
        },
        Mend::LeftOut { part, why } => Mend::LeftOut {
            part: at(part),
            why,
        },
    }
}

/// `part` of `object`; none when absent, null or a blank text, which count
/// as missing (spec 7: "An empty text counts as missing"; spec 17).
fn present<'a>(object: &'a Map<String, Json>, part: &str) -> Option<&'a Json> {
    object.get(part).filter(|given| match given {
        Json::Null => false,
        Json::String(text) => !text.trim().is_empty(),
        _ => true,
    })
}

/// The effect `part` as `wanted` reads it; none when missing, and when of the
/// wrong type, which is left out as a mend.
fn effect<'a, T>(
    written: &'a Map<String, Json>,
    part: &str,
    parts: &mut Parts,
    wanted: impl FnOnce(&'a Json) -> Option<T>,
) -> Option<T> {
    let read = wanted(present(written, part)?);
    if read.is_none() {
        parts.left_out(format!("effects.{part}"), Why::WrongType);
    }
    read
}

/// The effects, each that cannot be read left out as a mend.
fn read_effects(written: &Map<String, Json>, state: &State, parts: &mut Parts) -> Effects {
    let mut changes = Vec::new();
    let mut each = |list: &str, read: &dyn Fn(&Json) -> Result<Change, Why>| {
        let items = effect(written, list, parts, Json::as_array);
        for (at, item) in items.into_iter().flatten().enumerate() {
            match read(item) {
                Ok(change) => changes.push(change),
                Err(why) => parts.left_out(format!("effects.{list}.{at}"), why),
            }
        }
    };
    each("values", &|item| {
        let value = WrittenValue::deserialize(item).map_err(|_| Why::Unreadable)?;
        value.read(state)
    });
    each("flags", &|item| {
        let flag = WrittenFlag::deserialize(item).map_err(|_| Why::Unreadable)?;
        flag.read(state)
    });
    each("knows", &|item| {
        let know = WrittenKnow::deserialize(item).map_err(|_| Why::Unreadable)?;
        know.read(state)
    });
    if let Some(event) = present(written, "event") {
        match WrittenEvent::deserialize(event) {
            // A blank text counts as missing.
            Ok(event) if event.text.trim().is_empty() => {}
            Ok(event) => changes.push(Change::Event {
                line: event.text,
                weight: event.weight,
            }),
            Err(_) => parts.left_out("effects.event".into(), Why::Unreadable),
        }
    }
    let goal = effect(written, "goal", parts, Json::as_str).map(|goal| goal.trim().to_string());
    let phase = effect(written, "phase", parts, Json::as_str).and_then(|given| {
        let given = given.trim();
        let phase: Option<Phase> = named(given);
        if phase.is_none() {
            parts.left_out("effects.phase".into(), Why::NotAPhase);
        }
        phase
    });
    Effects {
        changes,
        goal,
        phase,
        scene_change: effect(written, "scene_change", parts, Json::as_bool) == Some(true),
    }
}
