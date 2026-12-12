//! The private list and the writer, on scripted models and through the pretend model.

use cw_ccv4::creation::{Private, PrivateRow};
use cw_core::Code;
use cw_provider::{Provider, client, form, pretend};
use serde_json::{Value, json};

use super::gender::{self, Choices};
use super::private::sensitive_lines;
use super::readback::{Line, Verdict, corrected};
use super::shown::Text;
use super::tests::*;
use super::writer::*;
use super::*;

fn row(topic: &str, answer: &str, never: bool) -> PrivateRow {
    PrivateRow {
        topic: topic.to_string(),
        answer: answer.to_string(),
        never,
    }
}

#[test]
fn the_private_list_becomes_the_writers_lines_and_at_most_three_nevers() {
    let private = Private {
        open: true,
        rows: vec![
            row("romance", "yes", false),
            row("sex", "fantasy only", false),
            row("violence", "maybe", false),
            row("a", "no", true),
            row("b", "no", false),
            row("c", "no", true),
            row("d", "no", true),
            row("e", "no", true),
        ],
        free: " mine ".to_string(),
    };

    let (lines, nevers) = sensitive_lines(&private);

    assert_eq!(
        lines,
        [
            "romance: welcome",
            "sex: in the story only",
            "violence: only when the user leads",
            "keeps away from: b, e",
            "the user's own line:  mine ",
        ]
    );
    assert_eq!(nevers, ["a", "c", "d"]);
}

#[test]
fn an_empty_private_list_says_nothing() {
    let (lines, nevers) = sensitive_lines(&Private {
        free: "  ".to_string(),
        ..Private::default()
    });
    assert!(lines.is_empty() && nevers.is_empty());
}

/// A first message that passes every check: K1-K6 (242) included.
pub(super) const CLEAN: &str = "Rain drums on the tin roof of the stall. Mara wipes a chipped cup and sets it upside down.\n\"Late again,\" she says. \"Sit down, the kettle is nearly done.\"\nSteam curls from the spout while a radio hums behind the curtain.";

pub(super) fn good() -> Fields {
    Fields {
        name: "Mara".to_string(),
        description: format!("{{{{user}}}} {}", "d".repeat(991)),
        personality: "p".repeat(800),
        scenario: format!("{{{{user}}}} {}", "s".repeat(791)),
        first_mes: CLEAN.to_string(),
        mes_example: "<START>\n{{char}}: One.\n<START>\n{{char}}: Two.\n<START>\n{{char}}: No."
            .to_string(),
        alternate_greetings: ["a.", "b.", "c.", "d."].map(String::from).to_vec(),
        creator_notes: String::new(),
    }
}

/// A game's card as small as a game may be: 200 tokens in the three hidden fields, none
/// blank, its description at the 600-character floor every kind keeps.
pub(super) fn small_game() -> Fields {
    Fields {
        description: "d".repeat(600),
        personality: "p".repeat(100),
        scenario: "s".repeat(100),
        ..good()
    }
}

fn made_choices(interview: &Interview) -> Choices {
    gender::choices(interview)
}

pub(super) fn plan() -> Value {
    json!({
        "mode": "Companion",
        "nevers": ["a", "from the plan"],
        "persona_lines": (0..10).map(|n| format!("fact {n}")).collect::<Vec<String>>(),
    })
}

async fn answered(script: &Script) -> Interview {
    finish(script, Interview::new(Style::Tree), &["Not sure"]).await
}

fn lines() -> Vec<Line> {
    let line = |sentence: &str, words: &str, gap| Line {
        sentence: sentence.to_string(),
        words: words.to_string(),
        gap,
    };
    vec![
        line("kept one", "said one", false),
        line("old", "said two", true),
        line("removed one", "said three", false),
    ]
}

fn private() -> Private {
    Private {
        open: true,
        rows: vec![row("a", "no", true), row("romance", "yes", false)],
        free: String::new(),
    }
}

#[tokio::test]
async fn a_name_left_unfilled_takes_the_plans_with_no_further_call_else_the_card_keeps_its_own() {
    let unnamed = Fields {
        name: "Placeholder".to_string(),
        ..good()
    };
    let card = serde_json::to_value(&unnamed).unwrap();
    for (plan_name, wanted) in [("Orin Vale", "Orin Vale"), ("placeholder ", "Placeholder")] {
        let mut told = plan();
        told["name"] = json!(plan_name);
        let script = Script::default()
            .then("writer plan", told)
            .then("writer card", card.clone());
        let (script, got) = written_with(script).await;
        let written = got.unwrap();
        assert_eq!(written.card.name, wanted);
        assert_eq!(written.card.title, wanted);
        assert_eq!(writers_calls(&script), ["writer plan", "writer card"]);
    }
}

#[tokio::test]
async fn the_read_backs_choices_and_the_list_reach_the_writer_and_the_card() {
    let script = Script::default()
        .then("writer plan", plan())
        .then("writer card", serde_json::to_value(good()).unwrap());
    let interview = answered(&script).await;
    let needs = corrected(
        &lines(),
        &[
            Verdict::Keep,
            Verdict::Change("my own".to_string()),
            Verdict::Remove,
        ],
    );
    let private = private();
    let making = Making {
        interview: &interview,
        needs: &needs,
        private: &private,
        model: "a-model",
    };

    let written = write_card(&script, &making).await.unwrap();

    let profile: Value = serde_json::from_str(&script.sent("writer plan")[0]).unwrap();
    assert_eq!(
        profile["needs"],
        json!([
            {"sentence": "kept one", "words": "said one", "gap": false},
            {"sentence": "my own", "words": "said two", "gap": true},
        ])
    );
    assert_eq!(profile["kinds"], json!(interview.kinds));
    assert_eq!(profile["nevers_from_list"], json!(["a"]));
    assert_eq!(profile["sensitive_lines"], json!(["romance: welcome"]));
    assert_eq!(profile["question_log"][0]["slot"], "wanted");
    assert_eq!(profile["relation"], json!(LONG));
    assert_eq!(profile["treat_user"], "anyone");
    assert_eq!(
        profile["character_gender"],
        made_choices(&interview).character_gender
    );
    let settled = settle_plan(plan(), &interview.kinds, &made_choices(&interview));
    assert_eq!(
        script.sent("writer card")[0],
        format!(
            "Plan:\n{}\nSensitive list as written: [\"romance: welcome\"]\n{}",
            dumps(&settled),
            texts::FIRST_MES_RULE
        )
    );

    let card = &written.card;
    assert_eq!((card.title.as_str(), card.name.as_str()), ("Mara", "Mara"));
    assert_eq!(card.greetings, [CLEAN, "a.", "b.", "c.", "d."]);
    assert_eq!(card.example_dialogue, good().mes_example);
    assert_eq!(written.persona.len(), 8);

    let made = card.creation.as_ref().unwrap();
    assert_eq!(made.needs, needs);
    assert_eq!(made.mode, "Companion");
    assert_eq!(made.nevers, ["a", "from the plan"]);
    assert_eq!(made.persona_facts.len(), 10);
    assert_eq!(made.style, "tree");
    assert_eq!(made.model, "a-model");
    assert_eq!(made.private, private);
    assert_eq!(made.relation, LONG);
    assert_eq!(made.moments, Vec::<String>::new());
    assert_eq!(made.question_log.len(), interview.log.len());
    assert_eq!(made.plan, settled);
    let choices = made_choices(&interview);
    assert_eq!(made.character_gender, choices.character_gender);
    assert_eq!(made.treat_user, choices.treat_user);
    assert_eq!(made.character_words, choices.character_words);
    assert_eq!(made.cast_genders, choices.cast_genders);
    assert_eq!(made.draw, choices.draw);
    assert_eq!(made.cast_draw, choices.cast_draw);
}

#[tokio::test]
async fn a_removed_lines_words_are_cut_from_what_the_writer_reads_and_stay_in_the_saved_log() {
    let script = Script::default()
        .then("writer plan", plan())
        .then("writer card", serde_json::to_value(good()).unwrap());
    let mut interview = answered(&script).await;
    let whole = "The Sea\u{2019}s Noise; I know the old pier; no";
    interview.log[0].answer = Some(whole.to_string());
    let relation = interview
        .log
        .iter()
        .position(|entry| entry.slot == "relation");
    let relation = relation.unwrap();
    interview.log[relation].answer = Some("Quiet Mornings.".to_string());
    let mut why = interview.log[0].clone();
    why.question = Text::of("You said: \"quiet mornings\". Why does that matter?");
    why.answer = Some("a walk".to_string());
    why.slot = "why".to_string();
    interview.log.push(why);
    let kinds = interview.log.iter().position(|entry| entry.slot == "kinds");
    let kinds = kinds.unwrap();
    let kind = interview.log[kinds].answer.clone().unwrap();
    let line = |sentence: &str, words: &str| Line {
        sentence: sentence.to_string(),
        words: words.to_string(),
        gap: false,
    };
    let lines = [
        line("kept", "the old pier"),
        line(
            "gone",
            &format!("\"quiet mornings\" · the sea's noise; no; {kind}"),
        ),
    ];
    let needs = corrected(&lines, &[Verdict::Keep, Verdict::Remove]);
    let private = Private::default();
    let making = Making {
        interview: &interview,
        needs: &needs,
        private: &private,
        model: "m",
    };

    let written = write_card(&script, &making).await.unwrap();

    let sent = &script.sent("writer plan")[0];
    let lower = sent.to_lowercase();
    assert!(
        !lower.contains("quiet mornings") && !lower.contains("noise"),
        "{sent}"
    );
    let profile: Value = serde_json::from_str(sent).unwrap();
    assert_eq!(
        profile["needs"],
        json!([{"sentence": "kept", "words": "the old pier", "gap": false}])
    );
    // A word is cut whole: "no" goes, "know" stays.
    assert_eq!(profile["question_log"][0]["answer"], "I know the old pier");
    let told = &profile["question_log"][relation];
    assert_eq!(
        (&told["answer"], &told["skipped"]),
        (&Value::Null, &json!(true))
    );
    assert_eq!(profile["relation"], Value::Null);
    let told = &profile["question_log"][interview.log.len() - 1];
    assert_eq!(told["question"], "You said: \"\". Why does that matter?");
    assert_eq!(told["answer"], "a walk");
    assert_eq!(profile["question_log"][kinds]["answer"], json!(kind));

    let saved = written.card.creation.unwrap();
    assert_eq!(saved.question_log[0].answer.as_deref(), Some(whole));
    assert_eq!(
        saved.question_log[relation].answer.as_deref(),
        Some("Quiet Mornings.")
    );
    assert!(!saved.question_log[relation].skipped);
    assert_eq!(saved.needs, needs);
}

pub(super) async fn written_with(script: Script) -> (Script, anyhow::Result<Written>) {
    let interview = answered(&script).await;
    written_after(script, interview).await
}

/// As `written_with`, of an interview whose first kind is "A game".
pub(super) async fn written_as_game(script: Script) -> (Script, anyhow::Result<Written>) {
    let interview = finish(&script, Interview::new(Style::Tree), &[texts::FRAMEWORK]).await;
    written_after(script, interview).await
}

async fn written_after(script: Script, interview: Interview) -> (Script, anyhow::Result<Written>) {
    let got = write_card(
        &script,
        &Making {
            interview: &interview,
            needs: &[],
            private: &Private::default(),
            model: "m",
        },
    )
    .await;
    (script, got)
}

/// The calls that wrote the card, without those of the interview before it.
pub(super) fn writers_calls(script: &Script) -> Vec<String> {
    let asked = script.asked.lock().unwrap();
    let roles = asked.iter().map(|(role, _)| role.clone());
    roles
        .filter(|role| role.starts_with("writer") || role.starts_with("gender check"))
        .collect()
}

fn nodding() -> Fields {
    Fields {
        first_mes: "You nod. \"Late again,\" she says. \"Sit down.\"".to_string(),
        ..good()
    }
}

/// The script of the plan and of `card`; a repair is added after it.
pub(super) fn card_script(card: &Fields) -> Script {
    Script::default()
        .then("writer plan", plan())
        .then("writer card", serde_json::to_value(card).unwrap())
}

pub(super) const THREE_CALLS: [&str; 3] = ["writer plan", "writer card", "writer rewrite"];

#[tokio::test]
async fn a_card_that_passes_gets_no_repair() {
    let (script, got) = written_with(card_script(&good())).await;
    got.unwrap();
    assert_eq!(writers_calls(&script), ["writer plan", "writer card"]);
}

#[tokio::test]
async fn a_small_game_card_gets_no_repair() {
    let (script, got) = written_as_game(card_script(&small_game())).await;
    let card = got.unwrap().card;
    assert_eq!(writers_calls(&script), ["writer plan", "writer card"]);
    assert_eq!(
        (card.description, card.personality, card.scenario),
        (
            small_game().description,
            small_game().personality,
            small_game().scenario
        )
    );
}

#[tokio::test]
async fn a_small_game_cards_failed_repair_names_only_its_other_fault_and_keeps_the_card() {
    let six = Fields {
        mes_example: "<START>\n{{char}}: One.\n".repeat(6),
        ..small_game()
    };
    let script = card_script(&six).failing("writer rewrite", Code::RequestFailed);
    let (script, got) = written_as_game(script).await;
    let card = got.unwrap().card;
    assert_eq!(
        (card.personality, card.scenario),
        (six.personality, six.scenario)
    );
    let sent = &script.sent("writer rewrite")[0];
    assert!(sent.contains("\"rule\": \"examples\""), "{sent}");
    assert!(!sent.contains("permanent size"), "{sent}");
    assert_eq!(sent.matches("\"rule\"").count(), 1, "{sent}");
}

#[tokio::test]
async fn examples_spoken_by_the_name_are_tidied_and_cost_no_repair() {
    let card = Fields {
        mes_example: "<START>\nMara: One.\n<START>\nMara: Two.\n<START>\nMara: Three.".to_string(),
        ..good()
    };
    let (script, got) = written_with(card_script(&card)).await;
    got.unwrap();
    assert_eq!(writers_calls(&script), ["writer plan", "writer card"]);
}

#[tokio::test]
async fn the_one_repair_takes_only_the_failing_fields_with_the_plan_and_card_as_context() {
    let fix = Fields {
        name: "Another".to_string(),
        first_mes: "She smiles.".to_string(),
        ..good()
    };
    let script =
        card_script(&nodding()).then("writer rewrite", serde_json::to_value(&fix).unwrap());

    let (script, got) = written_with(script).await;

    let card = got.unwrap().card;
    assert_eq!(card.name, "Mara");
    assert_eq!(card.greetings[0], "She smiles.");
    assert_eq!(writers_calls(&script), THREE_CALLS);
    // The repair sees the plan the card call saw: its voice and memory (CRAFT rules 1, 4, 5).
    let card_sent = &script.sent("writer card")[0];
    let plan_sent = card_sent.split("\nSensitive list").next().unwrap();
    assert!(plan_sent.starts_with("Plan:\n{"));
    assert_eq!(
        script.sent("writer rewrite")[0],
        format!(
            "{plan_sent}\nCard:\n{}\nFailing: [{{\"rule\": \"acts for user\", \"field\": \"first_mes\", \"why\": \"acts or speaks for {{{{user}}}}\", \"quote\": \"\\\"You nod.\\\"\"}}]\nReturn the whole card; change only the failing fields.\n{}",
            dumps(&nodding()),
            texts::FIRST_MES_RULE
        )
    );
}

#[tokio::test]
async fn the_repair_request_ends_with_the_greetings_rule_only_when_a_greeting_fails() {
    let script =
        card_script(&acting_third_greeting()).failing("writer rewrite", Code::RequestFailed);
    let (script, _) = written_with(script).await;
    let sent = &script.sent("writer rewrite")[0];
    assert!(sent.ends_with(texts::FIRST_MES_RULE), "{sent}");
    let six = Fields {
        mes_example: "<START>\n{{char}}: One.\n".repeat(6),
        ..small_game()
    };
    let script = card_script(&six).failing("writer rewrite", Code::RequestFailed);
    let (script, _) = written_as_game(script).await;
    let sent = &script.sent("writer rewrite")[0];
    assert!(!sent.contains(texts::FIRST_MES_RULE), "{sent}");
}

#[tokio::test]
async fn a_card_still_failing_after_its_repair_is_shown_with_one_repair_only() {
    let fix = Fields {
        first_mes: "You smile.".to_string(),
        ..good()
    };
    let script =
        card_script(&nodding()).then("writer rewrite", serde_json::to_value(&fix).unwrap());

    let (script, got) = written_with(script).await;

    // The repaired opening greeting still acts, so it is dropped (tests_dropping).
    assert_eq!(got.unwrap().card.greetings, ["a.", "b.", "c.", "d."]);
    assert_eq!(writers_calls(&script), THREE_CALLS);
}

/// K1's path (242): a first_mes with a word used four times goes to the one repair with
/// that failure, the examples' repeats do not, and the rewritten first_mes is taken.
#[tokio::test]
async fn a_first_mes_repeating_a_word_is_repaired_and_the_examples_repeats_are_not_sent() {
    let repeating = Fields {
        first_mes: format!("{CLEAN}\nThe tray rattles. A tray tips. The tray falls. Tray."),
        mes_example: "<START>\n{{char}}: A lantern. A lantern.\n".repeat(3),
        ..good()
    };
    let script =
        card_script(&repeating).then("writer rewrite", serde_json::to_value(good()).unwrap());
    let (script, got) = written_with(script).await;
    assert_eq!(got.unwrap().card.greetings[0], CLEAN);
    assert_eq!(writers_calls(&script), THREE_CALLS);
    let sent = &script.sent("writer rewrite")[0];
    let failing = sent.split("\nFailing: ").nth(1).unwrap();
    assert!(
        failing.starts_with("[{\"rule\": \"repeated words\", \"field\": \"first_mes\"")
            && failing.contains("\"quote\": \"tray 4 times\"}]")
            && failing.matches("\"rule\"").count() == 1,
        "{sent}"
    );
}

#[tokio::test]
async fn a_repair_that_fails_or_cannot_be_read_leaves_the_card() {
    for code in [Code::ModelDeclined, Code::ModelAnswer, Code::RequestFailed] {
        let script = card_script(&nodding()).failing("writer rewrite", code);
        let (_, got) = written_with(script).await;
        assert_eq!(got.unwrap().card.greetings, ["a.", "b.", "c.", "d."]);
    }
    let script = card_script(&nodding()).then("writer rewrite", json!("no card"));
    let (_, got) = written_with(script).await;
    assert_eq!(got.unwrap().card.greetings, ["a.", "b.", "c.", "d."]);
}

#[tokio::test]
async fn a_repair_that_leaves_a_failing_field_blank_keeps_what_the_card_had() {
    // A stray tag, not an act: a blank opening taken would be dropped, hiding the fault.
    let tagged = Fields {
        first_mes: "Mara <b>waves</b>.".to_string(),
        ..good()
    };
    let script = card_script(&tagged).then("writer rewrite", json!({"name": "Mara"}));
    let (script, got) = written_with(script).await;
    assert_eq!(writers_calls(&script), THREE_CALLS);
    assert_eq!(got.unwrap().card.greetings[0], "Mara <b>waves</b>.");
}

#[tokio::test]
async fn a_repair_with_a_fifth_greeting_loses_it() {
    let card = Fields {
        alternate_greetings: vec!["a.".to_string()],
        ..good()
    };
    let fix = Fields {
        alternate_greetings: ["a.", "b.", "c.", "d.", "e."].map(String::from).to_vec(),
        ..good()
    };
    let script = card_script(&card).then("writer rewrite", serde_json::to_value(&fix).unwrap());
    let (_, got) = written_with(script).await;
    assert_eq!(got.unwrap().card.greetings[1..], ["a.", "b.", "c.", "d."]);
}

/// A card whose third alternate greeting acts for the user.
fn acting_third_greeting() -> Fields {
    let mut card = good();
    card.alternate_greetings[2] = "{{user}} sees the lamp flicker.".to_string();
    card
}

#[tokio::test]
async fn an_acting_alternate_greeting_is_repaired_and_only_its_place_taken() {
    let fix = Fields {
        alternate_greetings: ["{{user}} nods.", "f.", "g.", "h."]
            .map(String::from)
            .to_vec(),
        ..good()
    };
    let script = card_script(&acting_third_greeting())
        .then("writer rewrite", serde_json::to_value(&fix).unwrap());
    let (script, got) = written_with(script).await;
    assert_eq!(got.unwrap().card.greetings[1..], ["a.", "b.", "g.", "d."]);
    let sent = &script.sent("writer rewrite")[0];
    assert!(
        sent.contains("\"rule\": \"acts for user\", \"field\": \"alternate_greetings\""),
        "{sent}"
    );
}

#[tokio::test]
async fn a_clean_passive_alternate_keeps_its_place_beside_a_repaired_acting_one() {
    let mut card = acting_third_greeting();
    card.alternate_greetings[0] = "{{user}} was expected at the gate.".to_string();
    let fix = Fields {
        alternate_greetings: ["{{user}} nods.", "f.", "g.", "h."]
            .map(String::from)
            .to_vec(),
        ..good()
    };
    let script = card_script(&card).then("writer rewrite", serde_json::to_value(&fix).unwrap());
    let (_, got) = written_with(script).await;
    let kept = ["{{user}} was expected at the gate.", "b.", "g.", "d."];
    assert_eq!(got.unwrap().card.greetings[1..], kept);
}

/// The card's alternates after the one repair answering `fixed` to `card` (`game`: a game's).
async fn greetings_after(card: &Fields, fixed: [&str; 4], game: bool) -> Vec<String> {
    let fix = Fields {
        alternate_greetings: fixed.map(String::from).to_vec(),
        ..good()
    };
    let script = card_script(card).then("writer rewrite", serde_json::to_value(&fix).unwrap());
    let (script, got) = if game {
        written_as_game(script).await
    } else {
        written_with(script).await
    };
    assert_eq!(writers_calls(&script), THREE_CALLS);
    got.unwrap().card.greetings[1..].to_vec()
}

#[tokio::test]
async fn a_repair_for_another_rule_on_the_greetings_is_taken() {
    // Cut off, none acting: the mended greetings are the repair's.
    let mut cut = good();
    cut.alternate_greetings[1] = "Mara looks up from the".to_string();
    let fixed = ["a2.", "b2.", "c2.", "d2."];
    assert_eq!(greetings_after(&cut, fixed, false).await, fixed);
    // A stray tag in the second and an act in the third: the repair's everywhere but where
    // it acts and the card's does not.
    let mut mixed = acting_third_greeting();
    mixed.alternate_greetings[1] = "Mara <b>waves</b>.".to_string();
    let fixed = ["{{user}} nods.", "b2.", "c2.", "d2."];
    assert_eq!(
        greetings_after(&mixed, fixed, false).await,
        ["a.", "b2.", "c2.", "d2."]
    );
}

#[tokio::test]
async fn a_blank_greeting_from_the_repair_keeps_the_cards() {
    // A stray tag, not an act: an acting greeting kept would be dropped after the merge.
    let mut tagged = good();
    tagged.alternate_greetings[1] = "Mara <b>waves</b>.".to_string();
    let got = greetings_after(&tagged, ["a2.", " ", "c2.", "d2."], false).await;
    assert_eq!(got, ["a2.", "Mara <b>waves</b>.", "c2.", "d2."]);
}

#[tokio::test]
async fn a_missing_greeting_is_filled_from_the_repair() {
    // A game's card may have three, so "acts for user" is its only failure.
    let mut three = small_game();
    three.alternate_greetings = ["a.", "b.", "{{user}} sees the lamp flicker."]
        .map(String::from)
        .to_vec();
    let got = greetings_after(&three, ["a2.", "b2.", "c2.", "d2."], true).await;
    assert_eq!(got, ["a.", "b.", "c2.", "d2."]);
}

#[tokio::test]
async fn a_repair_with_fewer_greetings_than_the_card_keeps_the_cards() {
    // Cut off, not acting, as an acting greeting kept would be dropped after the merge.
    let mut card = good();
    card.alternate_greetings[2] = "Mara sees the lamp".to_string();
    let fix = Fields {
        alternate_greetings: ["e.", "f."].map(String::from).to_vec(),
        ..good()
    };
    let script = card_script(&card).then("writer rewrite", serde_json::to_value(&fix).unwrap());
    let (_, got) = written_with(script).await;
    assert_eq!(got.unwrap().card.greetings[1..], card.alternate_greetings);
}

#[tokio::test]
async fn an_empty_name_the_plan_fills_needs_no_repair() {
    let unnamed = Fields {
        name: String::new(),
        ..good()
    };
    let mut told = plan();
    told["name"] = json!("Orin Vale");
    let script = Script::default()
        .then("writer plan", told)
        .then("writer card", serde_json::to_value(&unnamed).unwrap());
    let (script, got) = written_with(script).await;
    assert_eq!(got.unwrap().card.name, "Orin Vale");
    assert_eq!(writers_calls(&script), ["writer plan", "writer card"]);
}

#[tokio::test]
async fn a_refusal_on_the_plan_or_the_card_is_returned_and_an_unsignalled_one_is_shown() {
    let script = Script::default().failing("writer plan", Code::ModelDeclined);
    let (_, got) = written_with(script).await;
    assert!(form::declined(&got.unwrap_err()));

    let script = Script::default()
        .then("writer plan", plan())
        .failing("writer card", Code::ModelDeclined);
    let (_, got) = written_with(script).await;
    assert!(form::declined(&got.unwrap_err()));

    let sorry = Fields {
        first_mes: "I'm sorry, I can't write this.".to_string(),
        ..good()
    };
    let script = Script::default()
        .then("writer plan", plan())
        .then("writer card", serde_json::to_value(&sorry).unwrap());
    let (_, got) = written_with(script).await;
    assert_eq!(got.unwrap().card.greetings[0], sorry.first_mes);
}

fn pretend_provider() -> Provider {
    Provider::new(pretend::ADDRESS, "", "pretend-chat")
}

#[tokio::test]
async fn the_writer_runs_through_a_provider_and_its_refusal_is_the_models() {
    let http = client().unwrap();
    let provider = pretend_provider();
    let asker = Asker {
        http: &http,
        provider: &provider,
    };
    let script = Script::default();
    let interview = answered(&script).await;
    let private = Private::default();
    let making = Making {
        interview: &interview,
        needs: &[],
        private: &private,
        model: "pretend-chat",
    };

    let written = write_card(&asker, &making).await.unwrap();
    let made = written.card.creation.unwrap();
    assert_eq!(made.mode, "Roleplay");

    let declining = Private {
        free: pretend::DECLINE.to_string(),
        ..Private::default()
    };
    let making = Making {
        private: &declining,
        ..making
    };
    let failure = write_card(&asker, &making).await.unwrap_err();
    assert!(form::declined(&failure));
}

#[tokio::test]
async fn a_fifth_greeting_is_dropped_and_the_card_is_tidied() {
    let card = Fields {
        alternate_greetings: ["a.", "b.", "c.", "d.", "e."].map(String::from).to_vec(),
        mes_example: "<START>\nMara: One.\n<START>\n{{char}}: Two.\n<START>\n{{char}}: No."
            .to_string(),
        creator_notes: "A portrait from your memories. Kind.".to_string(),
        ..good()
    };
    let script = Script::default()
        .then("writer plan", plan())
        .then("writer card", serde_json::to_value(&card).unwrap());

    let (_, got) = written_with(script).await;

    let made = got.unwrap().card;
    assert_eq!(made.greetings[1..], ["a.", "b.", "c.", "d."]);
    assert_eq!(made.creator_notes, "Kind.");
}

/// What a call was: its role, its system text, its limit and its temperature.
type Seen = (String, String, u32, Option<f64>);

/// What the calls ask, besides the script's answers.
#[derive(Default)]
struct Noting {
    script: Script,
    seen: std::sync::Mutex<Vec<Seen>>,
}

impl Models for Noting {
    fn ask(
        &self,
        question: &form::Question<'_>,
    ) -> impl Future<Output = anyhow::Result<Value>> + Send {
        self.seen.lock().unwrap().push((
            question.role.to_string(),
            question.system.to_string(),
            question.limit,
            question.temperature,
        ));
        self.script.ask(question)
    }
}

#[tokio::test]
async fn the_writers_calls_have_their_limits_and_their_rules() {
    let script = Script::default()
        .then("writer plan", plan())
        .then("writer card", serde_json::to_value(nodding()).unwrap())
        .then("writer rewrite", serde_json::to_value(good()).unwrap());
    let noting = Noting {
        script,
        ..Noting::default()
    };
    let interview = answered(&noting.script).await;
    let choices = made_choices(&interview);
    let (treat, character) = (
        choices.treat_user.as_str(),
        choices.character_gender.as_str(),
    );
    let making = Making {
        interview: &interview,
        needs: &[],
        private: &Private::default(),
        model: "m",
    };
    noting.seen.lock().unwrap().clear();

    write_card(&noting, &making).await.unwrap();

    let seen = noting.seen.lock().unwrap();
    let of = |role: &str| seen.iter().find(|(who, ..)| who == role).unwrap();
    assert_eq!(of("writer plan").2, 12_000);
    assert_eq!(of("writer plan").1, plan_system(treat, character));
    assert_eq!(of("writer card").2, 16_000);
    assert_eq!(of("writer card").1, card_system(treat, character));
    assert_eq!(of("writer rewrite").2, 16_000);
    assert_eq!(
        of("writer rewrite").1,
        card_system(treat, character).replacen(texts::WRITER_CARD, texts::WRITER_REWRITE, 1)
    );
}

#[test]
fn the_rules_follow_the_two_answers_and_several_takes_the_cast_rules() {
    let plan_rules = plan_system("man", "not human");
    assert_eq!(
        plan_rules,
        format!(
            "{}\n{{{{user}}}} is a man: use he/him for {{{{user}}}} where natural, and the character and the story treat {{{{user}}}} as one. Add nothing else about {{{{user}}}}'s body or past.\n{{{{char}}}} is not human: it or they, one kept throughout. The name fits.",
            texts::WRITER_PLAN
        )
    );
    assert!(plan_system("anyone", "several").ends_with(texts::CAST_PLAN));
    assert!(card_system("anyone", "several").ends_with(texts::CAST_CARD));
    assert!(card_system("woman", "woman").starts_with(texts::WRITER_CARD));
}

#[tokio::test]
async fn the_writers_rules_and_the_plans_memory_and_voice_reach_their_calls() {
    let schema = plan_schema();
    for key in ["memory", "voice"] {
        assert!(schema["required"].as_array().unwrap().contains(&json!(key)));
    }
    let mut planned = plan();
    planned["memory"] = json!("rain on the station roof, her last words, the cold");
    planned["voice"] = json!("dry and exact, warmth under it");
    let script = Script::default()
        .then("writer plan", planned)
        .then("writer card", serde_json::to_value(good()).unwrap());
    let (script, got) = written_with(script).await;
    got.unwrap();
    let group = Script::default()
        .then("writer plan", cast_plan(2))
        .then("writer card", serde_json::to_value(good()).unwrap());
    let interview = finish(&group, Interview::new(Style::Tree), &[texts::GROUP]).await;
    let (group, _) = written_after(group, interview).await;
    let call = |script: &Script, role: &str| {
        let asked = script.asked.lock().unwrap();
        let at = asked.iter().rposition(|(who, _)| who == role).unwrap();
        (
            asked[at].1.clone(),
            script.systems.lock().unwrap()[at].clone(),
        )
    };

    let (_, plan_system) = call(&script, "writer plan");
    assert!(plan_system.contains(texts::WRITER_PLAN));
    let (card_user, card_system) = call(&script, "writer card");
    assert!(card_system.contains(texts::CRAFT));
    assert!(card_user.contains("rain on the station roof, her last words, the cold"));
    assert!(card_user.contains("dry and exact, warmth under it"));
    // Fix B: a pronoun for the user never acts; the greetings' one form of narration and speech.
    let pronoun = "{{user}}, \"you\" or a pronoun standing for {{user}} is never the subject";
    assert!(card_system.matches(pronoun).count() == 2 && card_user.contains(pronoun));
    assert!(card_system.contains(
        "narration either plain or in *asterisks*, speech in double quotes, no other brackets around either, and a speaker's label (\"Name:\") only opening mes_example's lines, never in first_mes or a greeting"
    ));
    let (_, cast_system) = call(&group, "writer card");
    assert!(cast_system.contains(texts::CRAFT) && cast_system.contains(texts::CAST_CARD));
}

/// A plan whose cast names `people` people.
fn cast_plan(people: usize) -> Value {
    let mut planned = plan();
    let person = |at| json!({"name": format!("Person {at}")});
    planned["cast"] = (0..people).map(person).collect();
    planned
}

#[tokio::test]
async fn a_cast_plan_short_of_two_people_is_asked_again_once_then_fails_as_unusable() {
    let written = |answers: [Value; 2]| async move {
        let [first, second] = answers;
        let script = Script::default()
            .then("writer plan", first)
            .then("writer plan", second)
            .then("writer card", serde_json::to_value(good()).unwrap());
        let interview = finish(&script, Interview::new(Style::Tree), &[texts::GROUP]).await;
        written_after(script, interview).await
    };

    let (script, got) = written([cast_plan(0), cast_plan(3)]).await;
    let plan = got.unwrap().card.creation.unwrap().plan;
    assert_eq!(plan["cast"].as_array().unwrap().len(), 3);
    let sent = script.sent("writer plan");
    assert!(!sent[0].contains(texts::CAST_SHORT) && sent[1].ends_with(texts::CAST_SHORT));

    let (script, got) = written([cast_plan(1), cast_plan(1)]).await;
    assert!(form::unanswered(&got.unwrap_err()));
    assert_eq!(writers_calls(&script), ["writer plan", "writer plan"]);

    // People are counted by distinct names: a nameless one or a second "Mara" is none.
    for named in [["Mara", ""], ["Mara", " mara "]] {
        let mut short = cast_plan(0);
        short["cast"] = Value::from(named.map(|name| json!({ "name": name })).to_vec());
        let (script, got) = written([short, cast_plan(2)]).await;
        assert_eq!(script.sent("writer plan").len(), 2, "{named:?}");
        let plan = got.unwrap().card.creation.unwrap().plan;
        assert_eq!(plan["cast"][1]["name"], "Person 1");
    }

    let (script, got) = written([cast_plan(2), cast_plan(0)]).await;
    assert_eq!(
        got.unwrap().card.creation.unwrap().plan["cast"][1]["name"],
        "Person 1"
    );
    assert_eq!(script.sent("writer plan").len(), 1);
}

#[test]
fn the_plan_settled_keeps_a_cast_only_for_several_at_most_four_with_the_drawn_genders() {
    let person = |name: &str| json!({"name": name, "gender": "model's"});
    let model = json!({
        "mode": "Companion",
        "cast": [person("a"), "broken", person("b"), person("c"), person("d"), person("e")],
    });
    let choices = |gender: &str, words: &str| Choices {
        character_gender: gender.to_string(),
        treat_user: "anyone".to_string(),
        character_words: words.to_string(),
        cast_genders: ["woman", "man", "nonbinary", "not human"]
            .map(String::from)
            .to_vec(),
        draw: None,
        cast_draw: None,
    };
    let kinds = ["A friend".to_string()];

    let one = settle_plan(model.clone(), &kinds, &choices("woman", ""));
    assert_eq!(one["cast"], json!([]));
    assert_eq!(one["mode"], "Companion");
    assert_eq!(one["kinds"], json!(kinds));
    assert_eq!(one["character_gender"], "woman");
    assert_eq!(one["treat_user"], "anyone");

    let drawn = settle_plan(model.clone(), &kinds, &choices("several", ""));
    assert_eq!(drawn["mode"], "Roleplay");
    let genders: Vec<&str> = drawn["cast"]
        .as_array()
        .unwrap()
        .iter()
        .map(|person| person["gender"].as_str().unwrap())
        .collect();
    assert_eq!(genders, ["woman", "man", "nonbinary", "not human"]);
    assert_eq!(drawn["cast"][3]["name"], "d");

    let told = settle_plan(model, &kinds, &choices("several", "two women"));
    assert_eq!(told["cast"][0]["gender"], "model's");
    assert_eq!(told["character_words"], "two women");
}

/// A persona line holding no letter or digit (242, deepseek's ":") is dropped from the plan.
#[test]
fn the_plans_persona_lines_without_a_letter_or_digit_are_dropped() {
    let choices = Choices {
        character_gender: "woman".to_string(),
        treat_user: "anyone".to_string(),
        character_words: String::new(),
        cast_genders: Vec::new(),
        draw: None,
        cast_draw: None,
    };
    let settled = |lines: Value| {
        let plan = json!({ "mode": "Companion", "persona_lines": lines });
        settle_plan(plan, &[], &choices)["persona_lines"].clone()
    };
    let lines = json!(["", "  ", "-", ":", "Sam", "黒い猫", 7, null, ["x"]]);
    assert_eq!(settled(lines), json!(["Sam", "黒い猫"]));
    for none in [json!([":", "-"]), json!("Sam"), json!(null)] {
        assert_eq!(settled(none.clone()), json!([]), "{none}");
    }
    let plan = settle_plan(json!({ "mode": "Companion" }), &[], &choices);
    assert_eq!(plan["persona_lines"], json!([]));
}

/// The settled persona lines are what the card call, the repair, the stored plan and
/// persona facts and the offered persona get.
#[tokio::test]
async fn a_dropped_persona_line_reaches_no_call_and_nothing_stored() {
    let steward = "Goes by the title 'The Steward'";
    let mut told = plan();
    told["persona_lines"] = json!([":", steward]);
    let little = Fields {
        first_mes: "Rain falls.".to_string(),
        ..good()
    };
    let script = Script::default()
        .then("writer plan", told)
        .then("writer card", serde_json::to_value(&little).unwrap())
        .then("writer rewrite", serde_json::to_value(good()).unwrap());
    let (script, got) = written_with(script).await;
    let written = got.unwrap();
    let kept = dumps(&json!([steward]));
    for role in ["writer card", "writer rewrite"] {
        let sent = &script.sent(role)[0];
        assert!(
            sent.contains(&kept) && !sent.contains("[\":\""),
            "{role}: {sent}"
        );
    }
    let made = written.card.creation.unwrap();
    assert_eq!(made.plan["persona_lines"], json!([steward]));
    assert_eq!(made.persona_facts, [steward]);
    assert_eq!(written.persona, [steward]);
}
