//! The pictures of a chat in its prompt: the newest message with pictures sends
//! them whole, an older one each as the app's note of its description; to a
//! model that sees none, each goes as its description.

use cw_prompt::builder::{BuiltPrompt, PromptRequest, SegmentKind, build};
use cw_prompt::{
    Character, ChatMessage, ChatState, Picture, PromptMessage, Role, Variables, pictures_whole,
};

/// One token per character, so budgets in the tests are easy to follow.
fn chars(text: &str) -> usize {
    text.chars().count()
}

fn request(character: &Character, context_size: usize) -> PromptRequest<'_> {
    PromptRequest {
        count_tokens: &chars,
        ..PromptRequest::new(character, context_size)
    }
}

fn run(req: &PromptRequest<'_>, chat: &mut ChatState) -> BuiltPrompt {
    build(req, chat, &mut Variables::new())
}

/// A chat with the given messages, user and assistant taking turns.
fn chat(lines: &[&str]) -> ChatState {
    let mut chat = ChatState::default();
    for (n, line) in lines.iter().enumerate() {
        let role = if n % 2 == 0 {
            Role::User
        } else {
            Role::Assistant
        };
        chat.messages
            .push(ChatMessage::new(n.to_string(), role, *line));
    }
    chat
}

/// Gives the chat's `at`th message pictures, each with its description or none.
fn pictured(chat: &mut ChatState, at: usize, described: &[Option<&str>]) {
    let message = &mut chat.messages[at];
    message.pictures = (described.iter().enumerate())
        .map(|(n, described)| Picture {
            id: (at * 10 + n) as i64,
            url: Some(format!("data:image/png;base64,{at}{n}")),
            description: described.map(String::from),
        })
        .collect();
}

fn note(description: &str) -> String {
    format!("[The app showed a picture here: {description}]")
}

fn sent(role: Role, content: &str, pictures: &[&str]) -> PromptMessage {
    PromptMessage {
        pictures: pictures.iter().map(|p| p.to_string()).collect(),
        ..PromptMessage::new(role, content)
    }
}

/// A picture costs the context `PICTURE_TOKENS` besides its message's words, and a
/// message of pictures alone is sent without a text part.
#[test]
fn a_messages_pictures_count_against_the_context_and_go_without_an_empty_text() {
    let card = Character::default();
    let line = "b".repeat(30);
    let mut one = chat(&["a", &line]);
    pictured(&mut one, 0, &[None]);
    let prompt = run(&request(&card, 1_350), &mut one);
    assert_eq!(prompt.messages.len(), 2);
    let prompt = run(&request(&card, 1_000), &mut one);
    assert_eq!(
        prompt.messages,
        [PromptMessage::new(Role::Assistant, &line)]
    );
}

/// The pictures whose files are read for a prompt; for a model that sees none, none.
#[test]
fn a_prompt_needs_the_files_of_the_pictures_it_sends_whole() {
    let mut two = chat(&["see", "nice", "and this", "fine"]);
    pictured(&mut two, 0, &[Some("a red lamp"), None]);
    pictured(&mut two, 2, &[Some("a cat"), None]);
    assert_eq!(pictures_whole(&two.messages, false), [1, 20, 21]);
    assert_eq!(pictures_whole(&two.messages, true), []);
}

/// A picture to go whole whose file is gone goes as its description, or not at all.
#[test]
fn a_picture_without_its_file_is_never_sent_empty() {
    let card = Character::default();
    let mut one = chat(&["see"]);
    pictured(&mut one, 0, &[Some("a cat"), None]);
    for picture in &mut one.messages[0].pictures {
        picture.url = None;
    }
    let prompt = run(&request(&card, 10_000), &mut one);
    let told = format!("see\n\n{}", note("a cat"));
    assert_eq!(prompt.messages, [sent(Role::User, &told, &[])]);
}

#[test]
fn the_newest_messages_pictures_go_whole_and_older_ones_as_their_descriptions() {
    let card = Character::default();
    let mut two = chat(&["see", "nice", "and these"]);
    pictured(&mut two, 0, &[Some("a red lamp"), None]);
    pictured(&mut two, 2, &[Some("a cat"), Some("a dog")]);
    let prompt = run(&request(&card, 10_000), &mut two);
    let told = format!("see\n\n{}", note("a red lamp"));
    assert_eq!(
        prompt.messages,
        [
            sent(Role::User, &told, &["data:image/png;base64,01"]),
            sent(Role::Assistant, "nice", &[]),
            sent(
                Role::User,
                "and these",
                &["data:image/png;base64,20", "data:image/png;base64,21"]
            ),
        ]
    );
}

#[test]
fn a_description_is_sent_as_written_and_counted_against_the_context() {
    let card = Character::default();
    let mut two = chat(&["{{user}} here", "ok", "more"]);
    two.persona_name = "Ann".into();
    pictured(&mut two, 0, &[Some("{{user}} waves")]);
    pictured(&mut two, 2, &[None]);
    let prompt = run(&request(&card, 10_000), &mut two);
    let told = note("{{user}} waves");
    // After the persona's system message.
    assert_eq!(prompt.messages[1].content, format!("Ann here\n\n{told}"));
    let history = prompt
        .breakdown
        .segments
        .iter()
        .find(|s| s.kind == SegmentKind::History)
        .unwrap();
    assert_eq!(
        history.tokens,
        chars("Ann here") + chars(&told) + chars("ok")
    );
    // The stored count stays the words'.
    assert_eq!(two.messages[0].token_count, Some(chars("Ann here")));
}

#[test]
fn a_model_that_sees_none_gets_every_picture_as_its_description() {
    let card = Character::default();
    let mut two = chat(&["see", "nice", ""]);
    pictured(&mut two, 0, &[Some("a red lamp"), None]);
    pictured(&mut two, 2, &[Some("a cat")]);
    let prompt = run(
        &PromptRequest {
            blind: true,
            ..request(&card, 10_000)
        },
        &mut two,
    );
    assert_eq!(
        prompt.messages,
        [
            sent(Role::User, &format!("see\n\n{}", note("a red lamp")), &[]),
            sent(Role::Assistant, "nice", &[]),
            sent(Role::User, &note("a cat"), &[]),
        ]
    );
}

#[test]
fn a_message_of_pictures_alone_none_described_sends_nothing_to_a_model_that_sees_none() {
    let card = Character::default();
    let mut two = chat(&["", "nice", "more"]);
    pictured(&mut two, 0, &[None]);
    let prompt = run(
        &PromptRequest {
            blind: true,
            ..request(&card, 10_000)
        },
        &mut two,
    );
    assert_eq!(
        prompt.messages,
        [
            sent(Role::Assistant, "nice", &[]),
            sent(Role::User, "more", &[]),
        ]
    );
}
