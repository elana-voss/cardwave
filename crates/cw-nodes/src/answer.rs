//! The director's answer (spec sections 7 and 17), one form for the setup run
//! and a turn's: read out of the model's text ([`Answer::read`]: a
//! `<think>…</think>` part cut anywhere, the text from the first `{` to the
//! last `}` as a JSON object) and checked part by part, so one bad part or
//! item spoils nothing else; what was cut, mended, refused or left out is a
//! [`Verdict`] for the testing view, its reason a code ([`Why`], [`Left`])
//! the page words, never English. [`Answer::apply`] is a turn's step 2.
//! Traps: scene, goal and phase are read on every run; a missing or unreadable
//! one (a time of day not of the five) leaves the old one standing.
//! "scene_changed" is read only on a turn's run with no node's mark awaiting;
//! a changed scene (that, the setup run or a mark awaiting) takes the larger
//! number of nodes ([`crate::director::numbers`]); only a reported one lifts
//! "drop"'s limit and ends the old scene's nodes and texts, before the drops
//! and the new nodes. Values, flags, knowledge and the event come back as
//! changes for `play_turn` (the setup run's from 0, the state's start).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use crate::condition::named;
use crate::consts::{
    CHANGE_MOST, DETAILS_MOST, DROP_MOST, EVENT_CHARS, GOAL_CHARS, LINE_CHARS, LINE_REST,
    NODE_TEXT_CHARS, PRESENT_MOST, QUOTATION_MARKS,
};
use crate::director::Numbers;
use crate::lists::cut_at_word;
use crate::node::{Mend, WrittenEvent, WrittenFlag, WrittenKnow, WrittenValue};
use crate::turn::Change;
use crate::{Dial, Node, Phase, Pool, Scene, State, TimeOfDay, Why};

/// Which run of the director answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Run {
    /// A turn's director (step 2).
    Director,
    /// The setup run of a chat with no state.
    Setup,
}

/// Why a part was left out unread.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Left {
    /// A node past the number that holds.
    OverCount,
    /// A name to drop past the most on an unchanged scene.
    OverDrop,
    /// A part this run does not read ("scene_changed" on the setup run or
    /// while a node's change of scene awaits).
    NotAsked,
    /// A line holding a quotation mark (spec 7; the marks: `QUOTATION_MARKS`).
    Quoted,
    /// A line where one was shown on either of the two turns before (spec 7).
    LineTooSoon,
    /// A name to drop given again: dropped once, counted once.
    Repeated,
}

/// What reading or applying an answer changed or did not take, by its part
/// (`values.0`, `nodes.3`, `scene`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[ts(rename = "AnswerVerdict")]
#[serde(rename_all = "snake_case", tag = "verdict")]
pub enum Verdict {
    /// A value cut to its range, a text at a word, a list to its length.
    Cut { part: String },
    /// Mended as spec 7 says, and why.
    Mended { part: String, why: Why },
    /// Not taken, and why.
    Refused { part: String, why: Why },
    /// Left out unread.
    Dropped { part: String, why: Left },
}

/// Why an answer could not be read at all (the turn goes on without it): a
/// code, serialized as a snake_case word, that the testing view words
/// (`nodes-unread`); serde's own text is not kept, the answer's is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Unread {
    /// No `{` … `}` in the text.
    NoObject,
    /// The text between them is no JSON object.
    NotJson,
}

/// A director's answer, read and checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    /// Values, flags, knowledge and the event, in that order.
    changes: Vec<Change>,
    goal: Option<String>,
    phase: Option<Phase>,
    scene: Option<Scene>,
    /// The director reported a changed scene, and it was read.
    scene_changed: bool,
    line: Option<String>,
    /// The nodes to drop, each in the pool when read.
    drop: Vec<String>,
    nodes: Vec<Node>,
    verdicts: Vec<Verdict>,
}

/// What applying an answer gives the rest of the turn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Applied {
    /// For `play_turn`: values, flags, knowledge and the event, in that order.
    pub changes: Vec<Change>,
    /// The director's line for the reply's model, if any.
    pub line: Option<String>,
    /// What reading and applying cut, mended, refused and left out.
    pub verdicts: Vec<Verdict>,
}

#[derive(Deserialize)]
struct WrittenScene {
    #[serde(default)]
    place: Option<String>,
    #[serde(default)]
    time: Option<String>,
    #[serde(default)]
    present: Option<Vec<String>>,
    #[serde(default)]
    details: Option<Vec<String>>,
}

impl Answer {
    /// Reads the model's `text` as `run`'s answer at `dial`, against the
    /// chat's state and pool, `numbers` being the run's two numbers of nodes.
    pub fn read(
        text: &str,
        run: Run,
        dial: Dial,
        numbers: Numbers,
        state: &State,
        pool: &Pool,
    ) -> Result<Answer, Unread> {
        let object = object(text)?;
        let mut reading = Reading {
            state,
            verdicts: Vec::new(),
        };
        let reports = run == Run::Director && !state.scene_awaits();
        let scene_changed = reading.scene_changed(&object, reports);
        let changed = !reports || scene_changed;
        let most = match changed {
            true => numbers.changed,
            false => numbers.unchanged,
        };
        let mut changes = reading.values(&object);
        changes.extend(reading.flags(&object));
        changes.extend(reading.knows(&object));
        changes.extend(reading.event(&object));
        let answer = Answer {
            changes,
            goal: reading.goal(&object),
            phase: reading.phase(&object),
            scene: reading.scene(&object),
            scene_changed,
            line: reading.line(&object),
            drop: reading.drop(&object, pool, scene_changed),
            nodes: reading.nodes(&object, dial, most),
            verdicts: Vec::new(),
        };
        for part in object.keys() {
            if !PARTS.contains(&part.as_str()) {
                reading.refuse(part, Why::NotAPart);
            }
        }
        Ok(Answer {
            verdicts: reading.verdicts,
            ..answer
        })
    }

    /// The director's line for this turn.
    #[cfg(test)]
    pub(crate) fn line(&self) -> Option<&str> {
        self.line.as_deref()
    }

    /// What reading cut, mended, refused and left out.
    #[cfg(test)]
    pub(crate) fn verdicts(&self) -> &[Verdict] {
        &self.verdicts
    }

    /// Step 2 of the current turn, before step 3: goal, phase set; on a
    /// reported change of scene the old scene's nodes and texts leave; the
    /// scene set (clearing a mark that awaited it); the drops leave; the new
    /// nodes enter. Gives the changes for `play_turn`, the line, the verdicts.
    pub fn apply(self, state: &mut State, pool: &mut Pool) -> Applied {
        let mut verdicts = self.verdicts;
        if let Some(goal) = &self.goal {
            state.set_goal(goal);
        }
        if let Some(phase) = self.phase {
            state.set_phase(phase);
        }
        if self.scene_changed {
            pool.scene_ends(None);
        }
        if let Some(scene) = self.scene {
            state.set_scene(scene);
        }
        for name in &self.drop {
            pool.drop_node(name);
        }
        for node in self.nodes {
            // The node the cap pushes out, if any, is let go: neither the
            // testing view nor the record names one (spec sections 13, 14).
            let entered = pool.enter(node);
            if entered.named {
                verdicts.push(Verdict::Mended {
                    part: format!("nodes.{}.name", entered.name),
                    why: Why::NameMissingOrTaken,
                });
            }
        }
        // The turn played is the next one: a line shown on it less
        // `LINE_REST` turns or later drops this one (spec 7).
        let too_soon = (state.line_turn()).is_some_and(|shown| shown + LINE_REST > state.turn());
        let line = match self.line {
            Some(_) if too_soon => {
                verdicts.push(Verdict::Dropped {
                    part: "line".into(),
                    why: Left::LineTooSoon,
                });
                None
            }
            line => line,
        };
        Applied {
            changes: self.changes,
            line,
            verdicts,
        }
    }
}

/// The parts an answer may hold, in the schema's order.
pub(crate) const PARTS: [&str; 11] = [
    "scene",
    "goal",
    "phase",
    "scene_changed",
    "values",
    "flags",
    "knows",
    "event",
    "line",
    "drop",
    "nodes",
];

/// One answer being read, with what it cut, mended, refused and left out.
struct Reading<'a> {
    state: &'a State,
    verdicts: Vec<Verdict>,
}

impl Reading<'_> {
    fn refuse(&mut self, part: &str, why: Why) {
        self.verdicts.push(Verdict::Refused {
            part: part.to_string(),
            why,
        });
    }

    fn mend(&mut self, part: &str, why: Why) {
        self.verdicts.push(Verdict::Mended {
            part: part.to_string(),
            why,
        });
    }

    fn cut(&mut self, part: &str) {
        self.verdicts.push(Verdict::Cut {
            part: part.to_string(),
        });
    }

    fn drop_part(&mut self, part: &str, why: Left) {
        self.verdicts.push(Verdict::Dropped {
            part: part.to_string(),
            why,
        });
    }

    /// The part `name` when it is given; null counts as missing.
    fn given<'j>(&self, object: &'j Map<String, Json>, name: &str) -> Option<&'j Json> {
        object.get(name).filter(|given| !given.is_null())
    }

    /// The items of the list `name`, each with its part's name; a part not a
    /// list is refused.
    fn items<'j>(&mut self, object: &'j Map<String, Json>, name: &str) -> Vec<(String, &'j Json)> {
        match self.given(object, name) {
            None => Vec::new(),
            Some(Json::Array(items)) => items
                .iter()
                .enumerate()
                .map(|(at, item)| (format!("{name}.{at}"), item))
                .collect(),
            Some(_) => {
                self.refuse(name, Why::NotAList);
                Vec::new()
            }
        }
    }

    /// Each item read by `read`, a refused one noted.
    fn each<T, W: for<'d> Deserialize<'d>>(
        &mut self,
        object: &Map<String, Json>,
        name: &str,
        mut read: impl FnMut(&mut Self, &str, W) -> Result<T, Why>,
    ) -> Vec<T> {
        let mut read_items = Vec::new();
        for (part, item) in self.items(object, name) {
            let written = W::deserialize(item).map_err(|_| Why::Unreadable);
            match written.and_then(|written| read(self, &part, written)) {
                Ok(value) => read_items.push(value),
                Err(why) => self.refuse(&part, why),
            }
        }
        read_items
    }

    /// `number` within `low..=high`, noted when cut.
    fn within(&mut self, part: &str, number: f64, low: f64, high: f64) -> f64 {
        let kept = number.clamp(low, high);
        if kept != number {
            self.cut(part);
        }
        kept
    }

    /// `text` cut at a word to `most` characters, noted when cut.
    fn text(&mut self, part: &str, text: &str, most: usize) -> String {
        let kept = cut_at_word(text, most);
        if kept != text.trim() {
            self.cut(part);
        }
        kept
    }

    /// The text part `name` as written, when given; one not a text refused.
    fn given_text<'j>(&mut self, object: &'j Map<String, Json>, name: &str) -> Option<&'j str> {
        let given = self.given(object, name)?;
        if given.as_str().is_none() {
            self.refuse(name, Why::NotAText);
        }
        given.as_str()
    }

    /// A text part, cut at a word; an empty one counts as missing.
    fn optional_text(
        &mut self,
        object: &Map<String, Json>,
        name: &str,
        most: usize,
    ) -> Option<String> {
        let text = self.given_text(object, name)?;
        Some(self.text(name, text, most)).filter(|text| !text.is_empty())
    }

    /// Whether the director reports a changed scene; read only where it
    /// `reports` (spec 5, 17), else left out when given true.
    fn scene_changed(&mut self, object: &Map<String, Json>, reports: bool) -> bool {
        let Some(given) = self.given(object, "scene_changed") else {
            return false;
        };
        let Some(changed) = given.as_bool() else {
            self.refuse("scene_changed", Why::NotTrueOrFalse);
            return false;
        };
        if changed && !reports {
            self.drop_part("scene_changed", Left::NotAsked);
            return false;
        }
        changed
    }

    fn values(&mut self, object: &Map<String, Json>) -> Vec<Change> {
        self.each(
            object,
            "values",
            |reading, part, mut value: WrittenValue| {
                value.change = reading.within(part, value.change, -CHANGE_MOST, CHANGE_MOST);
                value.read(reading.state)
            },
        )
    }

    fn flags(&mut self, object: &Map<String, Json>) -> Vec<Change> {
        self.each(object, "flags", |reading, _, flag: WrittenFlag| {
            flag.read(reading.state)
        })
    }

    fn knows(&mut self, object: &Map<String, Json>) -> Vec<Change> {
        self.each(object, "knows", |reading, part, mut know: WrittenKnow| {
            know.sure = reading.within(part, know.sure, 0.0, 1.0);
            know.read(reading.state)
        })
    }

    /// The one line for the event log.
    fn event(&mut self, object: &Map<String, Json>) -> Option<Change> {
        let given = self.given(object, "event")?;
        let Ok(event) = WrittenEvent::deserialize(given) else {
            self.refuse("event", Why::Unreadable);
            return None;
        };
        let line = self.text("event", &event.text, EVENT_CHARS);
        if line.is_empty() {
            return None;
        }
        let weight = self.within("event", event.weight, 0.0, 1.0);
        Some(Change::Event { line, weight })
    }

    fn goal(&mut self, object: &Map<String, Json>) -> Option<String> {
        self.optional_text(object, "goal", GOAL_CHARS)
    }

    fn phase(&mut self, object: &Map<String, Json>) -> Option<Phase> {
        let phase = self.given(object, "phase")?;
        let read = phase.as_str().and_then(named);
        if read.is_none() {
            self.refuse("phase", Why::NotAPhase);
        }
        read
    }

    fn scene(&mut self, object: &Map<String, Json>) -> Option<Scene> {
        let scene = self.given(object, "scene")?;
        match WrittenScene::deserialize(scene) {
            Ok(scene) => self.scene_texts(scene),
            Err(_) => {
                self.refuse("scene", Why::Unreadable);
                None
            }
        }
    }

    /// A scene's texts cut at a word to a node text's length, `present` and
    /// `details` to their most (on the card or not); an empty place, a
    /// time not of the five, or `present` or `details` missing, null or with
    /// no text keeps the old one (spec 7); none when nothing is given.
    fn scene_texts(&mut self, scene: WrittenScene) -> Option<Scene> {
        let old = self.state.scene();
        let place = self.text(
            "scene.place",
            scene.place.as_deref().unwrap_or(""),
            NODE_TEXT_CHARS,
        );
        let time = scene.time.as_deref().map(str::trim).unwrap_or("");
        let present = self.texts("scene.present", scene.present, PRESENT_MOST);
        let details = self.texts("scene.details", scene.details, DETAILS_MOST);
        if place.is_empty() && time.is_empty() && present.is_empty() && details.is_empty() {
            return None;
        }
        let read_time = TimeOfDay::from_word(time);
        if read_time.is_none() && !time.is_empty() {
            self.mend("scene.time", Why::NotATimeOfDay);
        }
        let or_old = |texts: Vec<String>, old: &[String]| match texts.is_empty() {
            true => old.to_vec(),
            false => texts,
        };
        let present = or_old(present, old.present());
        let details = or_old(details, old.details());
        let place = if place.is_empty() {
            old.place().to_string()
        } else {
            place
        };
        let time = read_time.or_else(|| TimeOfDay::from_word(old.time_of_day()));
        Some(Scene::new(&place, time, present, details))
    }

    /// The list `part`, given or not, to at most `most` texts, each cut at a
    /// word to a node text's length, the blank ones left out; noted when cut.
    fn texts(&mut self, part: &str, texts: Option<Vec<String>>, most: usize) -> Vec<String> {
        let mut texts = texts.unwrap_or_default();
        if texts.len() > most {
            texts.truncate(most);
            self.cut(part);
        }
        (texts.iter().enumerate())
            .map(|(at, text)| self.text(&format!("{part}.{at}"), text, NODE_TEXT_CHARS))
            .filter(|text| !text.is_empty())
            .collect()
    }

    /// The one line for the reply's model: dropped where the whole of it
    /// holds a quotation mark (spec 7), its runs of white space (line breaks
    /// too) one space each, then cut at a word.
    fn line(&mut self, object: &Map<String, Json>) -> Option<String> {
        let line = self.given_text(object, "line")?;
        if line.contains(QUOTATION_MARKS) {
            self.drop_part("line", Left::Quoted);
            return None;
        }
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        Some(self.text("line", &line, LINE_CHARS)).filter(|line| !line.is_empty())
    }

    /// The nodes to drop, each in the pool, a name given again left out; at
    /// most `DROP_MOST`, but for a reported change of scene.
    fn drop(
        &mut self,
        object: &Map<String, Json>,
        pool: &Pool,
        scene_changed: bool,
    ) -> Vec<String> {
        let mut drop: Vec<String> = Vec::new();
        for (part, item) in self.items(object, "drop") {
            let Some(name) = item.as_str().map(str::trim) else {
                self.refuse(&part, Why::NotAText);
                continue;
            };
            if pool.node(name).is_none() {
                self.refuse(&part, Why::NotInPool);
                continue;
            }
            if drop.iter().any(|named| named == name) {
                self.drop_part(&part, Left::Repeated);
                continue;
            }
            if drop.len() == DROP_MOST && !scene_changed {
                self.drop_part(&part, Left::OverDrop);
                continue;
            }
            drop.push(name.to_string());
        }
        drop
    }

    /// At most `most`, the first good ones; follow-ups are not counted.
    fn nodes(&mut self, object: &Map<String, Json>, dial: Dial, most: usize) -> Vec<Node> {
        let mut nodes: Vec<Node> = Vec::new();
        for (part, item) in self.items(object, "nodes") {
            if nodes.len() == most {
                self.drop_part(&part, Left::OverCount);
                continue;
            }
            let mut node = match Node::read_mended(item, self.state) {
                Ok((node, mends)) => {
                    for (mended, why) in mends.into_iter().map(Mend::into_parts) {
                        self.mend(&format!("{part}.{mended}"), why);
                    }
                    node
                }
                Err(refusal) => {
                    let at = match refusal.part() {
                        Some(own) => format!("{part}.{own}"),
                        None => part,
                    };
                    self.refuse(&at, refusal.why());
                    continue;
                }
            };
            if dial == Dial::Gentle && node.without_scene_change() {
                self.mend(&part, Why::SceneChangeAtGentle);
            }
            nodes.push(node);
        }
        nodes
    }
}

/// The JSON object of a model's text, as `fair_copy.rs` reads one.
fn object(text: &str) -> Result<Map<String, Json>, Unread> {
    let text = cw_core::without_thinking(text);
    let (Some(start), Some(end)) = (text.find('{'), text.rfind('}')) else {
        return Err(Unread::NoObject);
    };
    if end < start {
        return Err(Unread::NoObject);
    }
    match serde_json::from_str(&text[start..=end]) {
        Ok(Json::Object(object)) => Ok(object),
        Ok(_) => Err(Unread::NoObject),
        Err(_) => Err(Unread::NotJson),
    }
}

#[cfg(test)]
mod tests;
