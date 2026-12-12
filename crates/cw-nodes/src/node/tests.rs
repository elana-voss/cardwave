//! The node's reading (spec 5's table, spec 7's mends): what is read whole,
//! what is mended and recorded, and the three refusals.

use serde_json::{Value as Json, json};

use super::testing::{chat, over, written};
use super::*;
use crate::state::{Emotion, Target};

/// A node of only a text and `with`'s parts, read in `chat()`.
fn read(with: Json) -> (Node, Vec<Mend>) {
    let node = over(json!({ "text": "Rain starts." }), with);
    Node::read_mended(&node, &chat()).expect("mended, not refused")
}

fn refused(written: Json) -> NodeRefusal {
    Node::read(&written, &chat()).expect_err("refused")
}

fn unreadable(part: &str) -> Mend {
    Mend::Unreadable { part: part.into() }
}

fn limited(part: &str) -> Mend {
    Mend::Limited { part: part.into() }
}

fn left_out(mends: &[Mend]) -> Vec<&str> {
    let parts = mends.iter().filter_map(|mend| match mend {
        Mend::LeftOut { part, .. } => Some(part.as_str()),
        _ => None,
    });
    parts.collect()
}

/// A number part of `node` by its name.
fn number(node: &Node, part: &str) -> f64 {
    match part {
        "chance" => node.chance(),
        "wait" => f64::from(node.wait()),
        "rest" => f64::from(node.rest()),
        "lasting" => f64::from(node.lasting()),
        "lifetime" => f64::from(node.lifetime()),
        _ => panic!("no number part {part}"),
    }
}

#[test]
fn the_spec_example_is_read_whole_and_invented() {
    let (node, mends) = Node::read_mended(&written(json!({})), &chat()).unwrap();
    assert!(mends.is_empty(), "{mends:?}");
    assert_eq!(
        (node.name(), node.origin(), node.kind(), node.chance()),
        ("knock_at_the_door", Origin::Invented, Kind::Event, 0.25)
    );
    assert_eq!(
        (
            node.wait(),
            node.rest(),
            node.lasting(),
            node.lifetime(),
            node.scope()
        ),
        (2, 0, 1, 12, Scope::Scene)
    );
    assert_eq!(node.condition().written(), "chat.time == \"night\"");
    assert_eq!(
        node.effects(),
        &Effects {
            changes: vec![
                Change::Value {
                    character: "3".into(),
                    target: Target::Emotion(Emotion::Fear),
                    by: 0.2
                },
                Change::Flag {
                    character: None,
                    name: "visitor_outside".into(),
                    value: Value::YesNo(true)
                },
                Change::Know {
                    character: "3".into(),
                    topic: "visitor".into(),
                    value: Value::Text("unknown".into()),
                    sure: 0.3
                },
                Change::Event {
                    line: "A stranger knocked at night.".into(),
                    weight: 0.6
                },
            ],
            goal: Some("Find out who is at the door without opening it.".into()),
            phase: Some(Phase::Action),
            scene_change: false,
        }
    );
}

#[test]
fn each_part_missing_takes_its_usual_value_unmended() {
    let (node, mends) = read(json!({}));
    assert!(mends.is_empty(), "{mends:?}");
    assert_eq!(
        (node.name(), node.kind(), node.chance()),
        ("", Kind::Event, 0.5)
    );
    assert_eq!(
        (
            node.wait(),
            node.rest(),
            node.lasting(),
            node.lifetime(),
            node.scope()
        ),
        (1, 0, 0, 12, Scope::Scene)
    );
    assert_eq!(node.condition().written(), "");
    assert_eq!(node.effects(), &Effects::default());
    assert!(node.follow_ups().is_empty());
}

#[test]
fn each_part_null_or_blank_takes_its_usual_value_unmended() {
    let parts = [
        "name",
        "kind",
        "chance",
        "wait",
        "rest",
        "lasting",
        "lifetime",
        "scope",
        "effects",
        "follow_ups",
    ];
    let usual = read(json!({})).0;
    for part in parts {
        for given in [json!(null), json!(""), json!("  ")] {
            let (node, mends) = read(json!({ part: given }));
            assert_eq!(mends, [], "{part} {given}");
            assert_eq!(node, usual, "{part} {given}");
        }
    }
    let (node, mends) = read(json!({ "condition": null }));
    assert_eq!((node.condition().written(), mends), ("", vec![]));
}

#[test]
fn a_part_of_the_wrong_type_takes_its_usual_value_as_a_mend() {
    let (node, mends) = read(json!({ "wait": "3", "name": 7, "kind": 2 }));
    assert_eq!(
        (node.wait(), node.name(), node.kind()),
        (1, "", Kind::Event)
    );
    assert_eq!(
        mends,
        [unreadable("name"), unreadable("kind"), unreadable("wait")]
    );
}

#[test]
fn each_end_is_kept_and_one_past_it_is_set_to_it_as_a_mend() {
    // (part, given, read as, mended); a long lifetime keeps wait's ends whole.
    let cases = [
        ("chance", 0.05, 0.05, false),
        ("chance", 1.0, 1.0, false),
        ("chance", 0.04, 0.05, true),
        ("chance", 1.01, 1.0, true),
        ("wait", 1.0, 1.0, false),
        ("wait", 20.0, 20.0, false),
        ("wait", 0.0, 1.0, true),
        ("wait", 21.0, 20.0, true),
        ("rest", 0.0, 0.0, false),
        ("rest", 2.0, 2.0, false),
        ("rest", 20.0, 20.0, false),
        ("rest", -1.0, 0.0, true),
        ("rest", 21.0, 20.0, true),
        ("lasting", 0.0, 0.0, false),
        ("lasting", 3.0, 3.0, false),
        ("lasting", -1.0, 0.0, true),
        ("lasting", 4.0, 3.0, true),
        ("lifetime", 30.0, 30.0, false),
        ("lifetime", 31.0, 30.0, true),
    ];
    for (part, given, want, mended) in cases {
        let mut with = json!({ "lifetime": 30 });
        with[part] = json!(given);
        let (node, mends) = read(with);
        assert_eq!(number(&node, part), want, "{part} {given}");
        let want_mends = if mended { vec![limited(part)] } else { vec![] };
        assert_eq!(mends, want_mends, "{part} {given}");
    }
}

#[test]
fn a_lifetime_at_or_below_its_lower_end_is_raised_to_wait_plus_3() {
    for given in [1, 0, -1] {
        let (node, mends) = read(json!({ "lifetime": given }));
        assert_eq!(node.lifetime(), 4, "{given}");
        assert!(mends.contains(&limited("lifetime")), "{given}");
    }
}

#[test]
fn a_lifetime_below_wait_plus_3_is_raised_to_it() {
    let (node, mends) = read(json!({ "wait": 5, "lifetime": 7 }));
    assert_eq!(node.lifetime(), 8);
    assert_eq!(mends, [limited("lifetime")]);
    let (node, mends) = read(json!({ "wait": 5, "lifetime": 8 }));
    assert_eq!((node.lifetime(), mends), (8, vec![]));
}

#[test]
fn a_rest_of_1_becomes_2() {
    let (node, mends) = read(json!({ "rest": 1 }));
    assert_eq!((node.rest(), mends), (2, vec![limited("rest")]));
}

#[test]
fn a_fraction_of_a_turn_is_rounded() {
    let (node, mends) = read(json!({ "wait": 3.5, "lasting": 1.2 }));
    assert_eq!((node.wait(), node.lasting(), mends), (4, 1, vec![]));
}

#[test]
fn a_wrong_word_for_kind_or_scope_takes_the_usual_one() {
    let (node, mends) = read(json!({ "kind": "story", "scope": "phase" }));
    assert_eq!((node.kind(), node.scope()), (Kind::Event, Scope::Scene));
    let unknown = |part: &str, given: &str| Mend::Unknown {
        part: part.into(),
        given: given.into(),
    };
    assert_eq!(mends, [unknown("kind", "story"), unknown("scope", "phase")]);
    let (node, mends) = read(json!({ "scope": "once" }));
    assert_eq!(
        (node.scope(), mends),
        (Scope::Scene, vec![unknown("scope", "once")])
    );
    let (node, mends) = read(json!({ "kind": "pause", "scope": "chat" }));
    assert_eq!(
        (node.kind(), node.scope(), mends),
        (Kind::Pause, Scope::Chat, vec![])
    );
}

#[test]
fn a_name_that_is_no_name_is_left_for_the_pool_to_give() {
    let (node, mends) = read(json!({ "name": "two words" }));
    assert_eq!((node.name(), mends), ("", vec![unreadable("name")]));
}

#[test]
fn an_empty_phase_sets_none_and_an_unknown_one_is_left_out() {
    let (node, mends) = read(json!({ "effects": { "phase": "", "goal": "Hide." } }));
    assert_eq!((node.effects().phase, mends), (None, vec![]));
    let (node, mends) = read(json!({ "effects": { "phase": "climax", "goal": "Hide." } }));
    assert_eq!(node.effects().phase, None);
    assert_eq!(node.effects().goal.as_deref(), Some("Hide."));
    assert_eq!(left_out(&mends), ["effects.phase"]);
}

#[test]
fn an_event_of_blank_text_or_effects_null_are_missing_unmended() {
    for text in ["", "  "] {
        let (node, mends) = read(json!({ "effects": {
            "event": { "text": text, "weight": 0.5 },
            "values": null, "goal": null, "phase": null, "scene_change": null
        } }));
        assert_eq!(
            (node.effects(), mends),
            (&Effects::default(), vec![]),
            "{text:?}"
        );
    }
}

#[test]
fn an_effect_of_the_wrong_type_is_left_out_as_a_mend() {
    let (node, mends) = read(json!({ "effects": {
        "values": 3, "flags": {}, "goal": 5, "phase": 3, "scene_change": "true"
    } }));
    assert_eq!(node.effects(), &Effects::default());
    assert_eq!(
        left_out(&mends),
        [
            "effects.values",
            "effects.flags",
            "effects.goal",
            "effects.phase",
            "effects.scene_change"
        ]
    );
}

#[test]
fn an_effect_that_cannot_be_read_is_left_out_and_the_node_stays() {
    let (node, mends) = read(json!({ "effects": {
        "values": [
            { "path": "character.3.flag.door", "change": 0.1 },
            { "path": "character.4.body.pain", "change": 0.1 },
            { "path": "character.3.body.pain", "change": 0.1 }
        ],
        "flags": [ { "path": "character.4.flag.door", "value": true } ],
        "knows": [ { "character": 4, "topic": "door", "value": 1, "sure": 1 } ],
        "event": "no object"
    } }));
    assert_eq!(node.effects().changes.len(), 1);
    assert_eq!(
        left_out(&mends),
        [
            "effects.values.0",
            "effects.values.1",
            "effects.flags.0",
            "effects.knows.0",
            "effects.event"
        ]
    );
}

#[test]
fn only_a_node_without_text_or_with_an_unreadable_condition_is_refused() {
    assert_eq!(refused(json!("a knock")), NodeRefusal::NotAnObject);
    for text in [json!(null), json!(""), json!("  "), json!(3)] {
        let refusal = refused(written(json!({ "text": text })));
        assert_eq!(refusal, NodeRefusal::NoText, "{text}");
    }
    let mut no_text = written(json!({}));
    no_text.as_object_mut().map(|node| node.remove("text"));
    assert_eq!(refused(no_text), NodeRefusal::NoText);
    assert!(matches!(
        refused(written(json!({ "condition": "fear >" }))),
        NodeRefusal::Condition(_)
    ));
    assert_eq!(
        refused(written(
            json!({ "condition": "character.4.emotion.fear > 0.1" })
        )),
        NodeRefusal::Condition(Refusal::NoCharacter("4".into()))
    );
    assert_eq!(
        refused(written(json!({ "condition": 5 }))),
        NodeRefusal::ConditionNotAText
    );
}

#[test]
fn a_long_text_is_cut_at_a_word_within_300_characters() {
    let (node, _) = read(json!({ "text": "knock ".repeat(80) }));
    assert!(node.text().chars().count() <= 300);
    assert!(node.text().ends_with("knock"));
}

#[test]
fn follow_ups_over_2_deeper_or_without_text_are_left_out_the_parent_stays() {
    let deeper = json!({ "text": "Deeper." });
    let child = json!({ "text": "Child.", "follow_ups": [ { "text": "Grandchild.", "follow_ups": [ deeper ] } ] });
    let (node, mends) = read(json!({
        "name": "parent",
        "follow_ups": [ child, { "name": "" , "text": "" }, { "text": "Third." } ]
    }));
    let names: Vec<&str> = node.follow_ups().iter().map(Node::name).collect();
    assert_eq!(names, ["parent_1"]);
    assert_eq!(node.follow_ups()[0].follow_ups()[0].name(), "parent_1_1");
    assert_eq!(
        left_out(&mends),
        [
            "follow_ups.0.follow_ups.0.follow_ups.0",
            "follow_ups.1",
            "follow_ups.2"
        ]
    );
}

#[test]
fn a_follow_ups_mends_are_named_under_it_and_its_name_given_after_its_parent() {
    let (node, mends) = read(json!({
        "name": "parent",
        "follow_ups": [ { "text": "One." }, { "name": "own", "text": "Two.", "wait": 0 } ]
    }));
    let names: Vec<&str> = node.follow_ups().iter().map(Node::name).collect();
    assert_eq!(names, ["parent_1", "own"]);
    assert_eq!(mends, [limited("follow_ups.1.wait")]);
    let (nameless, _) = read(json!({ "follow_ups": [ { "text": "One." } ] }));
    assert_eq!(nameless.follow_ups()[0].name(), "");
}

#[test]
fn a_node_names_a_character_through_condition_effects_or_follow_ups() {
    let mut state = chat();
    state.join("5");
    let read = |with: Json| Node::read(&written(with), &state).unwrap();
    let plain = json!({ "condition": "", "effects": {} });
    assert!(!read(plain.clone()).names("5"));
    assert!(read(json!({ "condition": "character.5.body.pain > 0.1", "effects": {} })).names("5"));
    assert!(
        read(json!({ "condition": "", "effects": { "flags": [ { "path": "character.5.flag.x", "value": 1 } ] } }))
            .names("5")
    );
    let follow_up = written(
        json!({ "name": "next", "condition": "character.5.body.pain > 0.1", "effects": {} }),
    );
    assert!(read(json!({ "condition": "", "effects": {}, "follow_ups": [follow_up] })).names("5"));
}

#[test]
fn a_node_read_back_by_serde_holds_no_condition_until_read_again() {
    let mut state = chat();
    state.set_scene(crate::Scene::new(
        "the inn",
        Some(crate::TimeOfDay::Night),
        Vec::new(),
        Vec::new(),
    ));
    let read = Node::read(&written(json!({})), &state).expect("read");
    assert!(read.condition().holds(&state));
    let mut back: Node = serde_json::from_value(serde_json::to_value(&read).unwrap()).unwrap();
    assert!(!back.condition().holds(&state));
    back.read_again(&state).unwrap();
    assert!(back.condition().holds(&state));
}
