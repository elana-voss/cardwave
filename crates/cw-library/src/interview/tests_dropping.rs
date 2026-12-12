//! The greetings that still act for the user after the one repair: dropped, the clean
//! ones kept in order, and where none is clean, the one extra call on the opening
//! greeting ("writer opening"); on scripted models, asserted on what is stored, the log
//! line's fields on what `kept_greetings` returns.
//! Every repair here answers the card it was given, so what acted still acts.

use cw_core::Code;
use serde_json::{Value, json};

use super::tests::*;
use super::tests_writer::*;
use super::writer::*;
use super::*;

const OPENING: &str = "writer opening";
const MENDED: &str = "She sets the cup down.";

/// A card whose opening greeting is `first` and whose alternates are `alternates`.
fn card(first: &str, alternates: &[&str]) -> Fields {
    Fields {
        first_mes: first.to_string(),
        alternate_greetings: alternates.iter().map(|text| text.to_string()).collect(),
        ..good()
    }
}

/// The script of `card`, its repair answering the card unchanged, then `extra`, the
/// extra call's answers.
fn repaired_unchanged(card: &Fields, extra: &[Value]) -> Script {
    let script = card_script(card).then("writer rewrite", serde_json::to_value(card).unwrap());
    (extra.iter()).fold(script, |script, answer| {
        script.then(OPENING, answer.clone())
    })
}

fn mended() -> Value {
    json!({"first_mes": MENDED})
}

/// The stored greetings and the writer's calls of `script`.
async fn stored(script: Script) -> (Vec<String>, Vec<String>) {
    let (script, got) = written_with(script).await;
    (got.unwrap().card.greetings, writers_calls(&script))
}

const FOUR_CALLS: [&str; 4] = ["writer plan", "writer card", "writer rewrite", OPENING];

#[tokio::test]
async fn acting_alternates_are_dropped_and_the_rest_kept_in_order() {
    let acting = card(
        "She looks up.",
        &["a.", "{{user}} nods.", "c.", "{{user}} sits."],
    );
    let (greetings, calls) = stored(repaired_unchanged(&acting, &[])).await;
    assert_eq!(greetings, ["She looks up.", "a.", "c."]);
    assert_eq!(calls, THREE_CALLS);
}

#[tokio::test]
async fn a_passive_greeting_about_the_user_is_kept_after_the_repair() {
    let passive = "{{user}} was expected at the gate.";
    let acting = card("She looks up.", &[passive, "{{user}} nods.", "c."]);
    let (greetings, _) = stored(repaired_unchanged(&acting, &[])).await;
    assert_eq!(greetings, ["She looks up.", passive, "c."]);
}

#[tokio::test]
async fn an_acting_opening_greeting_gives_way_to_the_first_clean_alternate() {
    let acting = card("You nod.", &["a.", "b.", "c.", "d."]);
    let (greetings, calls) = stored(repaired_unchanged(&acting, &[])).await;
    assert_eq!(greetings, ["a.", "b.", "c.", "d."]);
    assert_eq!(calls, THREE_CALLS);
}

#[tokio::test]
async fn an_acting_opening_and_two_acting_alternates_leave_the_two_clean_in_order() {
    let acting = card(
        "You nod.",
        &["{{user}} nods.", "b.", "{{user}} sits.", "d."],
    );
    let (greetings, calls) = stored(repaired_unchanged(&acting, &[])).await;
    assert_eq!(greetings, ["b.", "d."]);
    assert_eq!(calls, THREE_CALLS);
}

fn all_acting() -> Fields {
    card(
        "You nod.",
        &[
            "{{user}} nods.",
            "{{user}} sits.",
            "{{user}} waves.",
            "{{user}} smiles.",
        ],
    )
}

#[tokio::test]
async fn no_clean_greeting_gets_one_extra_call_on_the_opening_greeting_alone() {
    let answer = json!({"first_mes": MENDED, "description": "changed", "name": "Other"});
    let script = repaired_unchanged(&all_acting(), &[answer]);
    let (script, got) = written_with(script).await;
    let made = got.unwrap().card;
    assert_eq!(made.greetings, [MENDED]);
    assert_eq!(writers_calls(&script), FOUR_CALLS);
    let before = all_acting();
    assert_eq!(
        (made.name, made.description, made.personality, made.scenario),
        (
            before.name,
            before.description,
            before.personality,
            before.scenario
        )
    );
    assert_eq!(
        (made.example_dialogue, made.creator_notes),
        (before.mes_example, before.creator_notes)
    );
    let sent = &script.sent(OPENING)[0];
    let fault = "Its sentence acting for {{user}}: \"You nod.\"";
    assert!(sent.contains(fault), "{sent}");
    assert!(sent.contains(texts::FIRST_MES_RULE), "{sent}");
    assert!(!sent.contains("{{user}} waves."), "{sent}");
    let asked = script.asked.lock().unwrap();
    let systems = script.systems.lock().unwrap();
    let system_of = |role: &str| {
        let at = asked.iter().position(|(who, _)| who == role).unwrap();
        systems[at].clone()
    };
    assert_eq!(
        system_of(OPENING),
        system_of("writer card").replacen(texts::WRITER_CARD, texts::OPENING_REWRITE, 1)
    );
}

#[tokio::test]
async fn the_extra_answer_is_taken_after_its_heading_is_cut() {
    let headed = json!({"first_mes": format!("<START>\n{{{{char}}}}: {MENDED}")});
    let (greetings, _) = stored(repaired_unchanged(&all_acting(), &[headed])).await;
    assert_eq!(greetings, [MENDED]);
}

/// The check's first-message size, 1,200 characters, holds for the extra answer too.
#[tokio::test]
async fn an_extra_answer_of_1150_characters_is_taken() {
    let answer = format!("{}.", "w".repeat(1149));
    let script = repaired_unchanged(&all_acting(), &[json!({ "first_mes": answer })]);
    let (greetings, _) = stored(script).await;
    assert_eq!(greetings, [answer]);
}

#[tokio::test]
async fn a_refused_extra_answer_keeps_the_opening_greeting_as_it_stood() {
    let oversized = format!("{}.", "w".repeat(1200));
    for answer in [
        "{{user}} nods.",
        " ",
        "You nod.",
        "{{char}}: You nod.",
        "I'm sorry, I can't write that.",
        oversized.as_str(),
    ] {
        let script = repaired_unchanged(&all_acting(), &[json!({ "first_mes": answer })]);
        let (greetings, calls) = stored(script).await;
        assert_eq!(greetings, ["You nod."], "{answer}");
        assert_eq!(calls, FOUR_CALLS);
    }
}

#[tokio::test]
async fn a_blank_greeting_is_never_clean() {
    let blank_left = card(
        "You nod.",
        &["{{user}} nods.", " ", "{{user}} sits.", "{{user}} waves."],
    );
    let (greetings, calls) = stored(repaired_unchanged(&blank_left, &[mended()])).await;
    assert_eq!(greetings, [MENDED]);
    assert_eq!(calls, FOUR_CALLS);

    let mut blank_opening = all_acting();
    blank_opening.first_mes = String::new();
    let (script, got) = written_with(repaired_unchanged(&blank_opening, &[])).await;
    assert_eq!(writers_calls(&script), FOUR_CALLS);
    assert!(script.sent(OPENING)[0].contains("blank"));
    assert_eq!(got.unwrap().card.greetings, ["{{user}} nods."]);
}

#[tokio::test]
async fn a_card_with_a_clean_greeting_gets_no_extra_call() {
    let other_fault = Fields {
        mes_example: "<START>\n{{char}}: One.\n".repeat(6),
        ..good()
    };
    let (greetings, calls) = stored(repaired_unchanged(&other_fault, &[mended()])).await;
    assert_eq!(greetings, [CLEAN, "a.", "b.", "c.", "d."]);
    assert_eq!(calls, THREE_CALLS);
    let (greetings, calls) = stored(card_script(&good())).await;
    assert_eq!(greetings, [CLEAN, "a.", "b.", "c.", "d."]);
    assert_eq!(calls, ["writer plan", "writer card"]);
}

#[tokio::test]
async fn a_games_card_drops_as_any_and_its_lone_acting_opening_gets_the_extra_call() {
    let lone = Fields {
        first_mes: "You nod.".to_string(),
        alternate_greetings: Vec::new(),
        ..small_game()
    };
    let (script, got) = written_as_game(repaired_unchanged(&lone, &[mended()])).await;
    assert_eq!(got.unwrap().card.greetings, [MENDED]);
    assert_eq!(writers_calls(&script), FOUR_CALLS);

    let two = Fields {
        alternate_greetings: vec!["{{user}} nods.".to_string(), "b.".to_string()],
        ..small_game()
    };
    let (script, got) = written_as_game(repaired_unchanged(&two, &[])).await;
    assert_eq!(got.unwrap().card.greetings, [CLEAN, "b."]);
    assert_eq!(writers_calls(&script), THREE_CALLS);
}

#[tokio::test]
async fn a_failed_extra_call_keeps_the_opening_greeting_and_the_writing_goes_on() {
    for code in [Code::ModelDeclined, Code::ModelAnswer, Code::RequestFailed] {
        let script = repaired_unchanged(&all_acting(), &[]).failing(OPENING, code);
        let (greetings, calls) = stored(script).await;
        assert_eq!(greetings, ["You nod."], "{code:?}");
        assert_eq!(calls, FOUR_CALLS);
    }
    for unreadable in [json!("no greeting"), json!({"name": "Mara"})] {
        let script = repaired_unchanged(&all_acting(), &[unreadable]);
        let (greetings, _) = stored(script).await;
        assert_eq!(greetings, ["You nod."]);
    }
}

#[tokio::test]
async fn a_failed_repair_leaves_acting_greetings_to_the_drop() {
    let acting = card("You nod.", &["a.", "{{user}} nods.", "c.", "d."]);
    let script = card_script(&acting).failing("writer rewrite", Code::RequestFailed);
    let (greetings, calls) = stored(script).await;
    assert_eq!(greetings, ["a.", "c.", "d."]);
    assert_eq!(calls, THREE_CALLS);

    let script = (card_script(&all_acting()).failing("writer rewrite", Code::RequestFailed))
        .then(OPENING, mended());
    let (greetings, calls) = stored(script).await;
    assert_eq!(greetings, [MENDED]);
    assert_eq!(calls, FOUR_CALLS);
}

fn choices() -> gender::Choices {
    gender::Choices {
        character_gender: "woman".to_string(),
        treat_user: "anyone".to_string(),
        character_words: String::new(),
        cast_genders: Vec::new(),
        draw: None,
        cast_draw: None,
    }
}

/// The log line's fields come from [`kept_greetings`]: a test capturing the log itself
/// fails in the parallel run, since tracing-core takes one scoped subscriber for the
/// only one, and another test's thread first reaching a log line caches it as unwanted.
#[tokio::test]
async fn one_log_line_names_the_dropped_places_and_the_extra_answer_without_card_text() {
    let secret = card(
        "You fold the secret letter.",
        &["{{user}} hums the secret tune."],
    );
    let script = Script::default().then(
        OPENING,
        json!({"first_mes": "She hides the secret letter."}),
    );
    let (kept, dropping) = kept_greetings(&script, secret, &choices()).await;
    assert_eq!(kept.first_mes, "She hides the secret letter.");
    let dropping = dropping.unwrap();
    assert_eq!(dropping.dropped, ["opening", "greeting 1"]);
    assert_eq!(dropping.extra, Extra::Taken);
    assert!(!format!("{dropping:?}").contains("secret"), "{dropping:?}");
}

/// A failed or refused extra call leaves the opening greeting standing: the log names
/// only the alternates the stored card lost.
#[tokio::test]
async fn the_log_line_never_names_an_opening_greeting_that_stands() {
    let acting = card("You nod.", &["{{user}} nods.", " "]);
    let refused = Script::default().then(OPENING, json!({"first_mes": "{{user}} sits."}));
    let failed = Script::default().failing(OPENING, Code::RequestFailed);
    for (script, extra) in [(refused, Extra::Refused), (failed, Extra::Failed)] {
        let (kept, dropping) = kept_greetings(&script, acting.clone(), &choices()).await;
        assert_eq!(kept.first_mes, "You nod.");
        let dropping = dropping.unwrap();
        assert_eq!(dropping.dropped, ["greeting 1"], "{extra:?}");
        assert_eq!(dropping.extra, extra);
    }
}
