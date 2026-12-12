use super::*;
use crate::Call;

fn tool_turn() -> Message {
    Message::Assistant(Turn {
        text: String::new(),
        thinking: Vec::new(),
        calls: vec![Call {
            id: "call_1".into(),
            name: "roll".into(),
            arguments: "{}".into(),
        }],
    })
}

#[test]
fn the_strict_order_has_one_system_message_then_turns_in_turn() {
    let prompt = vec![
        Message::system("<description>A sailor.</description>"),
        Message::system("<main>Write well.</main>"),
        Message::assistant("Ahoy."),
        Message::User {
            text: "Hi.".into(),
            pictures: vec!["data:image/png;base64,AA==".into()],
        },
        Message::system("<depth_prompt>Stay calm.</depth_prompt>"),
        Message::user("   "),
        Message::assistant("Calm."),
        tool_turn(),
        Message::Tool {
            call_id: "call_1".into(),
            text: "4".into(),
        },
        Message::system("<post_history_instructions>Be brief.</post_history_instructions>"),
    ];
    let (ordered, marks) = strict(&prompt, &[1, 4, 5, 9]);
    let opening = vec![
        Message::system("<description>A sailor.</description>\n\n<main>Write well.</main>"),
        Message::user(OPENING),
        Message::assistant("Ahoy."),
        Message::User {
            text: "Hi.\n\n<depth_prompt>Stay calm.</depth_prompt>".into(),
            pictures: vec!["data:image/png;base64,AA==".into()],
        },
    ];
    assert_eq!(ordered[..4], opening);
    let Message::Assistant(joined) = &ordered[4] else {
        panic!("the model's two turns are one: {ordered:?}");
    };
    assert_eq!((joined.text.as_str(), joined.calls.len()), ("Calm.", 1));
    assert!(matches!(&ordered[5], Message::Tool { text, .. } if text == "4"));
    assert_eq!(
        ordered[6],
        Message::user("<post_history_instructions>Be brief.</post_history_instructions>")
    );
    assert_eq!(ordered.len(), 7);
    assert_eq!(
        marks,
        vec![0, 3, 6],
        "each mark on the message holding its own"
    );
}

#[test]
fn a_prompt_of_system_messages_alone_sends_its_last_as_the_user_s_turn() {
    let prompt = vec![
        Message::system("<main>Write well.</main>"),
        Message::system("<scenario>At sea.</scenario>"),
        Message::system(" "),
        Message::user(""),
    ];
    let places = places(&prompt);
    assert_eq!(
        places,
        vec![Place::System, Place::User, Place::System, Place::User]
    );
    let (ordered, _) = strict(&prompt, &[]);
    assert_eq!(
        ordered,
        vec![
            Message::system("<main>Write well.</main>"),
            Message::user("<scenario>At sea.</scenario>"),
        ]
    );
}
