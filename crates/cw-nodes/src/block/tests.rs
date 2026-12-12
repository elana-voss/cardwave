use serde_json::json;

use super::*;
use crate::lists::{flag, log};
use crate::node::testing::{chat, written};
use crate::state::{Emotion, Toward};
use crate::{Node, Scene, Target, Value};

/// A token per character, so a test can size the window exactly.
fn chars(text: &str) -> usize {
    text.chars().count()
}

const LINE: Option<&str> = Some("She is more shaken than she shows.");

/// A chat on turn 30 with a scene, a goal, values, an event and a flag; the
/// pool holds four lasting texts fired on turns 22, 25, 28 and 29 and, by
/// `now`, the texts fired on this one.
fn story(now: &[(&str, &str)]) -> (State, Pool) {
    let mut state = chat();
    state.set_scene(Scene::new(
        "the kitchen",
        Some(crate::TimeOfDay::Evening),
        vec!["Mara".into(), "Ines".into()],
        vec!["rain on the window".into()],
    ));
    state.set_goal("Find out who sent the letter.");
    state.set("3", Target::Emotion(Emotion::Joy), 0.9);
    state.set("3", Target::Toward(Toward::Trust), 0.9);
    flag(&mut state.flags, "chat_flag", Value::YesNo(true));
    log(&mut state.events, "The letter came.", 29, 1.0);
    let mut pool = Pool::default();
    let earlier = [
        ("smoke", "Smoke hangs in the hall.", 22),
        ("rain", "Rain drums on the roof.", 25),
        ("cat", "The cat watches the door.", 28),
        ("clock", "The clock has stopped.", 29),
    ];
    let fired = earlier
        .into_iter()
        .chain(now.iter().map(|(name, text)| (*name, *text, 30)));
    for (name, text, turn) in fired {
        let node = written(json!({ "name": name, "text": text, "lasting": 3, "wait": 0 }));
        let node = Node::read(&node, &state).unwrap();
        pool.enter(node);
        state.turn = turn;
        pool.fired(name, &state);
    }
    state.turn = 30;
    (state, pool)
}

const KNOCK: [(&str, &str); 1] = [("knock", "Someone knocks at the door.")];

const WHOLE: &str = "[Story director]
Scene: the kitchen, evening. Present: Mara, Ines.
This happens now, unasked. Make it part of this reply; do not skip it or put it off:
- Someone knocks at the door.
Still true from the last turns:
- The clock has stopped.
- The cat watches the door.
- Rain drums on the roof.
Undertone: She is more shaken than she shows.";

#[test]
fn the_block_has_spec_8s_words_at_most_three_lasting_texts_and_nothing_else() {
    let (mut state, pool) = story(&KNOCK);
    assert_eq!(block(&mut state, &pool, LINE, true, 100_000, &chars), WHOLE);
}

#[test]
fn two_happenings_take_the_heading_for_both() {
    let (mut state, pool) = story(&[KNOCK[0], ("phone", "The phone rings.")]);
    let written = block(&mut state, &pool, None, false, 100_000, &chars);
    assert!(written.starts_with(
        "[Story director]
Both happen now, unasked. Make both part of this reply; do not skip them or put them off:
- Someone knocks at the door.
- The phone rings.
Still true"
    ));
}

#[test]
fn empty_parts_are_left_out_and_the_scene_line_stands_only_on_a_directors_turn() {
    let (mut state, pool) = story(&[]);
    let written = block(&mut state, &pool, None, false, 100_000, &chars);
    assert_eq!(
        written,
        "[Story director]
Still true from the last turns:
- The clock has stopped.
- The cat watches the door.
- Rain drums on the roof."
    );
}

#[test]
fn a_quiet_turn_has_no_block_even_on_a_directors_turn() {
    let (mut state, _) = story(&[]);
    assert_eq!(
        block(&mut state, &Pool::default(), None, true, 100_000, &chars),
        ""
    );
}

/// Shrinking the window a token at a time, the lines leave in the cap's
/// order: the lasting texts from the oldest (their heading with the last),
/// the undertone, the scene line; what fires now stays.
#[test]
fn over_the_cap_lasting_texts_leave_from_the_oldest_then_the_undertone_then_the_scene() {
    let (mut state, pool) = story(&KNOCK);
    let mut left: Vec<String> = Vec::new();
    let mut smallest = String::new();
    for size in (0..=chars(WHOLE)).rev() {
        smallest = block(&mut state, &pool, LINE, true, BLOCK_SHARE * size, &chars);
        for line in WHOLE.lines() {
            if !smallest.lines().any(|kept| kept == line) && !left.iter().any(|gone| gone == line) {
                left.push(line.to_string());
            }
        }
    }
    let whole: Vec<&str> = WHOLE.lines().collect();
    assert_eq!(left, [7, 6, 4, 5, 8, 1].map(|at| whole[at]));
    assert_eq!(
        smallest,
        whole[..4]
            .join("\n")
            .replace(&format!("{}\n", whole[1]), "")
    );
}

#[test]
fn the_line_counts_as_shown_only_where_the_undertone_stays() {
    let (mut state, pool) = story(&KNOCK);
    block(&mut state, &pool, LINE, true, 0, &chars);
    assert_eq!(state.line_turn(), None);
    block(&mut state, &pool, LINE, true, 100_000, &chars);
    assert_eq!(state.line_turn(), Some(30));
}
