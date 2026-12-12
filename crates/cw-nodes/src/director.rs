//! The director's side of NODES that knows no model (spec sections 7, 9, 10
//! and 17): its instructions for a run and the dial's level
//! ([`instructions`]), the answer's JSON schema ([`schema`]), what it is told
//! of the chat ([`Given::told`]) and whether it is due ([`due`]). The call
//! itself, its time limit and its failures are the chat's (`cw-chat`).
//!
//! Traps: the turn counter rises in step 3, after the director, so `due`
//! counts the coming turn (`turn + 1`). The schema is strict, so every part
//! is required: what may be missing is nullable or an empty list, and null
//! reads as missing ([`crate::Answer::read`]). The instructions are spec 18's
//! text as written (`director/instructions.txt`, a test compares it with the
//! spec); the rules the code cannot check are [`PROMPT_ONLY`], quoted from it,
//! which a server test finds in the prompt sent.

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

use crate::consts::{DIAL_NODES, DIAL_POOL};
use crate::node::Scope;
use crate::state::{Body, Emotion, Target, Toward};
use crate::view::word;
use crate::{Dial, Pool, Rhythm, Run, State, TimeOfDay};

/// The rules no code checks, only the prompt tells (spec 5 and 7), quoted
/// from spec 18's text.
pub const PROMPT_ONLY: [&str; 5] = [
    "you never write dialogue or narration, and you never tell that model what a character says or does.",
    "in the language of the chat.",
    "Name nobody's gender unless the chat has.",
    "Never what the user's own character does, says, thinks or feels.",
    "name the character; never what they answer, tell or reveal",
];

/// Spec 18's text word for word, with `{count}`, `{scene_count}`, `{level}`.
const TEXT: &str = include_str!("director/instructions.txt");

/// Spec 18's sentence put before the dial's part on the setup run.
const SETUP: &str = "There is no state yet: this is the first run. Give the scene, goal and \
phase from the card and the messages, starting values only where the card gives reason for \
them, and the first nodes; the number for a changed scene holds.";

/// The dial's part (spec 18), by `Dial`'s order.
const DIAL_PARTS: [&str; 4] = [
    "How far to go: stay close to the scene. Every node is small: a gesture, a change of mood, \
a sound, the weather, a memory that surfaces, a quiet moment. Nobody new appears, nothing \
breaks, nothing arrives. Never set \"scene_change\".",
    "How far to go: of the nodes in the pool, two in three are small (a gesture, a mood, the \
weather, a quiet moment). One in three is a real complication nobody asked for: someone turns \
up, something goes wrong or is found, news arrives, a plan meets an obstacle. The story keeps \
its direction but does not run on rails.",
    "How far to go: at least half the nodes in the pool are complications: arrivals, obstacles, \
discoveries, a character acting on a want of their own that crosses what the user expects. Let \
scenes end: when a scene has given what it had, a node may move the story elsewhere with \
\"scene_change\". The rest are small.",
    "How far to go: reach for what is least expected and still possible in this world: a \
reversal, a secret that comes out, a sudden danger, a character who changes sides, a scene cut \
short. Most nodes in the pool are large. Do not protect the user's plans. Stay inside the \
card's world and its tone: chaos is surprise, not nonsense.",
];

/// The system message of `run` at `dial`, with the run's two `numbers`:
/// spec 18's text, the setup sentence before the dial's part on the setup run.
pub fn instructions(run: Run, dial: Dial, numbers: Numbers) -> String {
    let part = DIAL_PARTS[dial as usize];
    let level = match run {
        Run::Setup => format!("{SETUP}\n\n{part}"),
        Run::Director => part.to_string(),
    };
    TEXT.trim_end()
        .replace("{count}", &numbers.unchanged.to_string())
        .replace("{scene_count}", &numbers.changed.to_string())
        .replace("{level}", &level)
}

/// The two numbers of new nodes the director may invent on a run (spec 9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numbers {
    /// For an unchanged scene.
    pub unchanged: usize,
    /// For a changed scene, the setup run and the run after a node's mark.
    pub changed: usize,
}

/// The two numbers at `dial` and `rhythm` for the pool in force: the level's
/// number per run times N, not above the free room (the level's pool size
/// less the nodes whose condition holds now); twice that for a changed
/// scene, not above the free room counted without the old scene's nodes.
/// While a node's change of scene awaits its description, both are that.
pub fn numbers(dial: Dial, rhythm: Rhythm, state: &State, pool: &Pool) -> Numbers {
    let size = DIAL_POOL[dial as usize];
    let holding = |scene_too: bool| {
        pool.nodes()
            .filter(|node| scene_too || node.scope() == Scope::Chat)
            .filter(|node| node.condition().holds(state))
            .count()
    };
    let per_run = DIAL_NODES[dial as usize] * rhythm.every() as usize;
    let changed = (2 * per_run).min(size.saturating_sub(holding(false)));
    // After a node's mark the reader allows the changed number either way.
    let unchanged = match state.scene_awaits() {
        true => changed,
        false => per_run.min(size.saturating_sub(holding(true))),
    };
    Numbers { unchanged, changed }
}

/// Whether the director is due on the coming turn of a chat with `state` in
/// force (spec 10): it never ran on it (the setup run), the coming turn less
/// the turn of its last run that answered is N or more, a node fired on the
/// turn before, or its run on the turn before failed.
pub fn due(state: &State, rhythm: Rhythm) -> bool {
    match state.director_turn() {
        None => true,
        Some(last) => state.due().is_some() || state.turn() + 1 - last >= rhythm.every(),
    }
}

/// How a turn's director or setup run went (spec 3), for the testing view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// It answered, and the answer was read (what of it was left out is in
    /// the kept answer's verdicts).
    Ran,
    /// The call failed.
    Failed,
    /// It took longer than the time limit.
    TimedOut,
    /// Its answer could not be read.
    Unreadable,
    /// Its answer was cut by the limit on its length.
    Cut,
    /// Not called: Write again played the answer kept for the turn (spec 11).
    PlayedAgain,
}

/// A run of the director in a turn's record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct Directed {
    pub run: Run,
    pub outcome: Outcome,
    /// The tokens of its prompt and answer ...
    pub input: u64,
    pub output: u64,
    /// ... the app's estimate, where the provider told none.
    pub estimated: bool,
}

/// What the director is told of the chat.
pub struct Given<'a> {
    /// The card's describing texts as the reply gets them.
    pub card: &'a str,
    /// Each character's number and name.
    pub characters: &'a [(String, String)],
    /// The state and pool in force; none on the setup run.
    pub state: Option<(&'a State, &'a Pool)>,
    /// What was said, oldest first, each as "Name: text".
    pub messages: &'a [String],
}

impl Given<'_> {
    /// The user message of the director's call.
    pub fn told(&self) -> String {
        let characters: Vec<String> = self
            .characters
            .iter()
            .map(|(number, name)| format!("{number}: {name}"))
            .collect();
        let mut told = format!(
            "The card:\n{}\n\nThe characters:\n{}\n",
            self.card,
            characters.join("\n")
        );
        if let Some((state, pool)) = self.state {
            told.push_str(&in_short(state, pool));
        }
        told.push_str(&format!("\nWhat was said:\n{}", self.messages.join("\n\n")));
        told
    }
}

/// The state and pool in short (spec 7), each part under its heading, "none"
/// where it holds nothing; the paths are those of spec 18's conditions.
fn in_short(state: &State, pool: &Pool) -> String {
    let scene = state.scene();
    let mut values = Vec::new();
    let mut known = Vec::new();
    for (name, value) in state.flags() {
        known.push(format!("chat.flag.{name} = {}", said(value)));
    }
    for (id, character) in state.characters() {
        let targets = (Emotion::ALL
            .iter()
            .map(|&e| (Target::Emotion(e), "emotion")))
        .chain(Body::ALL.iter().map(|&b| (Target::Body(b), "body")))
        .chain(Toward::ALL.iter().map(|&t| (Target::Toward(t), "user")));
        for (target, group) in targets {
            let value = character.value(target);
            // Not 0 to two decimals.
            if (value * 100.0).round() != 0.0 {
                values.push(format!(
                    "character.{id}.{group}.{} {value:.2}",
                    word(&target)
                ));
            }
        }
        for (name, value) in character.flags() {
            known.push(format!("character.{id}.flag.{name} = {}", said(value)));
        }
        for record in character.knowledge() {
            known.push(format!(
                "character.{id}.knows.{} = {} (sure {:.2})",
                record.topic(),
                said(record.value()),
                record.sure()
            ));
        }
    }
    let mut events: Vec<&crate::state::Event> = state.events().iter().collect();
    events.sort_by(|a, b| b.weight().total_cmp(&a.weight()));
    let events = (events.iter().take(5)).map(|event| format!("- {}", event.line()));
    let nodes = pool.nodes().map(|node| {
        let condition = match node.condition().written() {
            "" => "no condition".to_string(),
            written => format!("condition {written}"),
        };
        let holds = match node.condition().holds(state) {
            true => "holds now",
            false => "does not hold now",
        };
        format!(
            "- {} ({}, scope {}), {condition}, {holds}: {}",
            node.name(),
            word(&node.kind()),
            word(&node.scope()),
            node.text()
        )
    });
    let lasting = pool.texts().iter().map(|text| format!("- {}", text.text()));
    let happened = state.happened().iter().map(|text| format!("- {text}"));
    let part = |heading: &str, lines: Vec<String>| match lines.is_empty() {
        true => format!("\n{heading}:\nnone\n"),
        false => format!("\n{heading}:\n{}\n", lines.join("\n")),
    };
    let mut short = format!(
        "\nThe scene: {}, {}; present: {}; details: {}\nThe goal: {}\nThe phase: {}\n",
        scene.place(),
        scene.time_of_day(),
        scene.present().join(", "),
        scene.details().join(", "),
        state.goal(),
        word(&state.phase())
    );
    short.push_str(&part("The values that are not 0", values));
    short.push_str(&part("Flags and knowledge", known));
    short.push_str(&part("The event log, the five heaviest", events.collect()));
    short.push_str(&part("The pool", nodes.collect()));
    short.push_str(&part("Lasting texts", lasting.collect()));
    short.push_str(&part("Already happened", happened.collect()));
    short
}

/// A flag's or knowledge's value as a condition writes it.
fn said(value: &crate::state::Value) -> String {
    match value {
        crate::state::Value::YesNo(yes) => yes.to_string(),
        crate::state::Value::Number(number) => number.to_string(),
        crate::state::Value::Text(text) => format!("\"{text}\""),
    }
}

/// The answer's strict JSON schema, the same for the setup run (spec 17):
/// every part required but nullable, the allowed words named.
pub fn schema() -> Json {
    object(vec![
        ("scene", nullable(scene())),
        ("goal", nullable(text())),
        ("phase", words(&["action", "aftermath"])),
        ("scene_changed", nullable(json!({ "type": "boolean" }))),
        ("values", nullable(list(changes()))),
        ("flags", nullable(list(flag()))),
        ("knows", nullable(list(know()))),
        ("event", nullable(event())),
        ("line", nullable(text())),
        ("drop", nullable(list(text()))),
        ("nodes", nullable(list(node(2)))),
    ])
}

fn object(fields: Vec<(&str, Json)>) -> Json {
    let required: Vec<&str> = fields.iter().map(|(key, _)| *key).collect();
    let properties: serde_json::Map<String, Json> = fields
        .into_iter()
        .map(|(key, kind)| (key.to_string(), kind))
        .collect();
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false
    })
}

fn list(item: Json) -> Json {
    json!({ "type": "array", "items": item })
}

fn text() -> Json {
    json!({ "type": "string" })
}

fn number() -> Json {
    json!({ "type": "number" })
}

fn whole() -> Json {
    json!({ "type": "integer" })
}

/// `schema` or null.
fn nullable(schema: Json) -> Json {
    json!({ "anyOf": [schema, { "type": "null" }] })
}

/// One of `allowed`, or null.
fn words(allowed: &[&str]) -> Json {
    let mut allowed: Vec<Json> = allowed.iter().map(|word| json!(word)).collect();
    allowed.push(Json::Null);
    json!({ "type": ["string", "null"], "enum": allowed })
}

fn changes() -> Json {
    object(vec![("path", text()), ("change", number())])
}

fn flag() -> Json {
    let value = json!({ "anyOf": [{ "type": "boolean" }, number(), text()] });
    object(vec![("path", text()), ("value", value)])
}

fn know() -> Json {
    object(vec![
        ("character", whole()),
        ("topic", text()),
        ("value", text()),
        ("sure", number()),
    ])
}

fn event() -> Json {
    object(vec![("text", text()), ("weight", number())])
}

fn scene() -> Json {
    object(vec![
        ("place", nullable(text())),
        ("time", words(&TimeOfDay::ALL.map(TimeOfDay::word))),
        ("present", nullable(list(text()))),
        ("details", nullable(list(text()))),
    ])
}

/// A node whose follow-ups nest `depth` deeper.
fn node(depth: usize) -> Json {
    let effects = object(vec![
        ("values", nullable(list(changes()))),
        ("flags", nullable(list(flag()))),
        ("knows", nullable(list(know()))),
        ("goal", nullable(text())),
        ("phase", words(&["action", "aftermath"])),
        ("scene_change", nullable(json!({ "type": "boolean" }))),
        ("event", nullable(event())),
    ]);
    let mut parts = vec![
        ("name", nullable(text())),
        (
            "kind",
            words(&["character", "environment", "event", "pause"]),
        ),
        ("chance", nullable(number())),
        ("wait", nullable(whole())),
        ("rest", nullable(whole())),
        ("lasting", nullable(whole())),
        ("lifetime", nullable(whole())),
        ("scope", words(&["scene", "chat"])),
        ("condition", nullable(text())),
        ("text", nullable(text())),
        ("effects", nullable(effects)),
    ];
    if depth > 0 {
        parts.push(("follow_ups", nullable(list(node(depth - 1)))));
    }
    object(parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::answer::PARTS;
    use crate::node::testing::{chat, named};
    use crate::state::Due;

    fn state(turn: u64, last: Option<u64>) -> State {
        let mut state = State::default();
        for _ in 0..last.unwrap_or(0) {
            state.turn += 1;
        }
        if last.is_some() {
            state.director_ran();
        }
        while state.turn < turn {
            state.turn += 1;
        }
        state
    }

    #[test]
    fn every_third_turn_runs_on_turns_1_4_7() {
        // Turn 1 is the setup run; the turn that comes is `turn + 1`.
        let mut state = state(1, Some(1));
        let mut ran = vec![1];
        for coming in 2..=7 {
            if due(&state, Rhythm::Every3) {
                ran.push(coming);
                state.turn += 1;
                state.director_ran();
            } else {
                state.turn += 1;
            }
        }
        assert_eq!(ran, vec![1, 4, 7]);
    }

    #[test]
    fn the_count_is_taken_on_the_turn_about_to_be_played() {
        // Ran on 4, 4 turns played: turn 5 comes, 5 - 4 = 1 < 2.
        assert!(!due(&state(4, Some(4)), Rhythm::Every2));
        // 5 played: turn 6 comes, 6 - 4 = 2.
        assert!(due(&state(5, Some(4)), Rhythm::Every2));
    }

    #[test]
    fn a_node_fired_on_the_turn_before_makes_it_due_whatever_the_rhythm() {
        let mut state = state(2, Some(2));
        assert!(!due(&state, Rhythm::Every5));
        state.set_due(Some(Due::NodeFired));
        assert!(due(&state, Rhythm::Every5));
    }

    #[test]
    fn a_failed_run_is_due_again() {
        let mut state = state(2, Some(1));
        state.set_due(Some(Due::RunFailed));
        assert!(due(&state, Rhythm::Every5));
    }

    #[test]
    fn a_failed_run_stays_due_over_a_turn_played_without_the_director() {
        // Write again after a failed run: the turn is played, the director not asked.
        let mut state = state(1, Some(1));
        state.set_due(Some(Due::RunFailed));
        let mut dice = crate::dice::Dice::seeded(1);
        let mut pool = Pool::default();
        crate::play::play_turn(&mut state, &mut pool, Dial::Balanced, &mut dice, &[], false);
        assert!(due(&state, Rhythm::Every3));
    }

    #[test]
    fn a_state_the_director_never_ran_on_is_due() {
        assert!(due(&state(3, None), Rhythm::Every5));
    }

    /// A pool of `holding` chat nodes whose condition holds, `waiting` whose
    /// does not and `scene` scene nodes that hold.
    fn pool(holding: usize, waiting: usize, scene: usize) -> Pool {
        let mut pool = Pool::default();
        let mut enter = |name: String, with: Json| {
            pool.enter(named(&name, with));
        };
        (0..holding).for_each(|at| enter(format!("h{at}"), json!({})));
        (0..waiting)
            .for_each(|at| enter(format!("w{at}"), json!({ "condition": "chat.turn > 50" })));
        (0..scene).for_each(|at| enter(format!("s{at}"), json!({ "scope": "scene" })));
        pool
    }

    fn counted(dial: Dial, rhythm: Rhythm, pool: &Pool) -> (usize, usize) {
        let Numbers { unchanged, changed } = numbers(dial, rhythm, &chat(), pool);
        (unchanged, changed)
    }

    #[test]
    fn an_empty_pool_gives_the_levels_number_and_twice_it() {
        assert_eq!(
            counted(Dial::Balanced, Rhythm::Every1, &pool(0, 0, 0)),
            (2, 4)
        );
    }

    #[test]
    fn n_times_the_number_stops_at_the_free_room() {
        // Bold, every 3rd: 9 and 18, the room 8 - 2 = 6.
        assert_eq!(counted(Dial::Bold, Rhythm::Every3, &pool(2, 0, 0)), (6, 6));
    }

    #[test]
    fn a_node_whose_condition_does_not_hold_takes_no_room() {
        // Gentle: room 4 - 1, the three waiting nodes not counted.
        assert_eq!(
            counted(Dial::Gentle, Rhythm::Every5, &pool(1, 3, 0)),
            (3, 3)
        );
    }

    #[test]
    fn a_pool_above_the_levels_size_gives_none_never_below_0() {
        // The dial lowered to Gentle under a pool of 6 holding.
        assert_eq!(
            counted(Dial::Gentle, Rhythm::Every1, &pool(6, 0, 0)),
            (0, 0)
        );
    }

    #[test]
    fn the_changed_scene_number_counts_the_room_without_the_old_scenes_nodes() {
        // Balanced: room 6 - 4 = 2 unchanged; without the 3 scene nodes 6 - 1 = 5.
        assert_eq!(
            counted(Dial::Balanced, Rhythm::Every2, &pool(1, 0, 3)),
            (2, 5)
        );
    }

    #[test]
    fn after_a_nodes_change_of_scene_the_director_is_told_the_changed_number() {
        // Balanced, every reply: 2 for the scene, 4 once the 3 scene nodes go.
        let mut state = chat();
        state.await_scene();
        let numbers = numbers(Dial::Balanced, Rhythm::Every1, &state, &pool(1, 0, 3));
        let told = instructions(Run::Director, Dial::Balanced, numbers);
        let both = "at most 4 new nodes now; if you set \"scene_changed\" to true, at most 4.";
        assert!(told.contains(both));
    }

    /// A chat with values, flags, knowledge, six events, two nodes and a
    /// fired text, told to the director.
    fn told_of_a_chat() -> String {
        let mut state = chat();
        state.set(
            "3",
            crate::state::Target::Emotion(crate::Emotion::Fear),
            0.354,
        );
        state.set(
            "3",
            crate::state::Target::Emotion(crate::Emotion::Joy),
            0.001,
        );
        state
            .flags
            .insert("door".into(), crate::state::Value::YesNo(true));
        let mira = state.characters.get_mut("3").unwrap();
        mira.knowledge.push(crate::state::Known {
            topic: "letter".into(),
            value: crate::state::Value::Text("burned".into()),
            sure: 0.6,
        });
        for at in 1..=6 {
            state.events.push(crate::state::Event {
                line: format!("event {at}"),
                turn: at,
                weight: at as f64 / 10.0,
            });
        }
        state.happen("The lamp went out.");
        let mut pool = Pool::default();
        let fear =
            |above: &str| json!({ "condition": format!("character.3.emotion.fear > {above}") });
        pool.enter(named("shaken", fear("0.3")));
        pool.enter(named("panics", fear("0.5")));
        let characters = [("3".to_string(), "Mira".to_string())];
        let messages = ["Mira: Hello.".to_string()];
        Given {
            card: "Keeper of the light.",
            characters: &characters,
            state: Some((&state, &pool)),
            messages: &messages,
        }
        .told()
    }

    #[test]
    fn the_director_is_told_the_state_in_short() {
        let told = told_of_a_chat();
        for part in [
            "character.3.emotion.fear 0.35",
            "chat.flag.door = true",
            "character.3.knows.letter = \"burned\" (sure 0.60)",
            "event 6",
            "event 2",
            "shaken (event, scope chat), condition character.3.emotion.fear > 0.3, holds now",
            "panics (event, scope chat), condition character.3.emotion.fear > 0.5, does not hold now",
            "Already happened:\n- The lamp went out.",
            "What was said:\nMira: Hello.",
        ] {
            assert!(told.contains(part), "{part} in {told}");
        }
        // Values of 0 to two decimals, the sixth heaviest event and the
        // state's own form are left out.
        for part in ["emotion.joy", "event 1", "\"turn\"", "{"] {
            assert!(!told.contains(part), "{part} in {told}");
        }
    }

    /// Spec 18's text block, as the spec writes it.
    fn spec_text() -> String {
        let spec = include_str!("../../../docs/nodes-spec.md");
        let section = &spec[spec.find("## 18.").unwrap()..];
        let start = section.find("```\n").unwrap() + 4;
        let end = start + section[start..].find("\n```").unwrap();
        section[start..end].to_string()
    }

    #[test]
    fn the_instructions_are_spec_18s_text_with_both_numbers_and_the_dials_part() {
        let numbers = Numbers {
            unchanged: 1,
            changed: 2,
        };
        let spec = include_str!("../../../docs/nodes-spec.md");
        assert!(
            DIAL_PARTS
                .iter()
                .all(|part| spec.contains(&format!("`{part}`")))
        );
        assert!(spec.contains(&format!("`{SETUP}`")));
        let filled = |level: &str| {
            spec_text()
                .replace("{count}", "1")
                .replace("{scene_count}", "2")
                .replace("{level}", level)
        };
        let bold = instructions(Run::Director, Dial::Bold, numbers);
        assert_eq!(bold, filled(DIAL_PARTS[2]));
        assert!(
            bold.contains(
                "at most 1 new nodes now; if you set \"scene_changed\" to true, at most 2."
            )
        );
        let setup = instructions(Run::Setup, Dial::Gentle, numbers);
        assert_eq!(setup, filled(&format!("{SETUP}\n\n{}", DIAL_PARTS[0])));
        assert!(PROMPT_ONLY.iter().all(|rule| setup.contains(rule)));
    }

    #[test]
    fn the_schema_names_every_part_the_allowed_words_and_null() {
        let schema = schema();
        assert_eq!(schema["required"], json!(PARTS));
        let time = &schema["properties"]["scene"]["anyOf"][0]["properties"]["time"]["enum"];
        let words = json!(["morning", "midday", "afternoon", "evening", "night", null]);
        assert_eq!(time, &words);
        assert_eq!(
            schema["properties"]["phase"]["enum"],
            json!(["action", "aftermath", null])
        );
        let node = &schema["properties"]["nodes"]["anyOf"][0]["items"]["properties"];
        assert_eq!(node["scope"]["enum"], json!(["scene", "chat", null]));
        assert_eq!(schema["properties"]["line"]["anyOf"][1]["type"], "null");
    }

    #[test]
    fn a_scene_written_to_the_schema_is_read_whole() {
        // The live tries (243h): "present" asked as numbers was refused by the reader.
        let asked = &schema()["properties"]["scene"]["anyOf"][0]["properties"];
        let present = match asked["present"]["anyOf"][0]["items"]["type"].as_str() {
            Some("string") => json!("Mara"),
            _ => json!(1),
        };
        let scene = json!({ "place": "Wend", "time": "evening", "present": [present] });
        let text = json!({ "goal": "Reach Wend.", "scene": scene });
        let numbers = numbers(Dial::Balanced, Rhythm::Every1, &chat(), &Pool::default());
        let answer = crate::Answer::read(
            &text.to_string(),
            Run::Setup,
            Dial::Balanced,
            numbers,
            &chat(),
            &Pool::default(),
        )
        .unwrap();
        assert_eq!(answer.verdicts(), []);
    }
}
