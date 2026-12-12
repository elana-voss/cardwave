//! The prose checks K1-K7 (milestone 242), each once: a greeting that breaks it fails, a
//! clean one passes, a value at its limit passes; an empty text fails none; a card failing
//! only a K check keeps its text when the repair call fails. `tests_prose_cards.json`
//! holds five stored live cards' text fields (model output), which K1 must pass.

use cw_core::Code;

use super::craft::craft_check;
use super::tests_craft::people;
use super::tests_writer::{CLEAN, THREE_CALLS, card_script, good, writers_calls, written_with};
use super::texts;
use super::writer::Fields;

const K_RULES: [&str; 6] = [
    "repeated words",
    "stock phrase",
    "yes/no question",
    "sentence openings",
    "little speech",
    "paragraph shapes",
];

/// The (rule, field) pairs `card` fails as a friend's, one character or (`several`) a cast.
fn failed(card: &Fields, several: bool) -> Vec<(&'static str, &'static str)> {
    let cast = if several { people(3) } else { Vec::new() };
    (craft_check(card, &["A friend".to_string()], &cast).into_iter())
        .map(|failing| (failing.rule, failing.field))
        .collect()
}

fn with_first(first_mes: &str) -> Fields {
    Fields {
        first_mes: first_mes.to_string(),
        ..good()
    }
}

fn with_examples(mes_example: &str) -> Fields {
    Fields {
        mes_example: mes_example.to_string(),
        ..good()
    }
}

fn fails(card: &Fields, rule: &str) -> Vec<&'static str> {
    (failed(card, false).into_iter())
        .filter(|(failed, _)| *failed == rule)
        .map(|(_, field)| field)
        .collect()
}

#[test]
fn the_clean_card_fails_no_check_and_empty_texts_fail_no_k_check() {
    assert_eq!(failed(&good(), false), []);
    let empty = Fields {
        first_mes: String::new(),
        mes_example: String::new(),
        alternate_greetings: vec![String::new(); 4],
        ..good()
    };
    let found = failed(&empty, false);
    assert!(
        found
            .iter()
            .all(|(rule, _)| !K_RULES.contains(rule) && *rule != "acts for user"),
        "{found:?}"
    );
}

/// The K1 failures of `card` as a friend's, a cast's with `cast`: field, why and quote.
fn k1_of(card: &Fields, cast: &[String]) -> Vec<(&'static str, String, Option<String>)> {
    (craft_check(card, &["A friend".to_string()], cast).into_iter())
        .filter(|failing| failing.rule == "repeated words")
        .map(|failing| (failing.field, failing.why, failing.quote))
        .collect()
}

fn k1(card: &Fields) -> Vec<(&'static str, String, Option<String>)> {
    k1_of(card, &[])
}

/// K1's quotes of a first message after `CLEAN`.
fn k1_quotes(first: &str) -> Vec<Option<String>> {
    (k1(&with_first(&format!("{CLEAN}\n{first}"))).into_iter())
        .map(|(_, _, quote)| quote)
        .collect()
}

/// The live runs' first messages' ordinary repeats (242), each 3 times.
const TRAY: &str = "A silver tray balanced with two cups of tea that slosh but don't spill. Setting the tray down, they lower their voice. Their hand rests on the tray, knuckles white.";
const GUITAR: &str = "Joss sits on a stool by the kitchen door, guitar in his lap. The guitar goes quiet. His guitar case leans against his leg.";
const MACHINE: &str = "Pia whispers encouragement to the espresso machine.\nGriff: \"New one.\"\nPia: *from the machine* \"Ignore him.\"\nGriff: \"Till's Griff's, the machine is Pia's crime scene.\"";
const OPEN: &str = "\"Every door aboard will open for you. Choose your opening compartment, or your opening throat to lean on.\"";

#[test]
fn k1_a_notable_word_used_four_times_in_first_mes_fails_it_three_pass() {
    for form in [TRAY, GUITAR, MACHINE, OPEN] {
        assert_eq!(k1_quotes(form), [], "{form}");
    }
    let four = format!("{TRAY} He lifts the tray again.");
    assert_eq!(
        k1(&with_first(&format!("{CLEAN}\n{four}"))),
        [(
            "first_mes",
            "1 notable word used 4 or more times; keep one use of each and cut the others or say them another way".to_string(),
            Some("tray 4 times".to_string())
        )]
    );
    let three = "Three bells. Three doors. Three keys. Three coins.";
    assert_eq!(k1_quotes(three), [Some("three 4 times".to_string())]);
    // The examples are not read: twice in first_mes and five times there passes.
    let card = Fields {
        first_mes: format!("{CLEAN}\nThe lantern swings. A lantern hangs low."),
        mes_example: "<START>\n{{char}}: A lantern. A lantern. A lantern. A lantern. A lantern."
            .to_string(),
        ..good()
    };
    assert_eq!(k1(&card), []);
    let examples = "<START>\n{{char}}: Candles. Candles. Candles. Candles.";
    assert_eq!(k1(&with_examples(examples)), []);
    // The why counts the words its quote names (CLEAN holds one kettle).
    let first =
        "A lantern, a lantern, a lantern, a lantern. The kettle sings; kettles cool; a kettle.";
    let found = k1(&with_first(&format!("{CLEAN}\n{first}")));
    let said: Vec<_> = (found.iter())
        .map(|(_, why, quote)| (why.split(';').next().unwrap(), quote.clone().unwrap()))
        .collect();
    assert_eq!(
        said,
        [(
            "2 notable words used 4 or more times",
            "kettle 4 times, lantern 4 times".to_string()
        )]
    );
    assert_eq!(k1(&with_first("")), []);
}

/// The live runs' five stored cards (242), each a cast's or one character's: their text
/// fields as the records hold them (`{{char}}`, `{{user}}`).
#[derive(serde::Deserialize)]
struct LiveCard {
    source: String,
    cast: Vec<String>,
    card: Fields,
}

fn live_cards() -> Vec<LiveCard> {
    serde_json::from_str(include_str!("tests_prose_cards.json")).unwrap()
}

#[test]
fn k1_passes_the_five_stored_live_cards_and_a_fourth_use_fails_one() {
    let cards = live_cards();
    assert_eq!(cards.len(), 5);
    for live in &cards {
        assert_eq!(k1_of(&live.card, &live.cast), [], "{}", live.source);
    }
    let glm3 = (cards.iter().find(|live| live.source == "glm card 3")).unwrap();
    let card = Fields {
        first_mes: format!("{}\n*The machine hisses.*", glm3.card.first_mes),
        ..glm3.card.clone()
    };
    let quotes: Vec<_> = (k1_of(&card, &glm3.cast).into_iter())
        .map(|(field, _, quote)| (field, quote))
        .collect();
    assert_eq!(quotes, [("first_mes", Some("machine 4 times".to_string()))]);
}

#[test]
fn k1_counts_no_negated_auxiliary_and_no_cast_name() {
    let negated = "It doesn't matter. It wasn't late. \"Doesn't it?\" Rain wasn't kind. Doesn't help. Wasn't fair. It doesn't end.";
    assert_eq!(k1_quotes(negated), []);
    let turns = "Reyes: A nod.\nReyes: A shrug.\nReyes: A wave.\nReyes: A bow.";
    let cast = ["Reyes".to_string(), "Ann".to_string()];
    assert_eq!(k1_of(&with_first(&format!("{CLEAN}\n{turns}")), &cast), []);
}

#[test]
fn k1_stems_join_a_words_forms_and_only_a_name_the_card_holds_is_none() {
    let forms = "Its tail twitch. The tail twitched. \"Stop twitching.\" It twitches.";
    assert_eq!(k1_quotes(forms), [Some("twitch 4 times".to_string())]);
    // A line's label alone makes no name; one mid-sentence in the card does.
    let labels = "Mara: \"One.\"\nMara: \"Two.\"\nMara: \"Six.\"\nMara: \"Ten.\"";
    let card = |first_mes: &str| Fields {
        name: "Tom".to_string(),
        first_mes: first_mes.to_string(),
        ..good()
    };
    let quotes: Vec<_> = (k1(&card(labels)).into_iter()).map(|(_, _, q)| q).collect();
    assert_eq!(quotes, [Some("mara 4 times".to_string())]);
    // Brannoc is neither the card's name nor the cast's: named mid-sentence, it is one.
    let named =
        "She waves at Brannoc. Brannoc nods. Brannoc's cup is empty. \"Brannoc!\" Ask Brannoc.";
    assert_eq!(k1(&card(named)), []);
}

#[test]
fn k2_a_stock_phrase_fails_its_greeting() {
    let card = Fields {
        first_mes: format!("{CLEAN} The night is holding its breath."),
        alternate_greetings: ["a.", "A siren\u{2019}s call.", "c.", "d."]
            .map(String::from)
            .to_vec(),
        ..good()
    };
    let found = craft_check(&card, &["A friend".to_string()], &[]);
    let stock: Vec<_> = found.iter().filter(|f| f.rule == "stock phrase").collect();
    assert_eq!(
        stock.iter().map(|f| f.field).collect::<Vec<_>>(),
        ["first_mes", "alternate_greetings"]
    );
    assert_eq!(stock[1].why, "greetings 2: stock phrase");
    assert_eq!(
        fails(
            &with_first(&format!("{CLEAN} The kettle holds its heat.")),
            "stock phrase"
        ),
        [""; 0]
    );
}

#[test]
fn k3_a_last_spoken_yes_no_question_fails_but_a_choice_or_an_open_one_passes() {
    let ending = |said: &str| {
        fails(
            &with_first(&format!("{CLEAN}\n\"{said}\" she asks.")),
            "yes/no question",
        )
    };
    assert_eq!(ending("Are you staying?"), ["first_mes"]);
    assert_eq!(ending("Will you stay?"), ["first_mes"]);
    assert_eq!(ending("Are you staying, or going?"), [""; 0]);
    assert_eq!(ending("Which one?"), [""; 0]);
    // Only a greeting with speech: a narrated question is none.
    let card = Fields {
        alternate_greetings: ["Is it late?", "b.", "c.", "d."].map(String::from).to_vec(),
        ..good()
    };
    assert_eq!(fails(&card, "yes/no question"), [""; 0]);
    // The last spoken sentence by its place, emphasis and all.
    let emphasis = "\"Are you coming?\" she asks. \"Tell me *everything* about it.\"";
    assert_eq!(
        fails(
            &with_first(&format!("{CLEAN}\n{emphasis}")),
            "yes/no question"
        ),
        [""; 0]
    );
    assert_eq!(ending("Tell me. Are you *really* staying?"), ["first_mes"]);
}

#[test]
fn k4_narration_sentences_opening_alike_fail_over_two_thirds_from_four_on() {
    let said = "\"Sit. Drink.\"";
    let three_of_four = format!("She sits. She pours. Rain falls. She waits. {said}");
    assert_eq!(
        fails(&with_first(&three_of_four), "sentence openings"),
        ["first_mes"]
    );
    let four_of_six =
        format!("She sits. Mara pours. Rain falls. She waits. Wind howls. She nods. {said}");
    assert_eq!(
        fails(&with_first(&four_of_six), "sentence openings"),
        [""; 0]
    );
    // A name counts: Brannoc is one, capitalised inside a sentence.
    let named =
        "She sits. Mara pours. She waits. Brannoc nods. Rain falls. \"Sit, Brannoc. Drink.\"";
    assert_eq!(
        fails(&with_first(named), "sentence openings"),
        ["first_mes"]
    );
    // A contraction's or possessive's word is its base: "He's" a pronoun, "Brannoc's" a name.
    let contracted =
        "He\u{2019}s at the bench. He sets it down. He's tired. Rain falls. \"Sit. Drink.\"";
    assert_eq!(
        fails(&with_first(contracted), "sentence openings"),
        ["first_mes"]
    );
    let possessive =
        "Brannoc's cup tips. She sits. Brannoc's tea cools. Rain falls. \"Sit, Brannoc. Drink.\"";
    assert_eq!(
        fails(&with_first(possessive), "sentence openings"),
        ["first_mes"]
    );
    // A dialogue tag is no sentence of narration.
    let tagged = "\"Late again,\" she says. \"Sit down,\" she adds. Rain falls. \"Tea?\" she asks. \"Good,\" she says.";
    assert_eq!(fails(&with_first(tagged), "sentence openings"), [""; 0]);
    let three_of_three = format!("She sits. She pours. She waits. {said}");
    assert_eq!(
        fails(&with_first(&three_of_three), "sentence openings"),
        [""; 0]
    );
    // Speech never counts.
    let spoken = "Rain falls. Wind howls. Mara sits. Snow drifts. \"I know. I see. I wait.\"";
    assert_eq!(fails(&with_first(spoken), "sentence openings"), [""; 0]);
    // The examples are read in the character's turns only.
    let turns = "<START>\n{{char}}: *She sits. She pours. She waits. Rain falls.* \"Sit.\"\n<START>\n{{char}}: One.\n<START>\n{{char}}: Two.";
    assert_eq!(
        fails(&with_examples(turns), "sentence openings"),
        ["mes_example"]
    );
    let the_users = "<START>\n{{user}}: *He sits. He pours. He waits. Rain falls.*\n{{char}}: One.\n<START>\n{{char}}: Two.\n<START>\n{{char}}: No.";
    assert_eq!(
        fails(&with_examples(the_users), "sentence openings"),
        [""; 0]
    );
}

#[test]
fn k5_a_first_message_with_under_two_spoken_sentences_fails_but_not_a_games() {
    assert_eq!(
        fails(&with_first("Rain falls. \"Sit.\""), "little speech"),
        ["first_mes"]
    );
    assert_eq!(
        fails(&with_first("Rain falls."), "little speech"),
        ["first_mes"]
    );
    assert_eq!(
        fails(&with_first("Rain falls. \"Sit. Drink.\""), "little speech"),
        [""; 0]
    );
    let game = craft_check(
        &with_first("Rain falls."),
        &[texts::FRAMEWORK.to_string()],
        &[],
    );
    assert!(game.iter().all(|f| f.rule != "little speech"), "{game:?}");
}

#[test]
fn k6_three_paragraphs_of_about_one_length_fail_from_over_four_fifths() {
    let same = "Rain drums on the roof.\n\nMara wipes a cup clean.\n\"Sit down, it is late.\"";
    assert_eq!(fails(&with_first(same), "paragraph shapes"), ["first_mes"]);
    let two = "Rain drums on the roof.\n\"Sit down, it is late.\"";
    assert_eq!(fails(&with_first(two), "paragraph shapes"), [""; 0]);
    // 16 or 17 characters beside 18 and 20: the shortest at four fifths passes, over it fails.
    let paragraphs = |first: usize| {
        format!(
            "{}.\n{}.\n\"{}. Go.\"",
            "w".repeat(first - 1),
            "w".repeat(19),
            "w".repeat(11)
        )
    };
    assert_eq!(
        fails(&with_first(&paragraphs(16)), "paragraph shapes"),
        [""; 0]
    );
    let over = paragraphs(17);
    assert_eq!(fails(&with_first(&over), "paragraph shapes"), ["first_mes"]);
}

#[test]
fn k7_the_examples_narration_of_the_characters_turns_is_read_for_acting() {
    let acts = |examples: &str, several: bool| {
        (failed(&with_examples(examples), several).into_iter())
            .filter(|(rule, field)| *rule == "acts for user" && *field == "mes_example")
            .count()
    };
    let rest = "\n<START>\n{{char}}: Two.\n<START>\n{{char}}: No.";
    assert_eq!(
        acts(
            &format!("<START>\n{{{{char}}}}: *{{{{user}}}} sits down. She pours.*{rest}"),
            false
        ),
        1
    );
    // The user's turn, also on its next line, may hold the user's acts; speech is not read here.
    let users = format!(
        "<START>\n{{{{user}}}}: I sit.\n{{{{user}}}} sits down.\n{{{{char}}}}: *She pours.* \"You slept.\"{rest}"
    );
    assert_eq!(acts(&users, false), 0);
    // In a cast, a person's turn opens with the name.
    let cast = format!("<START>\nOdo: *{{{{user}}}} sits down.*{rest}");
    assert_eq!(acts(&cast, true), 1);
    assert_eq!(acts(&cast, false), 0);
    // A label inside the user's turn ("Then:", "Morning:") opens no turn: only a cast person's name does.
    for label in ["Then", "Morning"] {
        let user =
            format!("<START>\n{{{{user}}}}: I sit.\n{label}: {{{{user}}}} nods.\nOdo: Tea.{rest}");
        assert_eq!(acts(&user, true), 0, "{label}");
    }
    // The examples follow the card's convention: in an asterisk card a bare turn is speech.
    let asterisks = Fields {
        first_mes: "*Rain drums on the roof.* Late again. Sit down. *Mara pours.*".to_string(),
        mes_example: format!("<START>\n{{{{char}}}}: You came back. I kept your seat.{rest}"),
        ..good()
    };
    let found = failed(&asterisks, false);
    assert!(
        !found.contains(&("acts for user", "mes_example")),
        "{found:?}"
    );
}

#[test]
fn w35_description_personality_and_scenario_may_reach_1650_tokens() {
    // 1,000 and 800 characters beside the personality's: 6,600 characters are 1,650 tokens.
    let sized = |personality: usize| Fields {
        personality: "p".repeat(personality),
        ..good()
    };
    assert_eq!(failed(&sized(4800), false), []);
    assert_eq!(
        failed(&sized(4804), false),
        [("permanent size", "personality")]
    );
}

#[tokio::test]
async fn a_card_failing_only_a_k_check_keeps_its_text_when_the_repair_fails_or_still_fails() {
    let little = with_first("Rain falls.");
    assert_eq!(failed(&little, false), [("little speech", "first_mes")]);
    let script = card_script(&little).failing("writer rewrite", Code::RequestFailed);
    let (script, got) = written_with(script).await;
    assert_eq!(got.unwrap().card.greetings[0], "Rain falls.");
    assert_eq!(writers_calls(&script), THREE_CALLS);
    let fix = serde_json::to_value(with_first("Snow falls.")).unwrap();
    let (_, got) = written_with(card_script(&little).then("writer rewrite", fix)).await;
    assert_eq!(
        got.unwrap().card.greetings,
        ["Snow falls.", "a.", "b.", "c.", "d."]
    );
}
