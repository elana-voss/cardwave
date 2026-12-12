//! The state NODES keeps for one point of a chat (spec section 4): per
//! character its emotions, body values, values toward the user, knowledge and
//! flags; per chat the goal, phase, scene (time of day one of five words, two
//! details; whether a change of it awaits its description), event log, flags,
//! turn counter, the director's last run, the pressure, what already happened
//! (the last 8 fired texts), the turn of the last line and why the director
//! is due next turn.
//!
//! The names of values are enums and a character's values arrays indexed by
//! them. Fields are the crate's; others read through the methods. A lockout
//! is kept as the last turn it holds (`locked_through`, 0: none).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::consts::{DETAILS_MOST, GOAL_CHARS, HAPPENED_MOST};
use crate::lists::{bounded, cut_at_word};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Emotion {
    Joy,
    Sadness,
    Anger,
    Fear,
    Trust,
    Disgust,
    Surprise,
    Anticipation,
}

impl Emotion {
    pub const ALL: [Emotion; 8] = [
        Emotion::Joy,
        Emotion::Sadness,
        Emotion::Anger,
        Emotion::Fear,
        Emotion::Trust,
        Emotion::Disgust,
        Emotion::Surprise,
        Emotion::Anticipation,
    ];

    /// The emotion a strong rise of this one locks.
    pub fn opposite(self) -> Emotion {
        match self {
            Emotion::Joy => Emotion::Sadness,
            Emotion::Sadness => Emotion::Joy,
            Emotion::Anger => Emotion::Fear,
            Emotion::Fear => Emotion::Anger,
            Emotion::Trust => Emotion::Disgust,
            Emotion::Disgust => Emotion::Trust,
            Emotion::Surprise => Emotion::Anticipation,
            Emotion::Anticipation => Emotion::Surprise,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Body {
    Tiredness,
    Hunger,
    Intoxication,
    Arousal,
    Pain,
    Discomfort,
}

impl Body {
    pub const ALL: [Body; 6] = [
        Body::Tiredness,
        Body::Hunger,
        Body::Intoxication,
        Body::Arousal,
        Body::Pain,
        Body::Discomfort,
    ];
}

/// A character's values toward the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Toward {
    Trust,
    Familiarity,
    Attraction,
    Respect,
    Resentment,
}

impl Toward {
    pub const ALL: [Toward; 5] = [
        Toward::Trust,
        Toward::Familiarity,
        Toward::Attraction,
        Toward::Respect,
        Toward::Resentment,
    ];
}

/// The kinds of node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ts_rs::TS)]
#[ts(rename = "NodeKind")]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Character,
    Environment,
    Event,
    Pause,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Character, Kind::Environment, Kind::Event, Kind::Pause];
}

/// One value of a character.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Emotion(Emotion),
    Body(Body),
    Toward(Toward),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// A goal meets resistance.
    #[default]
    Action,
    /// Reaction, dilemma, decision.
    Aftermath,
}

/// What a knowledge record or a flag holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[serde(untagged)]
pub enum Value {
    YesNo(bool),
    Number(f64),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Known {
    pub(crate) topic: String,
    pub(crate) value: Value,
    pub(crate) sure: f64,
}

impl Known {
    pub fn topic(&self) -> &str {
        &self.topic
    }
    pub fn value(&self) -> &Value {
        &self.value
    }
    pub fn sure(&self) -> f64 {
        self.sure
    }
}

/// A line of the event log.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub(crate) line: String,
    pub(crate) turn: u64,
    pub(crate) weight: f64,
}

impl Event {
    pub fn line(&self) -> &str {
        &self.line
    }
    pub fn turn(&self) -> u64 {
        self.turn
    }
    pub fn weight(&self) -> f64 {
        self.weight
    }
}

/// The scene's time of day, one of five words (spec 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeOfDay {
    Morning,
    Midday,
    Afternoon,
    Evening,
    Night,
}

impl TimeOfDay {
    pub const ALL: [TimeOfDay; 5] = [
        TimeOfDay::Morning,
        TimeOfDay::Midday,
        TimeOfDay::Afternoon,
        TimeOfDay::Evening,
        TimeOfDay::Night,
    ];

    pub fn word(self) -> &'static str {
        match self {
            TimeOfDay::Morning => "morning",
            TimeOfDay::Midday => "midday",
            TimeOfDay::Afternoon => "afternoon",
            TimeOfDay::Evening => "evening",
            TimeOfDay::Night => "night",
        }
    }

    /// The time `word` names, in any case; none for another word.
    pub fn from_word(word: &str) -> Option<TimeOfDay> {
        let word = word.trim();
        TimeOfDay::ALL
            .into_iter()
            .find(|time| time.word().eq_ignore_ascii_case(word))
    }
}

/// Why the director is due on the next turn, where the state says so (spec
/// 10); the rhythm's count is the chat's, read when the turn comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Due {
    /// A node fired on this turn.
    NodeFired,
    /// The director's run on this turn failed.
    RunFailed,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    place: String,
    time_of_day: Option<TimeOfDay>,
    present: Vec<String>,
    details: Vec<String>,
}

impl Scene {
    /// A scene; details past the second are left out.
    pub fn new(
        place: &str,
        time_of_day: Option<TimeOfDay>,
        present: Vec<String>,
        mut details: Vec<String>,
    ) -> Scene {
        details.truncate(DETAILS_MOST);
        Scene {
            place: place.trim().to_string(),
            time_of_day,
            present,
            details,
        }
    }
    pub fn place(&self) -> &str {
        &self.place
    }
    /// The time of day's word; empty before one is stated.
    pub fn time_of_day(&self) -> &str {
        self.time_of_day.map_or("", TimeOfDay::word)
    }
    pub fn present(&self) -> &[String] {
        &self.present
    }
    pub fn details(&self) -> &[String] {
        &self.details
    }
}

/// One character's values; a new one starts at 0 everywhere (spec section 4).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Character {
    pub(crate) emotions: [f64; 8],
    pub(crate) body: [f64; 6],
    pub(crate) toward: [f64; 5],
    /// Per emotion, the last turn a lockout holds it from rising.
    pub(crate) locked_through: [u64; 8],
    pub(crate) knowledge: Vec<Known>,
    pub(crate) flags: BTreeMap<String, Value>,
}

impl Character {
    pub fn value(&self, target: Target) -> f64 {
        *self.slot(target)
    }

    pub(crate) fn slot_mut(&mut self, target: Target) -> &mut f64 {
        match target {
            Target::Emotion(emotion) => &mut self.emotions[emotion as usize],
            Target::Body(body) => &mut self.body[body as usize],
            Target::Toward(toward) => &mut self.toward[toward as usize],
        }
    }

    fn slot(&self, target: Target) -> &f64 {
        match target {
            Target::Emotion(emotion) => &self.emotions[emotion as usize],
            Target::Body(body) => &self.body[body as usize],
            Target::Toward(toward) => &self.toward[toward as usize],
        }
    }

    /// Whether `emotion` may not rise in `turn`.
    pub fn locked(&self, emotion: Emotion, turn: u64) -> bool {
        turn <= self.locked_through[emotion as usize]
    }

    pub fn knowledge(&self) -> &[Known] {
        &self.knowledge
    }

    pub fn flags(&self) -> &BTreeMap<String, Value> {
        &self.flags
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    /// By the character's id.
    pub(crate) characters: BTreeMap<String, Character>,
    goal: String,
    phase: Phase,
    scene: Scene,
    /// A fired node marked a change of scene; the director has not yet
    /// described the new one, so the old one stands.
    #[serde(default)]
    scene_awaits: bool,
    pub(crate) events: Vec<Event>,
    pub(crate) flags: BTreeMap<String, Value>,
    /// The chat's turns so far; the current one while a turn runs.
    pub(crate) turn: u64,
    /// The turn of the director's last run; none before its first.
    director_turn: Option<u64>,
    pressure: f64,
    /// The texts of the last nodes that fired, the oldest first.
    happened: Vec<String>,
    /// The turn the reply's model was last shown a line (spec 7).
    line_turn: Option<u64>,
    /// Whether the director is due on the next turn, and why.
    due: Option<Due>,
}

impl State {
    /// A character joining starts at the values of spec section 4; one already
    /// here keeps its own.
    pub fn join(&mut self, id: &str) {
        self.characters.entry(id.to_string()).or_default();
    }

    /// A character leaving takes its values with it.
    pub fn leave(&mut self, id: &str) {
        self.characters.remove(id);
    }

    pub fn character(&self, id: &str) -> Option<&Character> {
        self.characters.get(id)
    }

    pub fn characters(&self) -> impl Iterator<Item = (&str, &Character)> {
        self.characters
            .iter()
            .map(|(id, character)| (id.as_str(), character))
    }

    /// Sets a value outright, within the limits (tests); false when the
    /// character is not in the chat.
    #[cfg(test)]
    pub(crate) fn set(&mut self, id: &str, target: Target, value: f64) -> bool {
        let Some(character) = self.characters.get_mut(id) else {
            return false;
        };
        *character.slot_mut(target) = bounded(value);
        true
    }

    pub fn goal(&self) -> &str {
        &self.goal
    }

    /// The goal, cut at a word to its length.
    pub(crate) fn set_goal(&mut self, goal: &str) {
        self.goal = cut_at_word(goal, GOAL_CHARS);
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub(crate) fn set_phase(&mut self, phase: Phase) {
        self.phase = phase;
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// The scene described: a change of scene that awaited it is done.
    pub fn set_scene(&mut self, scene: Scene) {
        self.scene = scene;
        self.scene_awaits = false;
    }

    /// Whether a change of scene awaits its description (spec section 5).
    pub fn scene_awaits(&self) -> bool {
        self.scene_awaits
    }

    pub(crate) fn await_scene(&mut self) {
        self.scene_awaits = true;
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    pub fn flags(&self) -> &BTreeMap<String, Value> {
        &self.flags
    }

    pub fn turn(&self) -> u64 {
        self.turn
    }

    pub fn director_turn(&self) -> Option<u64> {
        self.director_turn
    }

    /// Notes that the director ran in the current turn.
    pub fn director_ran(&mut self) {
        self.director_turn = Some(self.turn);
    }

    pub(crate) fn pressure(&self) -> f64 {
        self.pressure
    }

    pub(crate) fn set_pressure(&mut self, pressure: f64) {
        self.pressure = bounded(pressure);
    }

    /// The texts of the last 8 nodes that fired, the oldest first.
    pub fn happened(&self) -> &[String] {
        &self.happened
    }

    /// A node with `text` fired; the oldest text goes past the eighth.
    pub(crate) fn happen(&mut self, text: &str) {
        self.happened.push(text.to_string());
        let over = self.happened.len().saturating_sub(HAPPENED_MOST);
        self.happened.drain(..over);
    }

    pub(crate) fn line_turn(&self) -> Option<u64> {
        self.line_turn
    }

    /// Notes that the reply's model is shown a line in the current turn.
    pub(crate) fn line_shown(&mut self) {
        self.line_turn = Some(self.turn);
    }

    pub fn due(&self) -> Option<Due> {
        self.due
    }

    /// Sets why the director is due next turn; `play_turn` sets it to a fired
    /// node, a reason kept from a turn without the director, or none, so a
    /// failed run is marked after the turn is played.
    pub fn set_due(&mut self, due: Option<Due>) {
        self.due = due;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::{EVENTS_MOST, FLAGS_MOST, KNOWLEDGE_MOST};
    use crate::lists::{flag, know, log};

    fn full_character(seed: f64) -> Character {
        let mut character = Character::default();
        for (at, value) in character.emotions.iter_mut().enumerate() {
            *value = (seed + at as f64 * 0.07) % 1.0;
        }
        character.body = [0.1, 0.2, 0.3, 0.4, 0.5, 0.987_654_321];
        character.toward = [0.9, 0.8, 0.7, 0.6, 0.5];
        character.locked_through[1] = 12;
        for at in 0..KNOWLEDGE_MOST {
            let value = match at % 3 {
                0 => Value::Text(format!("answer {at}")),
                1 => Value::Number(at as f64 * 1.5),
                _ => Value::YesNo(at % 2 == 0),
            };
            know(
                &mut character.knowledge,
                &format!("topic {at}"),
                value,
                at as f64 / 50.0,
            );
        }
        for at in 0..FLAGS_MOST {
            flag(
                &mut character.flags,
                &format!("flag {at}"),
                Value::Number(at as f64),
            );
        }
        character
    }

    #[test]
    fn a_full_state_is_read_back_from_json_as_it_was() {
        let mut state = State::default();
        state.characters.insert("mira".into(), full_character(0.13));
        state
            .characters
            .insert("tobin".into(), full_character(0.61));
        state.set_goal("Get the ledger out of the harbour office before the watch changes");
        state.set_phase(Phase::Aftermath);
        let details = (0..DETAILS_MOST).map(|at| format!("detail {at}")).collect();
        state.set_scene(Scene::new(
            "harbour office",
            Some(TimeOfDay::Night),
            vec!["mira".into(), "tobin".into()],
            details,
        ));
        for turn in 0..EVENTS_MOST as u64 {
            log(
                &mut state.events,
                &format!("event {turn}"),
                turn,
                turn as f64 / 64.0,
            );
        }
        for at in 0..FLAGS_MOST {
            flag(
                &mut state.flags,
                &format!("chat flag {at}"),
                Value::Text(format!("v{at}")),
            );
        }
        state.turn = 51;
        state.director_ran();
        state.set_pressure(0.2);
        for at in 0..HAPPENED_MOST {
            state.happen(&format!("fired {at}"));
        }
        state.line_shown();
        state.set_due(Some(Due::RunFailed));

        let json = serde_json::to_string(&state).expect("the state is written");
        let back: State = serde_json::from_str(&json).expect("the state is read");
        assert_eq!(back, state);
    }

    #[test]
    fn an_empty_state_is_read_back_from_json_as_it_was() {
        let state = State::default();
        let json = serde_json::to_string(&state).expect("the state is written");
        assert_eq!(
            serde_json::from_str::<State>(&json).expect("the state is read"),
            state
        );
    }

    #[test]
    fn a_character_joining_starts_at_zero_and_one_leaving_takes_its_values() {
        let mut state = State::default();
        state.join("mira");
        let mira = state.character("mira").expect("mira joined");
        assert_eq!(mira, &Character::default());
        assert!(
            Emotion::ALL
                .iter()
                .all(|&emotion| mira.value(Target::Emotion(emotion)) == 0.0)
        );
        assert!(
            Body::ALL
                .iter()
                .all(|&body| mira.value(Target::Body(body)) == 0.0)
        );
        assert!(
            Toward::ALL
                .iter()
                .all(|&toward| mira.value(Target::Toward(toward)) == 0.0)
        );
        assert!(mira.knowledge().is_empty() && mira.flags().is_empty());

        state.set("mira", Target::Emotion(Emotion::Joy), 0.6);
        state.join("mira");
        assert_eq!(
            state
                .character("mira")
                .map(|mira| mira.value(Target::Emotion(Emotion::Joy))),
            Some(0.6)
        );
        state.leave("mira");
        assert!(state.character("mira").is_none());
        state.join("mira");
        assert_eq!(state.character("mira"), Some(&Character::default()));
    }

    #[test]
    fn a_scene_keeps_two_details_and_a_goal_its_length() {
        let details = (0..6).map(|at| format!("detail {at}")).collect();
        let scene = Scene::new("deck", None, vec![], details);
        assert_eq!(scene.details(), ["detail 0", "detail 1"]);
        assert_eq!(scene.time_of_day(), "");
        let mut state = State::default();
        state.set_goal(&"word ".repeat(60));
        assert!(state.goal().chars().count() <= GOAL_CHARS);
        assert!(state.goal().ends_with("word"));
    }

    #[test]
    fn the_time_of_day_is_one_of_five_words() {
        let words = TimeOfDay::ALL.map(TimeOfDay::word);
        assert_eq!(
            words,
            ["morning", "midday", "afternoon", "evening", "night"]
        );
        assert_eq!(TimeOfDay::from_word(" Evening "), Some(TimeOfDay::Evening));
        assert_eq!(TimeOfDay::from_word("dawn"), None);
        let scene = Scene::new("deck", Some(TimeOfDay::Midday), vec![], vec![]);
        assert_eq!(scene.time_of_day(), "midday");
    }

    #[test]
    fn what_already_happened_keeps_the_last_8_fired_texts() {
        let mut state = State::default();
        for at in 0..10 {
            state.happen(&format!("fired {at}"));
        }
        let kept: Vec<String> = (2..10).map(|at| format!("fired {at}")).collect();
        assert_eq!(state.happened(), kept);
    }

    #[test]
    fn the_turn_of_the_last_line_is_the_turn_it_was_shown() {
        let mut state = State::default();
        assert_eq!(state.line_turn(), None);
        state.turn = 4;
        state.line_shown();
        state.turn = 6;
        assert_eq!(state.line_turn(), Some(4));
    }
}
