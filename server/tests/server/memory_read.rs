//! The memories a reply was given, kept with it as sent (`chats::save_read`):
//! the lines of its prompt's memory note, none where it had none; a continued
//! reply's of both its builds, each once; a build without a note clears them.
//! Which lines are memories is the system's (`Remembers::read`). The stand-in
//! provider is `common/memory.rs`'s `Fake`.

use crate::common::memory::{Fake, NOTHING, chat, fill, remembered, reply, say, setup};
use crate::common::server::{Server, start};
use cw_chat::chats::messages::Storage;
use cw_chat::memory;
use serde_json::{Value, json};

/// What the helper finds of the sister: a fact and an event.
const SISTER: &str = "PRESENT: Mira, Guest\nFACTS:\nuser | sister | The user's sister is called Ana | personal | Mira, Guest | current\nEVENTS:\nThe user said Ana comes tonight | Ana visits | Mira waits | Mira, Guest | personal";

/// The memories read that the chat's view shows on the message `id`.
async fn read_of(server: &Server, chat: &str, id: i64) -> Value {
    let (_, view) = server.get(chat).await;
    let messages = view["messages"].as_array().unwrap();
    let shown = messages.iter().find(|m| m["id"] == id).unwrap();
    shown["read"].clone()
}

#[tokio::test]
async fn a_reply_keeps_the_memories_it_was_given_and_a_continue_adds_its_own_once() {
    let server = start().await;
    let fake = Fake::start().await;
    setup(&server, &fake).await;
    let chat = chat(&server).await;
    let mut socket = server.listen().await;

    fill(&server, &chat, 18).await;
    say(&server, &chat, "My sister Ana is coming tonight.").await;
    fake.finds(SISTER);
    let (first, _) = reply(&server, &fake, &mut socket, &chat, json!({})).await;
    remembered(&mut socket).await;
    // Nothing was remembered before it: it was given no memory.
    assert_eq!(read_of(&server, &chat, first).await, json!([]));

    fake.finds(NOTHING);
    say(&server, &chat, "Will you like her?").await;
    let (later, _) = reply(&server, &fake, &mut socket, &chat, json!({})).await;
    let given = [
        "The user's sister is called Ana",
        "The user said Ana comes tonight (cause: Ana visits; result: Mira waits)",
    ];
    assert_eq!(read_of(&server, &chat, later).await, json!(given));

    // A continue adds what its own build was given after those kept, each once.
    let db = server.db();
    db.with(|conn| {
        conn.execute(
            "update messages set memories_read = '[\"day 2: Mira lit the lamp\"]' where id = ?1",
            [later],
        )
    })
    .unwrap();
    let (continued, _) = reply(
        &server,
        &fake,
        &mut socket,
        &chat,
        json!({ "continue": true }),
    )
    .await;
    assert_eq!(continued, later);
    assert_eq!(
        read_of(&server, &chat, later).await,
        json!(["day 2: Mira lit the lamp", given[0], given[1]])
    );

    // A build without a memory note clears them.
    let user: i64 = db
        .with(|conn| {
            conn.query_row(
                "select c.user_id from messages m join chats c on c.id = m.chat_id where m.id = ?1",
                [later],
                |row| row.get(0),
            )
        })
        .unwrap();
    db.keep_read(user, later, &[], false).unwrap();
    assert_eq!(read_of(&server, &chat, later).await, json!([]));
}

#[test]
fn a_notes_memories_are_its_lines_as_sent_without_their_mark() {
    let note = "Known:\n- day 3: The user has a dog called Max\n- no longer (ended day 2): Mira is ill\nEarlier:\n- The user said hello";
    assert_eq!(
        memory::system().read(note),
        [
            "day 3: The user has a dog called Max",
            "no longer (ended day 2): Mira is ill",
            "The user said hello"
        ]
    );
}
