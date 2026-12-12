//! The "acts for user" rule of the craft check, over every greeting of a card, and the
//! prompt that states it. The writer's repair of it is in `tests_writer.rs`.

use super::craft::{Failing, craft_check};
use super::tests_writer::{good, small_game};
use super::texts;
use super::writer::{Fields, card_system};

const RULE: &str = "acts for user";

fn failing(card: &Fields, first_kind: &str) -> Vec<Failing> {
    craft_check(card, &[first_kind.to_string()], &[])
}

/// The fields `card`, a friend's, fails "acts for user" on.
fn acting_fields(card: &Fields) -> Vec<&'static str> {
    let found = failing(card, "A friend").into_iter();
    found.filter(|f| f.rule == RULE).map(|f| f.field).collect()
}

fn opening(first_mes: &str) -> Fields {
    Fields {
        first_mes: first_mes.to_string(),
        ..good()
    }
}

/// The sentences of `all` whose verdict as a first message is not `acts`.
fn misjudged<'a>(all: &[&'a str], acts: bool) -> Vec<&'a str> {
    let wrong = |text: &&str| acting_fields(&opening(text)).is_empty() == acts;
    all.iter().copied().filter(wrong).collect()
}

fn with_greeting(at: usize, text: &str) -> Fields {
    let mut card = good();
    card.alternate_greetings[at] = text.to_string();
    card
}

#[test]
fn each_acting_sentence_of_the_rule_fails_in_the_first_message() {
    let acting = [
        "{{user}} sees the lamp flicker.",
        "{{user}} feels a chill and steps inside.",
        "Your hand reaches for the cup.",
        "Your hand\u{2019}s shaking on the cup.",
        "{{user}}'s hand reaches for the door.",
        "{{user}}'s coat drips on the mat. {{user}} nodded at the girls' table.",
        "{{user}} replies, \"Sure, I'll stay.\"",
        "{{user}} slowly nodded.",
        "You sit down across from her.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn the_traces_other_acting_sentences_fail() {
    let acting = [
        "{{user}} is smiling before the door closes.",
        "Your heart races as she leans in.",
        "{{user}} sat down across from her.",
        "Mara sees that {{user}} nodded.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn no_placeholders_apostrophe_hides_what_follows() {
    let text = "{{char}}'s coat drips on the mat. {{user}} nodded at the girls' table.";
    assert_eq!(misjudged(&[text], true), Vec::<&str>::new());
}

#[test]
fn what_was_caught_stays_caught() {
    let acting = [
        "{{user}} saw the lamp flicker.",
        "Mara watches {{user}} step inside.",
        "You nod and take the cup.",
        "Then {{user}} nodded.",
        "Hello. You said you wanted to practise Spanish.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_thought_about_the_user_is_no_act() {
    let thought = ["Mara wonders what {{user}} thought of the letter."];
    assert_eq!(misjudged(&thought, false), Vec::<&str>::new());
}

#[test]
fn the_other_clean_sentences_are_not_flagged() {
    let clean = [
        "Mara looks up from the ledger as the door opens, and slides a cup toward {{user}}.",
        "\"Talk if you feel like it,\" Mara says.",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn possession_is_no_act() {
    let clean = [
        "Mara takes {{user}}'s coat.",
        "{{user}}'s usual chair stands empty.",
        "Your voice's echo is still on the machine.",
        "{{user}}'s heart's desire sits on the shelf.",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn a_quote_after_a_placeholders_apostrophe_still_hides_you_in_a_hidden_field() {
    let card = Fields {
        description: format!("{{{{char}}}}'s motto is 'you first.' {}", "d".repeat(970)),
        ..good()
    };
    let found = failing(&card, "A friend");
    assert!(found.iter().all(|f| f.rule != "second person"), "{found:?}");
}

#[test]
fn the_convention_is_read_per_greeting() {
    let unquoted = "*Mara looks up.* You look tired. Sit down.";
    let speech_outside = Fields {
        alternate_greetings: vec![unquoted.to_string(); 4],
        ..opening(unquoted)
    };
    assert_eq!(acting_fields(&speech_outside), Vec::<&str>::new());
    let acting_inside = opening("*You sit down across from her.* \"Hi.\"");
    assert_eq!(acting_fields(&acting_inside), ["first_mes"]);
    let bare_on_marked = Fields {
        first_mes: "*Mara looks up.* \"Hi.\"".to_string(),
        ..with_greeting(1, "You sit down across from her.")
    };
    assert_eq!(acting_fields(&bare_on_marked), ["alternate_greetings"]);
}

#[test]
fn an_acting_alternate_greeting_fails_on_its_field_up_to_the_last() {
    for at in [2, 3] {
        let card = with_greeting(at, "{{user}} sees the lamp flicker.");
        let found = failing(&card, "A friend");
        let acts: Vec<_> = found.iter().filter(|f| f.rule == RULE).collect();
        assert_eq!(acts.len(), 1, "{found:?}");
        assert_eq!(acts[0].field, "alternate_greetings");
        assert!(
            acts[0].why.contains(&format!("{}", at + 1)),
            "{:?}",
            acts[0]
        );
    }
}

#[test]
fn the_quote_gives_the_acting_sentence_per_greeting() {
    let mut card = with_greeting(1, "Mara looks up. {{user}} sees the lamp flicker.");
    card.alternate_greetings[2] = "Your hand reaches for the cup. Mara smiles.".to_string();
    card.first_mes = "\"Hi.\" You nod.".to_string();
    let found = failing(&card, "A friend");
    let acts: Vec<(&str, &str)> = (found.iter().filter(|f| f.rule == RULE))
        .map(|f| (f.why.as_str(), f.quote.as_deref().unwrap_or_default()))
        .collect();
    assert_eq!(
        acts,
        [
            ("acts or speaks for {{user}}", "\"You nod.\""),
            (
                "greetings 2, 3 act or speak for {{user}}",
                "greeting 2: \"{{user}} sees the lamp flicker.\"; greeting 3: \"Your hand reaches for the cup.\""
            ),
        ]
    );
}

#[test]
fn the_logged_failures_hold_no_card_text() {
    let mut card = with_greeting(1, "Mara looks up. {{user}} sees the lamp flicker.");
    card.first_mes = "\"Hi.\" You nod at the kettle.".to_string();
    let found = failing(&card, "A friend");
    // What `writer::card_of` hands to `tracing::warn!` is `?failing`, this Debug form.
    let entry = format!("{found:?}");
    assert!(entry.contains("acts for user"), "{entry}");
    assert!(
        !entry.contains("lamp") && !entry.contains("kettle"),
        "{entry}"
    );
}

#[test]
fn a_not_yet_clause_is_no_act() {
    let clean = [
        "Mara sets a plate at the place nearest the fire before {{user}} has said a word.",
        "Mara keeps the lamp lit until you arrive.",
        "Mara pours the tea without {{user}} asking.",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn a_done_act_after_a_not_yet_word_still_acts() {
    let acting = [
        "The bar was quiet until {{user}} sat down across from her.",
        "Mara had poured the tea before you came in.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn the_present_simple_in_speech_is_the_characters_view_or_an_order() {
    let clean = [
        "\"You remind me of my sister.\"",
        "\"You know how it is.\"",
        "\"You wait here.\"",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn a_negated_main_clause_still_acts() {
    let acting = [
        "{{user}} has not touched the tea.",
        "{{user}} does not look up.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn speech_telling_the_users_act_fails() {
    let acting = [
        "\"You slept,\" Mara says.",
        "\"You've been at that window a while.\"",
        "*Mara looks up.* You slept well, then.",
        "\"Oh, you came back.\"",
        "\"You came.\"",
        "\"You're shaking.\"",
        "{{user}}'s footsteps cross the room.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn the_characters_view_in_speech_is_clean() {
    let clean = [
        "\"You look tired.\"",
        "\"Talk if you feel like it,\" Mara says.",
        "\"Did you sleep?\"",
        "\"If you're cold, you can sit by the fire.\"",
        "\"Sit down.\"",
        "\"You must be cold.\"",
        "\"You're here.\"",
        "Mara takes {{user}}'s coat.",
        "\"You know, the tea's gone cold.\"",
        "\"You have a letter.\" \"You've got mail.\" \"You'll stay.\"",
        "\"You don't look well.\"",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn possession_in_speech_is_no_act_and_a_perfect_still_is() {
    let clean = [
        "\"You have ten minutes,\" Mara says.",
        "\"You have green eyes.\"",
        "\"You have brown eyes.\"",
        "\"You have fine hands.\"",
        "\"You've ten minutes.\"",
        "\"You have red hair.\"",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
    let acting = [
        "\"You've been at that window a while.\"",
        "\"You have slept.\"",
        "\"You've eaten nothing.\"",
        "\"You had walked all night.\"",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn an_ing_word_that_describes_is_the_characters_view() {
    let clean = [
        "\"You're charming.\"",
        "\"You're amazing.\"",
        "\"You are missing a button.\"",
        "\"You were interesting company.\"",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
    assert_eq!(
        misjudged(&["\"You're shaking.\""], true),
        Vec::<&str>::new()
    );
}

#[test]
fn a_condition_tells_no_act_in_any_clause() {
    let clean = [
        "\"If you came for the book, then you came too late.\"",
        "\"Unless you slept, you came here tired.\"",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn a_one_word_emphasis_cuts_no_sentence_of_speech() {
    let acting = [
        "*Mara looks up.* You *never* slept.",
        "*Mara looks up.* You slept. *Nods.* You came.",
        "*Mara looks up.* *Nods* You came.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_games_card_without_greetings_passes() {
    let game = Fields {
        alternate_greetings: Vec::new(),
        ..small_game()
    };
    let found = failing(&game, texts::FRAMEWORK);
    assert!(found.iter().all(|f| f.rule != RULE), "{found:?}");
}

#[test]
fn each_field_fails_the_rule_once() {
    let both = Fields {
        first_mes: "You nod.".to_string(),
        ..with_greeting(0, "{{user}} sees the lamp flicker.")
    };
    assert_eq!(acting_fields(&both), ["first_mes", "alternate_greetings"]);
    let mut two = with_greeting(0, "You nod.");
    two.alternate_greetings[3] = "Your hand reaches for the cup.".to_string();
    assert_eq!(acting_fields(&two), ["alternate_greetings"]);
}

#[test]
fn the_card_prompt_states_the_rule_for_every_greeting() {
    let system = card_system("anyone", "woman");
    assert!(system.contains("every alternate greeting"), "{system}");
    assert!(texts::FIRST_MES_RULE.contains("every alternate greeting"));
}

#[test]
fn the_card_prompt_states_the_whole_rule_and_the_checks_terms_with_what_to_write_instead() {
    let system = card_system("anyone", "woman");
    let words = [
        "only the character and defined people act; none acts, perceives, feels or speaks for {{user}}",
        "{{user}}, \"you\" or a pronoun standing for {{user}} is never the subject of a verb in narration",
        "nor told an act in the character's speech",
        "the character reacts to signs (footsteps, the door, an empty chair)",
    ];
    for text in [system.as_str(), texts::FIRST_MES_RULE] {
        for wording in words {
            assert!(text.contains(wording), "{wording}: {text}");
        }
    }
}

#[test]
fn quoted_speech_in_a_bare_greeting_on_a_marked_card_is_no_act() {
    let card = Fields {
        first_mes: "*Mara looks up.* \"Hi.\"".to_string(),
        ..with_greeting(1, "Mara waves. \"You look cold,\" she says.")
    };
    assert_eq!(acting_fields(&card), Vec::<&str>::new());
}

#[test]
fn a_span_ends_where_its_asterisk_closes_it() {
    let text = "*Mara looks at you* Tired? *pours a second cup*";
    assert_eq!(misjudged(&[text], false), Vec::<&str>::new());
}

#[test]
fn an_emphasis_hides_no_narration() {
    let acting = [
        "{{user}} sits down. \"I *told* you,\" Mara says.",
        "**Mara** looks up. {{user}} sees the lamp.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_line_given_to_the_user_fails_in_either_convention() {
    let acting = [
        "Mara looks up.\n{{user}}: Sure, I'll stay.",
        "*Mara looks up.* Sit.\n{{user}}: Sure, I'll stay.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_letter_lowercasing_lengthens_hides_no_user() {
    let acting = ["İpek looks up. {{user}} sees the lamp flicker."];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_place_order_or_manner_word_after_the_user_is_no_verb() {
    let clean = [
        "Mara pulls {{user}} close.",
        "Mara waves {{user}} forward.",
        "Mara draws you aside.",
        "Mara greets {{user}} first.",
        "Mara greets you again.",
        "Mara greets you warmly.",
        "Mara sees you often.",
        "Mara has met {{user}} already.",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn a_verb_inside_the_word_or_after_a_curly_apostrophe_is_read() {
    let acting = [
        "You're late again.",
        "Mara knows you\u{2019}ll stay.",
        "{{user}}\u{2019}s hand reaches for the door.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_passive_told_of_the_user_is_clean() {
    let clean = [
        "{{user}} was expected at the gate.",
        "{{user}} is expected by Mara.",
        "{{user}} was seen by Mara from the window.",
        "{{user}} was awaited at the inn.",
        "{{user}} was greeted by {{char}}.",
        "{{user}} was expected for an hour.",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn a_passive_is_read_after_every_subject_and_form_of_be() {
    let clean = [
        "You are expected.",
        "You were expected.",
        "You're expected at the gate.",
        "You've been expected.",
        "You'd been expected.",
        "{{user}} has been expected for an hour.",
        "{{user}} had been expected.",
        "{{user}} is being watched from the stairs.",
        "{{user}} was clearly expected.",
        "{{user}} was not expected.",
        "{{user}} wasn't expected.",
        "You're being watched.",
        "{{user}} has not been expected.",
        "{{user}} has long been awaited.",
        "You are expected now.",
        "\"But you've been expected,\" Mara says.",
        "{{user}} was expected tonight.",
        "{{user}} was greeted warmly.",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn after_an_owned_part_the_passive_is_not_read() {
    let acting = [
        "{{user}}'s face is recognized by Mara.",
        "{{user}}'s smile was noticed by Mara.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_passive_outside_the_closed_shape_keeps_todays_verdict() {
    let acting = [
        "{{user}} was expected at the gate, and the guard nodded.",
        "{{user}} was welcomed with open arms.",
        "{{user}} was greeted by the porter.",
        "{{user}} was greeted by a blast of cold air.",
        "{{user}} was welcomed inside.",
        "{{user}} was invited in.",
        "{{user}} was seen in tears.",
        "{{user}} was expected at noon, yet arrived late.",
        "You are told the room is ready.",
        "{{user}} was welcomed warmly, and his shoulders relaxed.",
        "{{user}} was greeted at the door and sat down by the fire.",
        "{{user}} was expected at the gate, nodding to the guard.",
        "{{user}} was greeted at the door before sitting down by the fire.",
        "{{user}} was watched while taking in the paintings.",
        "{{user}} was asked to sit.",
        "{{user}} was seen leaving the tavern.",
        "{{user}} was thanked for coming.",
        "{{user}} was greeted at the door, and he sat down by the fire.",
        "{{user}} was greeted by the smell of bread.",
        "{{user}} was welcomed by the warmth of the fire.",
        "{{user}} was invited upstairs.",
        "{{user}} was summoned closer.",
        "{{user}} was spotted in a hurry.",
        "{{user}} was greeted on the way in.",
        "{{user}} was summoned from a deep sleep.",
        "{{user}} was thanked for the flowers.",
        "{{user}} was greeted by {{char}} at the door, and nodded.",
        "Stepping inside, you are greeted by Mara.",
        "Tired from the road, {{user}} was welcomed at the gate.",
        "{{user}} was seen at work.",
        "{{user}} was greeted on the way.",
        "{{user}} was seen in the bath.",
        "{{user}} was seen at the bar drunk.",
        "{{user}} was seen at the piano.",
        "{{user}} was greeted at the door.",
        "{{user}} was summoned here.",
        "You were invited there.",
        "{{user}} was summoned from the bath.",
        "{{user}} was questioned for hours.",
        "{{user}} was served at the bar.",
        "{{user}} was announced.",
        "{{user}} was told by Mara.",
        "You were warned.",
        "{{user}} was expected... and stepped inside.",
        "{{user}} was expected \u{2014} and came.",
        "{{user}} was greeted by Dr. Voss and followed her inside.",
        "*{{user}} was greeted by Mara,* \"Welcome!\" *and sat down by the fire.*",
        "*{{user}} was greeted by Mara* \"Welcome!\" *and sat down by the fire.*",
        "\"You've been summoned upstairs.\"",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn an_adverb_of_the_form_before_been_is_read() {
    let clean = ["{{user}} has already been expected."];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn what_is_caught_today_stays_caught_beside_the_passive() {
    let acting = [
        "{{user}} was smiling.",
        "{{user}} is smiling before the door closes.",
        "{{user}} was startled by the noise.",
        "{{user}} is tired.",
        "{{user}} was not amused.",
        "{{user}} was taken aback.",
        "{{user}} was shown to a table.",
        "{{user}} was led upstairs.",
        "{{user}} was followed upstairs.",
        "{{user}} is stopped in the doorway.",
        "{{user}} is seated at the bar.",
        "{{user}} is soaked through.",
        "{{user}} is gone.",
        "{{user}} was cold.",
        "You are late.",
        "You've been at that window a while.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_perfect_passive_in_speech_is_no_told_act() {
    let clean = [
        "\"You were expected,\" Mara says.",
        "\"You've been expected,\" Mara says.",
        "\"You have been expected.\"",
    ];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
    let acting = [
        "\"You've been at that window a while.\"",
        "\"You've been crying.\"",
        "\"You've been seen leaving the house.\"",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_passive_is_read_to_a_closing_mark() {
    assert_eq!(
        misjudged(&["{{user}} was expected.", ""], false),
        Vec::<&str>::new()
    );
    assert_eq!(
        misjudged(&["{{user}} was expected"], true),
        Vec::<&str>::new()
    );
}

#[test]
fn a_title_before_a_name_is_no_name() {
    let acting = [
        "{{user}} was greeted by Col. Voss and followed her inside.",
        "{{user}} was greeted by Rev. Voss and followed her inside.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_comma_ends_no_speech_going_on_after_its_tag() {
    let acting = [
        "\"You've been summoned,\" she says, \"and came at once.\"",
        "\"You've been seen,\" Mara says, \"leaving the house.\"",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn at_and_a_time_word_alone_is_clean() {
    let clean = ["{{user}} was expected at noon."];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn a_pronoun_is_an_agent() {
    let clean = ["{{user}} was greeted by her."];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn an_exclamation_or_a_question_mark_ends_a_passive() {
    let clean = ["{{user}} was expected!", "{{user}} was expected?"];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn two_marks_or_an_ellipsis_end_no_passive() {
    let acting = ["{{user}} was expected!!", "{{user}} was expected\u{2026}"];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_curly_apostrophe_in_the_subject_is_read() {
    let clean = ["You\u{2019}ve been expected."];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
    let acting = ["You\u{2019}ve been at that window a while."];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_curly_apostrophe_in_the_form_of_be_is_read() {
    let clean = ["{{user}} wasn\u{2019}t expected."];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn an_initial_is_no_name() {
    let acting = ["{{user}} was greeted by J. Voss and followed her inside."];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_function_word_is_no_name() {
    let acting = ["{{user}} was greeted by The."];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_capitalised_word_in_ly_is_no_manner() {
    let acting = ["{{user}} was greeted Kelly."];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}

#[test]
fn a_place_may_come_before_the_agent() {
    let clean = ["{{user}} was seen from the window by Mara."];
    assert_eq!(misjudged(&clean, false), Vec::<&str>::new());
}

#[test]
fn a_second_agent_or_place_is_outside_the_shape() {
    let acting = [
        "{{user}} was greeted by Mara by Voss.",
        "{{user}} was expected tonight for an hour.",
    ];
    assert_eq!(misjudged(&acting, true), Vec::<&str>::new());
}
