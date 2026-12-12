use serde_json::{Value as Json, json};

use super::*;
use crate::lists::{flag, know, log};
use crate::node::testing::{chat, named, written};
use crate::state::{Emotion, Toward};
use crate::{Dice, Value, play_turn};

/// Numbers of new nodes well above any test's.
const ROOMY: Numbers = Numbers {
    unchanged: 8,
    changed: 16,
};

/// `answer` read as `run`'s at `dial` with `numbers`, in `state` and `pool`.
fn read_in(
    answer: &Json,
    run: Run,
    dial: Dial,
    numbers: Numbers,
    state: &State,
    pool: &Pool,
) -> Answer {
    Answer::read(&answer.to_string(), run, dial, numbers, state, pool).expect("the answer reads")
}

/// `answer` read as a director's at Balanced in `chat()`, an empty pool.
fn director(answer: &Json) -> Answer {
    read_in(
        answer,
        Run::Director,
        Dial::Balanced,
        ROOMY,
        &chat(),
        &Pool::default(),
    )
}

fn cut(part: &str) -> Verdict {
    Verdict::Cut { part: part.into() }
}

fn dropped(part: &str, why: Left) -> Verdict {
    Verdict::Dropped {
        part: part.into(),
        why,
    }
}

/// The parts the verdicts name of `kind` ("mended", "refused"), in order.
fn named_by<'a>(answer: &'a Answer, kind: &str) -> Vec<&'a str> {
    (answer.verdicts().iter())
        .filter_map(|verdict| match (verdict, kind) {
            (Verdict::Refused { part, .. }, "refused")
            | (Verdict::Mended { part, .. }, "mended") => Some(part.as_str()),
            _ => None,
        })
        .collect()
}

fn names(answer: &Answer) -> Vec<&str> {
    answer.nodes.iter().map(Node::name).collect()
}

fn pool_names(pool: &Pool) -> Vec<&str> {
    pool.nodes().map(Node::name).collect()
}

/// The example node named `name`.
fn node(name: &str) -> Json {
    written(json!({ "name": name }))
}

/// A pool of the scene node "quay" (fired on turn 1, its text lasting) and
/// the chat node "letter", in a chat on turn 1.
fn scene_and_chat() -> (State, Pool) {
    let mut state = chat();
    state.turn = 1;
    let mut pool = Pool::default();
    pool.enter(named(
        "quay",
        json!({ "scope": "scene", "lasting": 3, "rest": 2 }),
    ));
    pool.enter(named("letter", json!({})));
    pool.fired("quay", &state);
    (state, pool)
}

#[test]
fn a_clean_answer_sets_scene_goal_phase_and_gives_its_changes() {
    let (mut state, mut pool) = (chat(), Pool::default());
    let text = json!({
        "scene": { "place": "the Anchor tavern", "time": "evening", "present": ["Ines"], "details": ["rain"] },
        "goal": "Ines decides how much to tell.",
        "phase": "aftermath",
        "scene_changed": false,
        "values": [
            { "path": "character.3.emotion.fear", "change": 0.2 },
            { "path": "character.3.user.trust", "change": 0.1 },
        ],
        "flags": [
            { "path": "chat.flag.promise_made", "value": true },
            { "path": "character.3.flag.hid_it", "value": "yes" },
        ],
        "knows": [ { "character": 3, "topic": "users_job", "value": "doctor", "sure": 0.9 } ],
        "event": { "text": "A promise was made.", "weight": 0.7 },
        "line": "She is still thinking about the promise.",
        "drop": [],
        "nodes": [ node("knock") ],
    });
    let answer = read_in(&text, Run::Director, Dial::Balanced, ROOMY, &state, &pool);
    assert_eq!(answer.verdicts(), []);
    let applied = answer.apply(&mut state, &mut pool);
    let record = play_turn(
        &mut state,
        &mut pool,
        Dial::Balanced,
        &mut Dice::seeded(1),
        &applied.changes,
        true,
    );
    assert!(record.fired.is_empty() && record.dropped.is_empty());
    assert_eq!(
        applied.line.as_deref(),
        Some("She is still thinking about the promise.")
    );
    assert_eq!(pool_names(&pool), ["knock"]);
    let mut expected = chat();
    expected.turn = 1;
    expected.set_goal("Ines decides how much to tell.");
    expected.set_phase(Phase::Aftermath);
    expected.set_scene(Scene::new(
        "the Anchor tavern",
        Some(TimeOfDay::Evening),
        vec!["Ines".into()],
        vec!["rain".into()],
    ));
    let three = expected.characters.get_mut("3").unwrap();
    three.emotions[Emotion::Fear as usize] = 0.2;
    three.toward[Toward::Trust as usize] = 0.1;
    flag(&mut three.flags, "hid_it", Value::Text("yes".into()));
    know(
        &mut three.knowledge,
        "users_job",
        Value::Text("doctor".into()),
        0.9,
    );
    flag(&mut expected.flags, "promise_made", Value::YesNo(true));
    log(&mut expected.events, "A promise was made.", 1, 0.7);
    expected.set_pressure(0.05);
    assert_eq!(state, expected);
}

#[test]
fn numbers_out_of_range_are_cut_and_texts_at_a_word() {
    let long = "word ".repeat(60);
    let answer = director(&json!({
        "values": [ { "path": "character.3.emotion.fear", "change": 1.5 } ],
        "knows": [ { "character": 3, "topic": "job", "value": "doctor", "sure": 1.4 } ],
        "event": { "text": "A promise.", "weight": -0.2 },
        "goal": long,
    }));
    for part in ["values.0", "knows.0", "event", "goal"] {
        assert!(answer.verdicts().contains(&cut(part)), "{part}");
    }
    assert!(answer.goal.as_ref().unwrap().chars().count() <= GOAL_CHARS);
}

#[test]
fn a_nodes_faulty_parts_are_mended_and_it_stays() {
    let answer = director(
        &json!({ "nodes": [ written(json!({ "name": "knock", "wait": 0, "rest": 1, "scope": "once" })) ] }),
    );
    assert_eq!(names(&answer), ["knock"]);
    let mended = |part: &str, why: Why| Verdict::Mended {
        part: part.into(),
        why,
    };
    assert_eq!(
        answer.verdicts(),
        [
            mended("nodes.0.scope", Why::UnknownWord),
            mended("nodes.0.wait", Why::Limited),
            mended("nodes.0.rest", Why::Limited),
        ]
    );
}

#[test]
fn a_node_is_refused_only_without_text_or_with_an_unreadable_condition() {
    let answer = director(&json!({ "nodes": [
        written(json!({ "name": "mute", "text": "" })),
        written(json!({ "name": "odd", "condition": "fear >>> 2" })),
        written(json!({ "name": "unknown", "condition": "character.9.emotion.fear > 0.1" })),
        written(json!({ "name": "odd_form", "condition": 5 })),
        json!("a knock"),
        node("good"),
    ] }));
    assert_eq!(names(&answer), ["good"]);
    assert_eq!(
        named_by(&answer, "refused"),
        [
            "nodes.0.text",
            "nodes.1.condition",
            "nodes.2.condition",
            "nodes.3.condition",
            "nodes.4"
        ]
    );
}

#[test]
fn an_effect_naming_something_unknown_is_left_out_at_its_part_the_node_enters() {
    let answer = director(
        &json!({ "nodes": [written(json!({ "name": "loose", "effects": {
        "values": [
            { "path": "weather", "change": 0.1 },
            { "path": "character.3.flag.door", "change": 0.1 },
            { "path": "character.4.body.pain", "change": 0.1 },
            { "path": "character.3.body.pain", "change": 0.1 }
        ],
        "flags": [ { "path": "character.3.emotion.fear", "value": true } ],
        "knows": [ { "character": 4, "topic": "door", "value": 1, "sure": 1 } ]
    } }))] }),
    );
    assert_eq!(names(&answer), ["loose"]);
    assert_eq!(answer.nodes[0].effects().changes.len(), 1);
    let mended = |part: &str, why| Verdict::Mended {
        part: part.into(),
        why,
    };
    assert_eq!(
        answer.verdicts(),
        [
            mended("nodes.0.effects.values.0", Why::UnknownName),
            mended("nodes.0.effects.values.1", Why::NotAValue),
            mended("nodes.0.effects.values.2", Why::NoCharacter),
            mended("nodes.0.effects.flags.0", Why::NotAFlag),
            mended("nodes.0.effects.knows.0", Why::NoCharacter),
        ]
    );
}

#[test]
fn an_answer_that_is_no_json_is_not_read() {
    let read = |text: &str| {
        Answer::read(
            text,
            Run::Director,
            Dial::Balanced,
            ROOMY,
            &chat(),
            &Pool::default(),
        )
    };
    assert_eq!(read("I would rather not."), Err(Unread::NoObject));
    assert_eq!(read("{ \"values\": [ "), Err(Unread::NoObject));
    assert_eq!(read("{ \"values\": [ } }"), Err(Unread::NotJson));
    assert!(read("<think>{</think> {}").is_ok());
}

#[test]
fn a_fenced_or_prefixed_answer_is_read() {
    let object = r#"{ "goal": "Find the key." }"#;
    for text in [
        format!("```json\n{object}\n```"),
        format!("Here is my answer:\n{object}\nThat is all."),
        format!("<think>The goal {{ is }} clear.</think>\n```\n{object}\n```"),
    ] {
        let answer = Answer::read(
            &text,
            Run::Director,
            Dial::Balanced,
            ROOMY,
            &chat(),
            &Pool::default(),
        );
        let answer = answer.expect(&text);
        assert_eq!(answer.goal.as_deref(), Some("Find the key."), "{text}");
        assert_eq!(answer.verdicts(), [], "{text}");
    }
}

#[test]
fn a_missing_or_unreadable_scene_goal_or_phase_leaves_the_old_one() {
    let mut state = chat();
    state.set_goal("Old goal.");
    state.set_phase(Phase::Aftermath);
    state.set_scene(Scene::new("deck", Some(TimeOfDay::Night), vec![], vec![]));
    let before = state.clone();
    for scene in [
        json!(null),
        json!("the tavern"),
        json!({ "place": "the tavern", "present": "Ines" }),
    ] {
        let answer = read_in(
            &json!({ "goal": "", "phase": "brooding", "scene": scene }),
            Run::Director,
            Dial::Balanced,
            ROOMY,
            &state,
            &Pool::default(),
        );
        let refused = match scene.is_null() {
            true => vec!["phase"],
            false => vec!["phase", "scene"],
        };
        assert_eq!(named_by(&answer, "refused"), refused, "{scene}");
        let mut applied = state.clone();
        answer.apply(&mut applied, &mut Pool::default());
        assert_eq!(applied, before, "{scene}");
    }
}

/// A state whose scene is the deck at night, Ines present, rain the detail.
fn on_deck() -> State {
    let mut state = chat();
    let scene = Scene::new(
        "deck",
        Some(TimeOfDay::Night),
        vec!["Ines".into()],
        vec!["rain".into()],
    );
    state.set_scene(scene);
    state
}

#[test]
fn a_scenes_present_or_details_missing_null_or_empty_keeps_the_old_ones() {
    for (present, details) in [
        (None, None),
        (Some(json!(null)), Some(json!(null))),
        (Some(json!([])), Some(json!([" "]))),
    ] {
        let mut state = on_deck();
        let mut scene = json!({ "place": "the hold" });
        if let Some(present) = &present {
            scene["present"] = present.clone();
        }
        if let Some(details) = &details {
            scene["details"] = details.clone();
        }
        let text = json!({ "scene": scene });
        let answer = read_in(
            &text,
            Run::Director,
            Dial::Balanced,
            ROOMY,
            &state,
            &Pool::default(),
        );
        answer.apply(&mut state, &mut Pool::default());
        assert_eq!(state.scene().place(), "the hold", "{text}");
        assert_eq!(state.scene().present(), ["Ines"], "{text}");
        assert_eq!(state.scene().details(), ["rain"], "{text}");
    }
}

#[test]
fn a_scene_naming_two_present_on_a_one_character_card_keeps_both() {
    let mut state = on_deck();
    let text = json!({ "scene": { "place": "deck", "present": ["Ines", "the guest"] } });
    let answer = read_in(
        &text,
        Run::Director,
        Dial::Balanced,
        ROOMY,
        &state,
        &Pool::default(),
    );
    assert!(answer.verdicts().is_empty(), "{:?}", answer.verdicts());
    answer.apply(&mut state, &mut Pool::default());
    assert_eq!(state.scene().present(), ["Ines", "the guest"]);
}

#[test]
fn a_time_of_day_outside_the_five_words_keeps_the_old_one() {
    let mut state = on_deck();
    let text = json!({ "scene": { "place": "", "time": "dusk", "details": ["fog"] } });
    let answer = read_in(
        &text,
        Run::Director,
        Dial::Balanced,
        ROOMY,
        &state,
        &Pool::default(),
    );
    assert_eq!(named_by(&answer, "mended"), ["scene.time"]);
    answer.apply(&mut state, &mut Pool::default());
    assert_eq!(
        (state.scene().place(), state.scene().time_of_day()),
        ("deck", "night")
    );
    assert_eq!(state.scene().present(), ["Ines"]);
    assert_eq!(state.scene().details(), ["fog"]);
}

#[test]
fn a_change_of_scene_on_a_node_is_left_out_at_gentle_and_the_node_stays() {
    let follow_up = written(json!({ "name": "after", "effects": { "scene_change": true } }));
    let marked = written(
        json!({ "name": "storm", "effects": { "scene_change": true }, "follow_ups": [ follow_up ] }),
    );
    let text = json!({ "nodes": [ marked ] });
    let answer = read_in(
        &text,
        Run::Director,
        Dial::Gentle,
        ROOMY,
        &chat(),
        &Pool::default(),
    );
    assert_eq!(names(&answer), ["storm"]);
    assert!(named_by(&answer, "mended").contains(&"nodes.0"));
    let node = &answer.nodes[0];
    assert!(!node.effects().scene_change && !node.follow_ups()[0].effects().scene_change);
    let bold = read_in(
        &text,
        Run::Director,
        Dial::Bold,
        ROOMY,
        &chat(),
        &Pool::default(),
    );
    assert!(bold.nodes[0].effects().scene_change);
}

#[test]
fn nodes_over_the_number_are_dropped_and_follow_ups_not_counted() {
    let numbers = Numbers {
        unchanged: 1,
        changed: 2,
    };
    let chain = written(json!({ "name": "first", "follow_ups": [ node("then"), node("later") ] }));
    let text = json!({ "nodes": [ chain, node("second"), node("third") ] });
    let answer = read_in(
        &text,
        Run::Director,
        Dial::Balanced,
        numbers,
        &chat(),
        &Pool::default(),
    );
    assert_eq!(names(&answer), ["first"]);
    let over = [
        dropped("nodes.1", Left::OverCount),
        dropped("nodes.2", Left::OverCount),
    ];
    assert_eq!(answer.verdicts(), over);
    // The setup run takes the number for a changed scene.
    let setup = read_in(
        &text,
        Run::Setup,
        Dial::Balanced,
        numbers,
        &chat(),
        &Pool::default(),
    );
    assert_eq!(names(&setup), ["first", "second"]);
}

#[test]
fn a_drop_naming_an_unknown_node_is_refused() {
    let (state, pool) = scene_and_chat();
    let text = json!({ "drop": [ "ghost", "letter" ] });
    let mut pool_after = pool.clone();
    let answer = read_in(&text, Run::Director, Dial::Balanced, ROOMY, &state, &pool);
    assert_eq!(named_by(&answer, "refused"), ["drop.0"]);
    answer.apply(&mut state.clone(), &mut pool_after);
    assert_eq!(pool_names(&pool_after), ["quay"]);
}

#[test]
fn a_drop_naming_a_node_twice_drops_it_once_and_counts_it_once() {
    let (state, pool) = scene_and_chat();
    let text = json!({ "drop": [ "letter", "letter", "quay" ] });
    let mut pool_after = pool.clone();
    let answer = read_in(&text, Run::Director, Dial::Balanced, ROOMY, &state, &pool);
    assert_eq!(answer.verdicts(), [dropped("drop.1", Left::Repeated)]);
    answer.apply(&mut state.clone(), &mut pool_after);
    assert_eq!(pool_names(&pool_after), Vec::<&str>::new());
}

#[test]
fn drop_takes_at_most_two_on_an_unchanged_scene_and_any_on_a_changed_one() {
    let mut pool = Pool::default();
    for name in ["a", "b", "c"] {
        pool.enter(named(name, json!({})));
    }
    let state = chat();
    let text = |changed: bool| json!({ "scene_changed": changed, "drop": [ "a", "b", "c" ] });
    let unchanged = read_in(
        &text(false),
        Run::Director,
        Dial::Balanced,
        ROOMY,
        &state,
        &pool,
    );
    assert_eq!(unchanged.drop, ["a", "b"]);
    assert_eq!(unchanged.verdicts(), [dropped("drop.2", Left::OverDrop)]);
    let changed = read_in(
        &text(true),
        Run::Director,
        Dial::Balanced,
        ROOMY,
        &state,
        &pool,
    );
    assert_eq!(changed.drop, ["a", "b", "c"]);
}

#[test]
fn a_reported_change_of_scene_ends_the_old_scene_then_takes_the_larger_number() {
    let (mut state, mut pool) = scene_and_chat();
    let numbers = Numbers {
        unchanged: 1,
        changed: 2,
    };
    let text = json!({
        "scene_changed": true,
        "scene": { "place": "the harbour office", "time": "morning" },
        "nodes": [ node("quay"), node("clerk"), node("stamp") ],
    });
    let answer = read_in(&text, Run::Director, Dial::Bold, numbers, &state, &pool);
    assert_eq!(answer.verdicts(), [dropped("nodes.2", Left::OverCount)]);
    answer.apply(&mut state, &mut pool);
    // The old "quay" and its lasting text left first, so the new one keeps its name.
    assert_eq!(pool_names(&pool), ["letter", "quay", "clerk"]);
    assert!(pool.texts().is_empty());
    assert_eq!(state.scene().place(), "the harbour office");
}

#[test]
fn after_a_nodes_mark_scene_changed_is_not_read_and_nothing_more_leaves() {
    let (mut state, mut pool) = scene_and_chat();
    state.await_scene();
    let numbers = Numbers {
        unchanged: 0,
        changed: 1,
    };
    let text = json!({
        "scene_changed": true,
        "scene": { "place": "the cliff path", "time": "night" },
        "drop": [ "letter", "quay" ],
        "nodes": [ node("wind") ],
    });
    let answer = read_in(&text, Run::Director, Dial::Bold, numbers, &state, &pool);
    assert_eq!(
        answer.verdicts(),
        [dropped("scene_changed", Left::NotAsked)]
    );
    answer.apply(&mut state, &mut pool);
    assert_eq!(pool_names(&pool), ["wind"]);
    assert!(!state.scene_awaits() && pool.texts().len() == 1);
}

#[test]
fn a_setup_answer_with_scene_changed_true_is_read_without_it() {
    let text = json!({ "goal": "Find the key.", "scene_changed": true, "nodes": [ node("a"), node("b") ] });
    let numbers = Numbers {
        unchanged: 1,
        changed: 2,
    };
    let answer = read_in(
        &text,
        Run::Setup,
        Dial::Balanced,
        numbers,
        &chat(),
        &Pool::default(),
    );
    assert_eq!(
        answer.verdicts(),
        [dropped("scene_changed", Left::NotAsked)]
    );
    assert!(!answer.scene_changed);
    assert_eq!(names(&answer), ["a", "b"]);
}

#[test]
fn a_setup_answers_values_are_taken_from_0() {
    let (mut state, mut pool) = (chat(), Pool::default());
    // The setup run's state is the chat's start: every value at 0.
    assert_eq!(state.characters["3"].toward[Toward::Trust as usize], 0.0);
    let text = json!({ "values": [ { "path": "character.3.user.trust", "change": 0.1 } ] });
    let answer = read_in(&text, Run::Setup, Dial::Balanced, ROOMY, &state, &pool);
    assert_eq!(answer.verdicts(), []);
    let applied = answer.apply(&mut state, &mut pool);
    assert_eq!(applied.changes.len(), 1);
    play_turn(
        &mut state,
        &mut pool,
        Dial::Balanced,
        &mut Dice::seeded(1),
        &applied.changes,
        true,
    );
    assert_eq!(state.characters["3"].toward[Toward::Trust as usize], 0.1);
}

#[test]
fn a_part_of_the_wrong_type_or_unknown_is_refused_and_the_rest_read() {
    let answer = director(&json!({
        "values": "much",
        "line": 3,
        "lines": [ "old form" ],
        "nodes": [ node("knock") ],
    }));
    assert_eq!(names(&answer), ["knock"]);
    assert_eq!(answer.line(), None);
    assert_eq!(named_by(&answer, "refused"), ["values", "line", "lines"]);
}

#[test]
fn an_empty_line_is_none() {
    assert_eq!(director(&json!({ "line": "  " })).line(), None);
}

#[test]
fn a_line_with_a_quotation_mark_is_dropped_an_apostrophe_kept() {
    let typographic = director(&json!({ "line": "She thinks \u{201c}never again\u{201d}." }));
    assert_eq!(typographic.line(), None);
    assert_eq!(typographic.verdicts(), [dropped("line", Left::Quoted)]);
    let apostrophes = "She's more shaken than she lets on; he\u{2019}s wary.";
    assert_eq!(
        director(&json!({ "line": apostrophes })).line(),
        Some(apostrophes)
    );
}

#[test]
fn a_line_over_160_characters_is_cut_at_a_word() {
    let kept = "word ".repeat(32).trim_end().to_string();
    assert_eq!(kept.chars().count(), 159);
    let over = format!("{kept} a");
    assert_eq!(over.chars().count(), 161);
    let answer = director(&json!({ "line": over }));
    assert_eq!(answer.line(), Some(kept.as_str()));
    assert_eq!(answer.verdicts(), [cut("line")]);
}

#[test]
fn a_line_with_a_quotation_mark_past_160_characters_is_dropped() {
    let over = format!("{} \"no\"", "word ".repeat(32).trim_end());
    assert!(over.find('"').is_some_and(|at| at >= LINE_CHARS));
    let answer = director(&json!({ "line": over }));
    assert_eq!(answer.line(), None);
    assert_eq!(answer.verdicts(), [dropped("line", Left::Quoted)]);
}

#[test]
fn a_lines_inner_line_breaks_become_spaces() {
    let answer = director(&json!({ "line": "She is shaken.\n\n  He is\r\nnot." }));
    assert_eq!(answer.line(), Some("She is shaken. He is not."));
    assert_eq!(answer.verdicts(), []);
}

/// The line applied on the turn after 10 where a line was last shown on
/// `shown`.
fn line_after(shown: u64) -> Option<String> {
    let mut state = chat();
    state.turn = shown;
    state.line_shown();
    state.turn = 10;
    let answer = read_in(
        &json!({ "line": "He does not trust this offer." }),
        Run::Director,
        Dial::Balanced,
        ROOMY,
        &state,
        &Pool::default(),
    );
    answer.apply(&mut state, &mut Pool::default()).line
}

#[test]
fn a_line_is_dropped_where_one_was_shown_on_either_of_the_two_turns_before() {
    // The turn played is 11: lines shown on 10 and 9 drop it, on 8 not.
    assert_eq!(line_after(10), None);
    assert_eq!(line_after(9), None);
    assert_eq!(
        line_after(8).as_deref(),
        Some("He does not trust this offer.")
    );
}
