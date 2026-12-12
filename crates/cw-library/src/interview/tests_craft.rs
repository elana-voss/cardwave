//! The craft check's rules, each once, and what code tidies on a written card.

use super::craft::{FIRST_MES_ABOUT, FIRST_MES_TARGET, craft_check, four_greetings, tidy};
use super::tests_writer::{CLEAN, good, small_game};
use super::texts;
use super::writer::Fields;

/// A first message of `size` characters: `CLEAN` padded with one long word of `letter`.
fn sized_greeting(letter: char, size: usize) -> String {
    let pad = size - CLEAN.chars().count() - 2;
    format!("{CLEAN} {}.", letter.to_string().repeat(pad))
}

/// A first message of 1,201 characters, one over the check's size.
fn long_greeting(letter: char) -> String {
    sized_greeting(letter, 1201)
}

fn kinds(first: &str) -> Vec<String> {
    vec![first.to_string()]
}

/// The rules `card` fails, as an ordinary card of a friend.
fn rules(card: Fields) -> Vec<&'static str> {
    let found = craft_check(&card, &kinds("A friend"), &[]);
    found.into_iter().map(|failing| failing.rule).collect()
}

/// The names of a cast of `count` people, as the plan gives them.
pub(super) fn people(count: usize) -> Vec<String> {
    ["Ann", "Bo", "Odo", "Cy"][..count]
        .iter()
        .map(|name| name.to_string())
        .collect()
}

/// The rules `card` fails as a game's.
fn game_rules(card: &Fields, cast: &[String]) -> Vec<&'static str> {
    let found = craft_check(card, &kinds(texts::FRAMEWORK), cast);
    found.into_iter().map(|failing| failing.rule).collect()
}

/// A case of `each_rule_names_itself_on_the_field_it_is_about`: (rule, field, a card
/// failing that rule alone).
type OneRule = (&'static str, &'static str, Fields);

/// The cases of the rules on a field's presence, size, acting and counts.
fn size_and_count_cards() -> Vec<OneRule> {
    let text = |n: usize| "d".repeat(n);
    vec![
        (
            "empty",
            "scenario",
            Fields {
                scenario: String::new(),
                ..good()
            },
        ),
        (
            "description size",
            "description",
            Fields {
                description: text(599),
                ..good()
            },
        ),
        (
            "description size",
            "description",
            Fields {
                description: text(1101),
                ..good()
            },
        ),
        (
            "first_mes size",
            "first_mes",
            Fields {
                first_mes: long_greeting('é'),
                ..good()
            },
        ),
        (
            "acts for user",
            "first_mes",
            Fields {
                first_mes: format!("{CLEAN} Then {{{{user}}}} nodded."),
                ..good()
            },
        ),
        (
            "examples",
            "mes_example",
            Fields {
                mes_example: "<START>\n{{char}}: One.\n<START>\n{{char}}: Two.".to_string(),
                ..good()
            },
        ),
        (
            "greetings",
            "alternate_greetings",
            Fields {
                alternate_greetings: vec!["a.".to_string()],
                ..good()
            },
        ),
    ]
}

/// The cases of the rules on what a field's text holds.
fn text_rule_cards() -> Vec<OneRule> {
    vec![
        (
            "hidden markup",
            "scenario",
            Fields {
                scenario: "*Rain.*".to_string(),
                ..good()
            },
        ),
        (
            "second person",
            "personality",
            Fields {
                personality: "When your friend calls, {{char}} comes.".to_string(),
                ..good()
            },
        ),
        (
            "instruction",
            "personality",
            Fields {
                personality: "Do not smile.".to_string(),
                ..good()
            },
        ),
        (
            "stray tag",
            "first_mes",
            Fields {
                first_mes: format!("<think>{CLEAN}"),
                ..good()
            },
        ),
        (
            "cut off",
            "alternate_greetings",
            Fields {
                alternate_greetings: ["a.", "b.", "c.", "d and th"].map(String::from).to_vec(),
                ..good()
            },
        ),
        (
            "example speaker",
            "mes_example",
            Fields {
                mes_example: "<START>\nMara: One.\n<START>\n{{char}}: Two.\n<START>\n{{char}}: No."
                    .to_string(),
                ..good()
            },
        ),
    ]
}

#[test]
fn each_rule_names_itself_on_the_field_it_is_about() {
    assert_eq!(rules(good()), Vec::<&str>::new());
    for (rule, field, card) in size_and_count_cards().into_iter().chain(text_rule_cards()) {
        let found = craft_check(&card, &kinds("A friend"), &[]);
        assert_eq!(found.len(), 1, "{rule}: {found:?}");
        assert_eq!((found[0].rule, found[0].field), (rule, field));
    }
}

#[test]
fn the_permanent_size_falls_on_the_largest_of_the_three_fields() {
    let found = craft_check(
        &Fields {
            personality: "p".repeat(6000),
            ..good()
        },
        &kinds("A friend"),
        &[],
    );
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].rule, found[0].field),
        ("permanent size", "personality")
    );
    assert_eq!(
        found[0].why,
        "personality is 6000 characters; shorten it to about 3480 characters (580 words)"
    );
}

#[test]
fn one_convention_fails_the_fields_against_what_most_texts_do() {
    let card = Fields {
        first_mes: "*She looks up.* \"Late again. Sit down.\"".to_string(),
        alternate_greetings: ["*a.*", "*b.*", "*c.*", "d."].map(String::from).to_vec(),
        ..good()
    };
    let found = craft_check(&card, &kinds("A friend"), &[]);
    let fields: Vec<&str> = found.iter().map(|failing| failing.field).collect();
    assert!(
        found.iter().all(|failing| failing.rule == "one convention"),
        "{found:?}"
    );
    assert_eq!(fields, ["mes_example", "alternate_greetings"]);
    assert_eq!(
        found[0].why,
        "the other greetings mark actions with *…*; mark them so here too"
    );
    assert_eq!(
        found[1].why,
        "first_mes and the examples mark actions with *…*; mark them so here too"
    );

    let few = Fields {
        first_mes: "*She looks up.* \"Late again. Sit down.\"".to_string(),
        ..good()
    };
    let found = craft_check(&few, &kinds("A friend"), &[]);
    assert_eq!(
        found[0].why,
        "the other greetings use no *…*; remove them here"
    );
}

#[test]
fn a_size_that_fails_says_what_to_rewrite_it_to() {
    let why = |card: Fields, cast: &[String]| {
        craft_check(&card, &kinds("A friend"), cast)
            .into_iter()
            .map(|failing| failing.why)
            .collect::<Vec<_>>()
    };
    let long = Fields {
        description: "d".repeat(1200),
        ..good()
    };
    assert_eq!(
        why(long, &[]),
        ["1200 characters; rewrite it to about 800 characters (133 words)"]
    );
    let long_cast = Fields {
        description: "d".repeat(2201),
        ..good()
    };
    assert_eq!(
        why(long_cast, &people(2))[0],
        "2201 characters; rewrite it to about 1600 characters (266 words)"
    );
    let long_greeting = Fields {
        first_mes: long_greeting('f'),
        ..good()
    };
    assert_eq!(
        why(long_greeting, &[]),
        ["1201 characters; rewrite it to about 700 characters (116 words)"]
    );
}

/// The prompt's rule 4 says "under about" the first message's size the check holds, and
/// the repair asks a target inside rule 4's band, below it.
#[test]
fn the_first_messages_size_the_repair_asks_for_is_the_prompts() {
    let after = texts::CRAFT.split("under about ").nth(1).unwrap();
    let number: String = after.chars().take_while(char::is_ascii_digit).collect();
    assert_eq!(number, FIRST_MES_ABOUT.to_string());
    let long_greeting = Fields {
        first_mes: format!("{}.", "f".repeat(1200)),
        ..good()
    };
    let found = craft_check(&long_greeting, &kinds("A friend"), &[]);
    let wanted = format!("rewrite it to about {FIRST_MES_TARGET} characters");
    assert!(found[0].why.contains(&wanted), "{}", found[0].why);
}

/// The first message fails only above 1,200 characters (242, the owner's order).
#[test]
fn a_first_message_of_1200_characters_passes_and_1201_fails() {
    let sized = |size: usize| Fields {
        first_mes: sized_greeting('f', size),
        ..good()
    };
    assert_eq!(rules(sized(1200)), Vec::<&str>::new());
    assert_eq!(rules(sized(1201)), ["first_mes size"]);
}

#[test]
fn a_cast_description_of_2200_characters_passes() {
    let card = Fields {
        description: "d".repeat(2200),
        ..good()
    };
    let found = craft_check(&card, &kinds("A friend"), &people(2));
    assert!(
        !found
            .iter()
            .any(|failing| failing.rule == "description size"),
        "{found:?}"
    );
}

#[test]
fn saying_what_a_character_does_not_do_is_no_instruction() {
    let quiet = |personality: &str| Fields {
        personality: personality.to_string(),
        ..good()
    };
    assert_eq!(
        rules(quiet("They do not agree with everything she says.")),
        Vec::<&str>::new()
    );
    assert_eq!(rules(quiet("She waits. Do not smile.")), ["instruction"]);
}

#[test]
fn quoted_speech_with_an_apostrophe_and_a_thank_you_are_no_second_person() {
    let quiet = |personality: &str| Fields {
        personality: personality.to_string(),
        ..good()
    };
    assert_eq!(
        rules(quiet(
            "{{char}} says 'You're here,' and 'everyone's words' and sends thank-you verses."
        )),
        Vec::<&str>::new()
    );
    assert_eq!(rules(quiet("It isn't you.")), ["second person"]);
}

#[test]
fn a_field_of_no_words_is_empty_and_too_little_in_all_fails_on_the_smallest() {
    let colon = Fields {
        personality: ":".to_string(),
        ..good()
    };
    assert_eq!(rules(colon), ["empty"]);
    let thin = Fields {
        personality: "p".repeat(90),
        scenario: format!("{{{{user}}}} {}", "s".repeat(91)),
        ..good()
    };
    let found = craft_check(&thin, &kinds("A friend"), &[]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].rule, found[0].field, found[0].why.as_str()),
        (
            "permanent size",
            "personality",
            "personality is 90 characters; lengthen it to about 700 characters (116 words)"
        )
    );
}

#[test]
fn a_card_that_never_names_the_user_by_the_placeholder_fails_but_a_game_may() {
    let named = Fields {
        description: "Elena ".repeat(150),
        scenario: "s".repeat(800),
        ..good()
    };
    assert_eq!(rules(named.clone()), ["user unnamed"]);
    assert!(craft_check(&named, &kinds(texts::FRAMEWORK), &[]).is_empty());
}

#[test]
fn a_greeting_loses_a_start_line_and_a_speakers_name_and_a_start_left_fails() {
    let headed = Fields {
        first_mes: "<START>\nMara: *She looks up.*".to_string(),
        alternate_greetings: ["<START>\n{{char}}: a.", "b.", "c.", "Mara: d."]
            .map(String::from)
            .to_vec(),
        ..good()
    };
    assert!(rules(headed.clone()).contains(&"stray tag"));
    let tidied = tidy(headed, &kinds("A friend"), false);
    assert_eq!(tidied.first_mes, "*She looks up.*");
    assert_eq!(tidied.alternate_greetings, ["a.", "b.", "c.", "d."]);
}

#[test]
fn an_instruction_fails_in_any_hidden_field_and_never_as_a_trait_does_not() {
    let scene = |scenario: &str| Fields {
        scenario: format!("{{{{user}}}} {scenario} {}", "s".repeat(780)),
        ..good()
    };
    assert_eq!(
        rules(scene("Roleplay mode: Ann narrates.")),
        ["instruction"]
    );
    assert_eq!(rules(scene("Ann waits. Never: sex.")), ["instruction"]);
    assert_eq!(
        rules(scene("Never gives up on {{user}}.")),
        Vec::<&str>::new()
    );
}

#[test]
fn only_what_is_outside_speech_acts_for_the_user() {
    let opening = |first_mes: &str| Fields {
        first_mes: first_mes.to_string(),
        ..good()
    };
    assert_eq!(
        rules(opening(
            "\"Talk if you feel like it,\" he says. \"Or not.\""
        )),
        Vec::<&str>::new()
    );
    assert_eq!(
        rules(opening("You nod. \"Late again,\" she says. \"Sit down.\"")),
        ["acts for user"]
    );
}

#[test]
fn speech_may_say_you_and_an_apostrophe_is_no_speech() {
    let quiet = |personality: &str| Fields {
        personality: personality.to_string(),
        ..good()
    };
    assert_eq!(
        rules(quiet(
            "{{char}} says \"you lied\" and 'you know it' and \u{201c}you\u{201d}."
        )),
        Vec::<&str>::new()
    );
    assert_eq!(
        rules(quiet("It isn't you, it's {{user}}.")),
        ["second person"]
    );
}

#[test]
fn a_game_may_have_no_greetings_and_several_has_its_own_sizes_and_speakers() {
    let none = Fields {
        alternate_greetings: Vec::new(),
        ..good()
    };
    let game = kinds(texts::FRAMEWORK);
    assert!(craft_check(&none, &game, &[]).is_empty());
    let five = Fields {
        alternate_greetings: vec!["a.".to_string(); 5],
        ..good()
    };
    assert_eq!(craft_check(&five, &game, &[])[0].rule, "greetings");

    let cast = Fields {
        description: "d".repeat(2000),
        personality: "p".repeat(3000),
        scenario: format!("{{{{user}}}} {}", "s".repeat(991)),
        mes_example: "<START>\nAnn: One.\n<START>\nBo: Two.\n<START>\nAnn: No.".to_string(),
        ..good()
    };
    assert!(craft_check(&cast, &kinds("A friend"), &people(2)).is_empty());
    // A cast's size is the plan's (fix B): a short one is asked again at the plan call.
    let over = Fields {
        description: "d".repeat(2201),
        ..cast.clone()
    };
    assert_eq!(
        craft_check(&over, &kinds("A friend"), &people(3))[0].rule,
        "description size"
    );
    let big = Fields {
        personality: "p".repeat(3700),
        ..cast
    };
    assert_eq!(
        craft_check(&big, &kinds("A friend"), &people(3))[0].rule,
        "permanent size"
    );
}

#[test]
fn a_game_has_no_lower_limit_on_its_hidden_fields() {
    let none = Vec::<&str>::new();
    assert_eq!(game_rules(&small_game(), &[]), none);
    // A game is by its first kind only: as a later kind it keeps the floor.
    let later = vec!["A friend".to_string(), texts::FRAMEWORK.to_string()];
    let found = craft_check(&small_game(), &later, &[]);
    let rules: Vec<_> = found.iter().map(|failing| failing.rule).collect();
    // ({{user}} is also required then: only a game may leave it out.)
    assert_eq!(rules, ["permanent size", "user unnamed"], "{found:?}");
}

#[test]
fn a_game_cast_has_no_lower_limit_on_its_hidden_fields() {
    // 2,600 characters: 650 tokens, under a cast's 675.
    let cast = Fields {
        description: "d".repeat(1600),
        personality: "p".repeat(500),
        scenario: "s".repeat(500),
        mes_example: "<START>\nAnn: One.\n<START>\nBo: Two.\n<START>\nAnn: No.".to_string(),
        ..good()
    };
    assert_eq!(game_rules(&cast, &people(3)), Vec::<&str>::new());
}

#[test]
fn a_game_keeps_the_description_floor_and_the_upper_limit() {
    // 1,800 characters: exactly 450 tokens.
    let exact = Fields {
        personality: "p".repeat(600),
        scenario: "s".repeat(600),
        ..small_game()
    };
    assert_eq!(game_rules(&exact, &[]), Vec::<&str>::new());
    let short = Fields {
        description: "d".repeat(599),
        personality: "p".repeat(601),
        ..exact.clone()
    };
    assert_eq!(game_rules(&short, &[]), ["description size"]);
    let large = Fields {
        description: "d".repeat(1100),
        personality: "p".repeat(3000),
        scenario: "s".repeat(3000),
        ..exact
    };
    let found = craft_check(&large, &kinds(texts::FRAMEWORK), &[]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule, "permanent size");
    assert!(found[0].why.contains("shorten it"), "{found:?}");
}

#[test]
fn four_greetings_are_kept_of_more() {
    let card = Fields {
        alternate_greetings: ["a", "b", "c", "d", "e"].map(String::from).to_vec(),
        ..good()
    };
    assert_eq!(
        four_greetings(card).alternate_greetings,
        ["a", "b", "c", "d"]
    );
}

#[test]
fn tidy_drops_the_lost_persons_line_on_other_cards_and_a_gender_note_and_turns_the_name_into_char()
{
    let card = Fields {
        creator_notes:
            "A portrait from your memories.  This suits anyone! Kind and ungendered? Warm."
                .to_string(),
        mes_example: "<START>\nMara: One. Mara: two.\nSam: Hi.\nMara: No.".to_string(),
        ..good()
    };

    let done = tidy(card.clone(), &kinds("A friend"), false);
    assert_eq!(done.creator_notes, "Warm.");
    assert_eq!(
        done.mes_example,
        "<START>\n{{char}}: One. Mara: two.\nSam: Hi.\n{{char}}: No."
    );

    let lost = tidy(card.clone(), &kinds("Someone I lost"), false);
    assert_eq!(lost.creator_notes, "A portrait from your memories. Warm.");

    assert_eq!(
        tidy(card.clone(), &kinds("A friend"), true).mes_example,
        card.mes_example
    );
}
