//! NODES in a reply's path (243g, docs/nodes-spec.md sections 3, 8 and 16):
//! which replies take a turn, the block before the newest message, "Sent to
//! the AI"'s line, the state kept whatever the reply's end (none where it
//! fails before its call), Continue's kept
//! block, several characters, one joined or gone, the event to the page, and a
//! block too long to fit, kept nowhere.
//! The tests keep a state on a message directly (`plant`, `plant_played`), as the store's
//! `keep_nodes` would, changed through its JSON (`through_json`); the
//! director's call (243h, `nodes_director.rs`) is answered with no change by
//! `started`, the request waiting on it, and counted where none may be made. The fake
//! provider is `common::streamed`'s (the memory's `common::memory` where a
//! memory note is needed).
//! Traps: a state is found up the branch from the message the reply follows;
//! a character is named in the state by its `chat_characters.id`.

use crate::common::director::{GOAL, director_asked};
use crate::common::memory::{self, Fake, NOTHING, card_in_modes, chat_of, fill, remembered, say};
use crate::common::server::{Server, Socket, event, start};
use crate::common::streamed::*;
use crate::common::{self, card_file, cast};
use cw_chat::nodes::{self, ChatDial, Storage as _};
use cw_nodes::{Dial, Dice, Emotion, Kept, Node, Pool, Rhythm, Run, State, Target};
use reqwest::Method;
use serde_json::{Value, json};

/// How the block begins (`cw-nodes` block.rs).
const NOTES: &str = "[Story director]";
pub(crate) const WRITTEN: &str = "The causeway floods.";
/// The lasting text `plant` keeps.
const LASTS: &str = "Rain drums on the roof.";

pub(crate) async fn director_on(server: &Server) {
    let on = json!({ "experimental": { "appeared": true, "nodes": true, "show_nodes": false } });
    assert_eq!(server.patch("/api/settings", on).await.0, 200);
}

/// The chat's owner and number, from its address.
pub(crate) fn ids(server: &Server, chat: &str) -> (i64, i64) {
    let chat_id: i64 = chat.rsplit('/').next().unwrap().parse().unwrap();
    let user = (server.db())
        .with(|conn| {
            let owner = "select user_id from chats where id = ?1";
            conn.query_row(owner, [chat_id], |row| row.get(0))
        })
        .unwrap();
    (user, chat_id)
}

/// Keeps a state on `message` as a director's turn would: the goal `GOAL`,
/// the lasting text `LASTS` in the pool, then `change`'s.
pub(crate) fn plant(
    server: &Server,
    chat: &str,
    message: i64,
    change: impl FnOnce(&mut State, &mut Pool),
) {
    plant_played(server, chat, message, |played| {
        change(&mut played.kept.state, &mut played.kept.pool)
    });
}

/// `plant`, `change` given the whole turn played (its record, block and answer).
pub(crate) fn plant_played(
    server: &Server,
    chat: &str,
    message: i64,
    change: impl FnOnce(&mut nodes::Played),
) {
    let (db, (user, chat_id)) = (server.db(), ids(server, chat));
    let mut start = nodes::start_of(&db, user, chat_id, Some(message)).unwrap();
    start.run = Run::Director;
    let mut played = nodes::play(
        start,
        None,
        (Dial::Balanced, Rhythm::Every1),
        &mut Dice::seeded(1),
    );
    through_json(&mut played.kept.state, |json| json["goal"] = json!(GOAL));
    let turn = played.kept.state.turn();
    lasts(&mut played.kept.pool, &played.kept.state, (LASTS, turn));
    change(&mut played);
    // Kept as a turn from the chat's start, where none is in force.
    played.from = None;
    assert!(nodes::keep(&db, user, chat_id, message, None, &played).unwrap());
}

/// Puts `text` into `pool`'s lasting texts as fired on turn `fired_on`, for
/// ten turns more, through the pool's stored JSON (firing is the crate's own).
fn lasts(pool: &mut Pool, state: &State, (text, fired_on): (&str, u64)) {
    let mut json = serde_json::to_value(&*pool).unwrap();
    let text = json!({
        "name": format!("lasting_{}", pool.texts().len()), "kind": "event", "text": text,
        "scope": "chat", "fired_on": fired_on, "left": 10,
    });
    json["texts"].as_array_mut().unwrap().push(text);
    *pool = Pool::from_stored(json, state).unwrap();
}

/// The character numbered `id` feels `emotion` strongly.
fn feels(state: &mut State, id: i64, emotion: Emotion) {
    let id = id.to_string();
    assert!(
        state.character(&id).is_some(),
        "character {id} in the state"
    );
    through_json(state, |json| {
        json["characters"][&id]["emotions"][emotion as usize] = json!(0.95);
    });
}

/// Changes `state` through its stored JSON (its setters are the crate's own,
/// the app changing it only through nodes and the director).
fn through_json(state: &mut State, edit: impl FnOnce(&mut Value)) {
    let mut json = serde_json::to_value(&*state).unwrap();
    edit(&mut json);
    *state = serde_json::from_value(json).unwrap();
}

fn feeling(kept: &Kept, id: i64, emotion: Emotion) -> f64 {
    let character = kept.state.character(&id.to_string()).unwrap();
    character.value(Target::Emotion(emotion))
}

/// The turn kept on the reply `message`, none where none was.
pub(crate) fn kept(server: &Server, message: i64) -> Option<Kept> {
    let json = server.db().nodes_kept(message).unwrap();
    json.map(|json| Kept::from_json(&json).unwrap())
}

/// Sets the chat's dial to `dial` and its rhythm to `rhythm`, as its page would.
pub(crate) fn set_dial(server: &Server, chat: &str, dial: ChatDial, rhythm: Rhythm) {
    let (user, chat_id) = ids(server, chat);
    nodes::set_dial(&server.db(), user, chat_id, dial, rhythm).unwrap();
}

/// The block in a prompt, a system message of its own; none where it has none.
pub(crate) fn block_of(prompt: &Value) -> Option<String> {
    let messages = prompt.as_array().unwrap();
    let block = messages.iter().find(|message| {
        let text = message["content"].as_str().unwrap_or_default();
        text.starts_with(NOTES)
    })?;
    assert_eq!(block["role"], "system", "{prompt}");
    Some(block["content"].as_str().unwrap().to_string())
}

/// A prompt without its block.
fn without_block(prompt: &Value) -> Value {
    let messages = prompt.as_array().unwrap().iter();
    let kept = messages.filter(|message| !message["content"].as_str().unwrap().starts_with(NOTES));
    Value::Array(kept.cloned().collect())
}

/// The chat's character at `at` in its view: its number and name.
pub(crate) async fn character(server: &Server, chat: &str, at: usize) -> (i64, String) {
    let character = &server.get(chat).await.1["characters"][at];
    let name = character["name"].as_str().unwrap().to_string();
    (character["id"].as_i64().unwrap(), name)
}

pub(crate) async fn newest_id(server: &Server, chat: &str) -> i64 {
    server.newest(chat).await["id"].as_i64().unwrap()
}

/// Waits for the end of a reply.
pub(crate) async fn ended(socket: &mut Socket) -> Value {
    loop {
        let event = event(socket).await;
        if event["type"] == "reply_ended" {
            return event;
        }
    }
}

/// Has a reply written as `how` asks, to its end. Answers its message's
/// number and its prompt.
async fn turn(
    parts: (&Server, &mut Provider, &mut Socket),
    chat: &str,
    how: Value,
) -> (i64, Value) {
    let (message, prompt, _) = counted_turn(parts, chat, how).await;
    (message, prompt)
}

/// `turn`'s, with the number of the director's calls it made.
async fn counted_turn(
    (server, provider, socket): (&Server, &mut Provider, &mut Socket),
    chat: &str,
    how: Value,
) -> (i64, Value, usize) {
    let (message, asked, calls) = started(server, provider, chat, how).await;
    let prompt = asked.body["messages"].clone();
    answers(asked, WRITTEN);
    ended(socket).await;
    (message["id"].as_i64().unwrap(), prompt, calls)
}

/// Asks for a reply as `how` asks, the director's calls answered with
/// `director_asked`'s while the request waits on them (the call comes before
/// the reply's message is answered). Answers the message, the reply's request
/// and the number of the director's calls answered.
pub(crate) async fn started(
    server: &Server,
    provider: &mut Provider,
    chat: &str,
    how: Value,
) -> (Value, Asked, usize) {
    let answering = async {
        let mut calls = 0;
        let mut asked = provider.next_reply().await;
        while let Some(answer) = director_asked(&asked.body) {
            answers(asked, answer);
            calls += 1;
            asked = provider.next_reply().await;
        }
        (asked, calls)
    };
    let ((status, message), (asked, calls)) = tokio::join!(generate(server, chat, how), answering);
    assert_eq!(status, 202, "{message}");
    (message, asked, calls)
}

/// Starts the server and the fake provider, the story director on.
pub(crate) async fn directing() -> (Server, Provider, Socket) {
    let server = start().await;
    let provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    director_on(&server).await;
    let socket = server.listen().await;
    (server, provider, socket)
}

/// A chat with Mira in which the user asked something, a state in force on
/// the user's message in which Mira is afraid.
pub(crate) async fn directed() -> (Server, Provider, Socket, String) {
    let (server, provider, socket) = directing().await;
    let chat = chat(&server).await;
    let (mira, _) = character(&server, &chat, 0).await;
    let asked = newest_id(&server, &chat).await;
    plant(&server, &chat, asked, |state, _| {
        feels(state, mira, Emotion::Fear)
    });
    (server, provider, socket, chat)
}

/// A chat of Mira (Roleplay, Assistant, Companion) set up as `directed`'s.
async fn modal() -> (Server, Provider, Socket, String) {
    let (server, provider, socket) = directing().await;
    let card = card_in_modes(&server, &["Roleplay", "Assistant", "Companion"]).await;
    let chat = chat_of(&server, &[(&card, "mira")]).await;
    say(&server, &chat, "Why tonight?").await;
    let asked = newest_id(&server, &chat).await;
    plant(&server, &chat, asked, |_, _| {});
    (server, provider, socket, chat)
}

/// A chat of Mira and Odd (`cast::of_three`) in which the user said
/// something: its address and the two characters' numbers and names.
pub(crate) async fn of_two(server: &Server) -> (String, [(i64, String); 2]) {
    let (_, version) = server.add_card(cast::of_three(), true).await;
    let view = server
        .chat_with(&[(version, "mira"), (version, "odd")], 0)
        .await;
    let chat = format!("/api/chats/{}", view["chat"]["id"]);
    say(server, &chat, "Well?").await;
    let both = [
        character(server, &chat, 0).await,
        character(server, &chat, 1).await,
    ];
    (chat, both)
}

/// A reply asked as `how` takes no turn: no director's call, no block,
/// nothing kept.
async fn takes_no_turn(
    (server, provider, socket): (&Server, &mut Provider, &mut Socket),
    chat: &str,
) {
    let (reply, prompt, calls) = counted_turn((server, provider, socket), chat, json!({})).await;
    assert_eq!(calls, 0, "the director was asked");
    assert_eq!(block_of(&prompt), None, "{prompt}");
    assert!(kept(server, reply).is_none());
}

#[tokio::test]
async fn a_sent_message_is_answered_with_the_block_and_its_turn_kept() {
    let (server, mut provider, mut socket, chat) = directed().await;
    let (reply, prompt) = turn((&server, &mut provider, &mut socket), &chat, json!({})).await;
    let block = block_of(&prompt).expect("a block");
    assert!(block.contains(&format!("- {LASTS}")), "{block}");
    // Spec 8: nothing else of the state, neither the goal nor the values.
    assert!(
        !block.contains(GOAL) && !block.contains("afraid"),
        "{block}"
    );
    assert_eq!(kept(&server, reply).unwrap().block, block);
}

#[tokio::test]
async fn generate_reply_takes_a_turn_from_the_reply_before() {
    let (server, mut provider, mut socket, chat) = directed().await;
    let links = (&server, &mut provider, &mut socket);
    let (first, _) = turn(links, &chat, json!({})).await;
    let links = (&server, &mut provider, &mut socket);
    let (second, prompt) = turn(links, &chat, json!({})).await;
    assert!(block_of(&prompt).is_some(), "{prompt}");
    let turns = [first, second].map(|reply| kept(&server, reply).unwrap().record.turn);
    assert_eq!(turns[1], turns[0] + 1);
}

#[tokio::test]
async fn characters_replying_by_themselves_each_take_a_turn() {
    let (server, mut provider, mut socket) = directing().await;
    let (chat, _) = of_two(&server).await;
    let asked = newest_id(&server, &chat).await;
    plant(&server, &chat, asked, |_, _| {});
    for _ in 0..2 {
        let links = (&server, &mut provider, &mut socket);
        let (reply, prompt) = turn(links, &chat, json!({})).await;
        assert!(block_of(&prompt).is_some(), "{prompt}");
        assert!(kept(&server, reply).is_some());
    }
}

#[tokio::test]
async fn a_character_writing_first_takes_a_turn() {
    let (server, mut provider, mut socket) = directing().await;
    let (_, version) = server.add_card(card_file(), false).await;
    let view = server.chat_with(&[(version, "mira")], 0).await;
    let chat = format!("/api/chats/{}", view["chat"]["id"]);
    // Only the greeting stands: the character writes before the user.
    let greeting = newest_id(&server, &chat).await;
    plant(&server, &chat, greeting, |_, _| {});
    let (reply, prompt) = turn((&server, &mut provider, &mut socket), &chat, json!({})).await;
    assert!(
        block_of(&prompt).is_some_and(|block| block.contains(LASTS)),
        "{prompt}"
    );
    assert!(kept(&server, reply).is_some());
}

#[tokio::test]
async fn the_assistant_takes_no_turn() {
    let (server, mut provider, mut socket, chat) = modal().await;
    let mode = json!({ "mode": "Assistant" });
    assert_eq!(server.put(&format!("{chat}/mode"), mode).await.0, 200);
    takes_no_turn((&server, &mut provider, &mut socket), &chat).await;
}

#[tokio::test]
async fn the_companion_takes_no_turn() {
    let (server, mut provider, mut socket, chat) = modal().await;
    let mode = json!({ "mode": "Companion" });
    assert_eq!(server.put(&format!("{chat}/mode"), mode).await.0, 200);
    takes_no_turn((&server, &mut provider, &mut socket), &chat).await;
}

#[tokio::test]
async fn a_reply_in_code_mode_takes_no_turn() {
    let (server, mut provider, mut socket, chat) = directed().await;
    let code = json!({ "reply_length": 350, "code_mode": true });
    assert_eq!(server.put(&format!("{chat}/reply"), code).await.0, 200);
    takes_no_turn((&server, &mut provider, &mut socket), &chat).await;
}

#[tokio::test]
async fn a_reply_in_a_chat_without_a_character_takes_no_turn() {
    let (server, mut provider, mut socket) = directing().await;
    let (_, view) = server.post("/api/chats", json!({ "characters": [] })).await;
    let chat = format!("/api/chats/{}", view["chat"]["id"]);
    say(&server, &chat, "Why tonight?").await;
    let asked = newest_id(&server, &chat).await;
    plant(&server, &chat, asked, |_, _| {});
    takes_no_turn((&server, &mut provider, &mut socket), &chat).await;
}

/// The prompt of a draft asked as `how`.
async fn drafted(server: &Server, provider: &mut Provider, chat: &str, how: Value) -> Value {
    let draft = format!("{chat}/draft");
    let (answer, prompt) = tokio::join!(server.post(&draft, how), async {
        let asked = provider.next().await;
        let prompt = asked.body["messages"].clone();
        answers(asked, "I came for the tide.");
        prompt
    });
    assert_eq!(answer.0, 200, "{}", answer.1);
    prompt
}

#[tokio::test]
async fn write_for_me_takes_no_turn() {
    let (server, mut provider, _socket, chat) = directed().await;
    let prompt = drafted(&server, &mut provider, &chat, json!({})).await;
    assert_eq!(block_of(&prompt), None, "{prompt}");
}

#[tokio::test]
async fn improve_takes_no_turn() {
    let (server, mut provider, _socket, chat) = directed().await;
    let improve = json!({ "improve": " i want see lamp " });
    let prompt = drafted(&server, &mut provider, &chat, improve).await;
    assert_eq!(block_of(&prompt), None, "{prompt}");
}

#[tokio::test]
async fn the_switch_off_leaves_the_prompt_and_keeps_nothing() {
    let (server, mut provider, mut socket, chat) = directed().await;
    let off = json!({ "experimental": { "nodes": false } });
    assert_eq!(server.patch("/api/settings", off).await.0, 200);
    let parts = (&server, &mut provider, &mut socket);
    let (reply, without, calls) = counted_turn(parts, &chat, json!({})).await;
    assert_eq!(calls, 0, "the director was asked");
    assert_eq!(block_of(&without), None, "{without}");
    assert!(kept(&server, reply).is_none());
    // The same reply written again with the switch on differs by its block
    // alone; Write again with a state in force asks no director.
    director_on(&server).await;
    let again = json!({ "regenerate": true });
    let parts = (&server, &mut provider, &mut socket);
    let (_, with, calls) = counted_turn(parts, &chat, again).await;
    assert_eq!(calls, 0, "the director was asked");
    assert!(block_of(&with).is_some(), "{with}");
    assert_eq!(without_block(&with), without);
}

#[tokio::test]
async fn the_dial_off_leaves_the_prompt_and_keeps_nothing() {
    let (server, mut provider, mut socket, chat) = directed().await;
    set_dial(&server, &chat, ChatDial::Off, Rhythm::default());
    let parts = (&server, &mut provider, &mut socket);
    let (reply, without, calls) = counted_turn(parts, &chat, json!({})).await;
    assert_eq!(calls, 0, "the director was asked");
    assert_eq!(block_of(&without), None, "{without}");
    assert!(kept(&server, reply).is_none());
    set_dial(
        &server,
        &chat,
        ChatDial::On(Dial::Balanced),
        Rhythm::default(),
    );
    let again = json!({ "regenerate": true });
    let parts = (&server, &mut provider, &mut socket);
    let (_, with, calls) = counted_turn(parts, &chat, again).await;
    assert_eq!(calls, 0, "the director was asked");
    assert!(block_of(&with).is_some(), "{with}");
    assert_eq!(without_block(&with), without);
}

#[tokio::test]
async fn sent_to_the_ai_counts_the_block_as_its_own_part() {
    let (server, mut provider, mut socket, chat) = directed().await;
    turn((&server, &mut provider, &mut socket), &chat, json!({})).await;
    let reply = server.newest(&chat).await;
    let sent = &reply["sent"];
    assert!(sent["story"].as_u64().unwrap() > 0, "{sent}");
    assert_eq!(
        json!(common::sent_sum(sent)),
        reply["context"]["used"],
        "{sent}"
    );
    // A reply made without NODES has none.
    set_dial(&server, &chat, ChatDial::Off, Rhythm::default());
    turn((&server, &mut provider, &mut socket), &chat, json!({})).await;
    assert_eq!(server.newest(&chat).await["sent"]["story"], 0);
}

#[tokio::test]
async fn continue_sends_the_kept_block_and_a_reply_without_a_turn_none() {
    let (server, mut provider, mut socket, chat) = directed().await;
    let go_on = json!({ "continue": true });
    let (reply, _) = turn((&server, &mut provider, &mut socket), &chat, json!({})).await;
    let before = kept(&server, reply).unwrap();
    let links = (&server, &mut provider, &mut socket);
    let (continued, prompt, calls) = counted_turn(links, &chat, go_on.clone()).await;
    assert_eq!(block_of(&prompt), Some(before.block.clone()));
    // Continue takes no turn: no director's call, its reply's turn unmoved.
    assert_eq!(calls, 0, "the director was asked");
    assert_eq!(continued, reply);
    assert_eq!(kept(&server, reply), Some(before));

    set_dial(&server, &chat, ChatDial::Off, Rhythm::default());
    turn((&server, &mut provider, &mut socket), &chat, json!({})).await;
    let (_, prompt) = turn((&server, &mut provider, &mut socket), &chat, go_on).await;
    assert_eq!(block_of(&prompt), None, "{prompt}");
}

#[tokio::test]
async fn continue_sends_no_kept_block_once_the_dial_is_off_or_the_switch() {
    let (server, mut provider, mut socket, chat) = directed().await;
    let go_on = json!({ "continue": true });
    let (reply, _) = turn((&server, &mut provider, &mut socket), &chat, json!({})).await;
    assert!(!kept(&server, reply).unwrap().block.is_empty());

    set_dial(&server, &chat, ChatDial::Off, Rhythm::default());
    let links = (&server, &mut provider, &mut socket);
    let (_, prompt) = turn(links, &chat, go_on.clone()).await;
    assert_eq!(block_of(&prompt), None, "{prompt}");

    set_dial(
        &server,
        &chat,
        ChatDial::On(Dial::Balanced),
        Rhythm::default(),
    );
    let off = json!({ "experimental": { "nodes": false } });
    assert_eq!(server.patch("/api/settings", off).await.0, 200);
    let (_, prompt) = turn((&server, &mut provider, &mut socket), &chat, go_on).await;
    assert_eq!(block_of(&prompt), None, "{prompt}");
}

#[tokio::test]
async fn each_character_replying_takes_a_turn_and_no_values_reach_the_block() {
    let (server, mut provider, mut socket) = directing().await;
    let (chat, [(mira, _), (odd, _)]) = of_two(&server).await;
    let asked = newest_id(&server, &chat).await;
    plant(&server, &chat, asked, |state, _| {
        feels(state, mira, Emotion::Fear);
        feels(state, odd, Emotion::Anger);
    });
    let links = (&server, &mut provider, &mut socket);
    let (first, prompt) = turn(links, &chat, json!({ "speaker_id": mira })).await;
    let block = block_of(&prompt).unwrap();
    assert!(
        !block.contains("afraid") && !block.contains("angry"),
        "{block}"
    );

    let links = (&server, &mut provider, &mut socket);
    let (second, prompt) = turn(links, &chat, json!({ "speaker_id": odd })).await;
    let block = block_of(&prompt).unwrap();
    assert!(
        !block.contains("afraid") && !block.contains("angry"),
        "{block}"
    );
    // Mira, not replying, keeps her fear, which fades.
    let [first, second] = [first, second].map(|reply| kept(&server, reply).unwrap());
    assert_eq!(second.record.turn, first.record.turn + 1);
    let fear = [&first, &second].map(|kept| feeling(kept, mira, Emotion::Fear));
    assert!(fear[1] < fear[0] && fear[1] > 0.0, "{fear:?}");
}

/// The `nodes_kept` events pushed until the reply ends.
async fn told_kept(socket: &mut Socket) -> Vec<Value> {
    let mut told = Vec::new();
    loop {
        let event = event(socket).await;
        match event["type"].as_str().unwrap() {
            "nodes_kept" => told.push(event),
            "reply_ended" => return told,
            _ => {}
        }
    }
}

#[tokio::test]
async fn the_page_is_told_once_when_a_turn_is_kept() {
    let (server, mut provider, mut socket, chat) = directed().await;
    let (message, reply, _) = started(&server, &mut provider, &chat, json!({})).await;
    answers(reply, WRITTEN);
    let told = told_kept(&mut socket).await;
    let (_, chat_id) = ids(&server, &chat);
    let want = json!({ "type": "nodes_kept", "chat_id": chat_id, "message_id": message["id"] });
    assert_eq!(told, [want]);
}

/// A reply that fails after its prompt is built (a database fault keeping
/// its model) is removed and keeps nothing of its turn: no state, and no
/// director's answer on the message it follows.
#[tokio::test]
async fn a_reply_failing_after_its_prompt_keeps_no_turn() {
    let (server, mut provider, _socket, chat) = directed().await;
    let (_, chat_id) = ids(&server, &chat);
    let states = || {
        (server.db())
            .with(|conn| {
                let count = "select (select count(*) from nodes_states s
                               join messages m on m.id = s.message_id where m.chat_id = ?1),
                             (select count(*) from nodes_answers where chat_id = ?1)";
                conn.query_row(count, [chat_id], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
                })
            })
            .unwrap()
    };
    let before = states();
    let fault = "create trigger no_model before update of model on messages
                 begin select raise(abort, 'no model'); end;";
    (server.db())
        .with(|conn| conn.execute_batch(fault))
        .unwrap();
    let directing = async {
        loop {
            let asked = provider.next_reply().await;
            let answer = director_asked(&asked.body).expect("only the director is asked");
            answers(asked, answer);
        }
    };
    let (status, message) = tokio::select! {
        failed = generate(&server, &chat, json!({})) => failed,
        () = directing => unreachable!(),
    };
    assert_ne!(status, 202, "{message}");
    assert_eq!(states(), before);
}

#[tokio::test]
async fn a_character_joined_starts_at_the_first_values() {
    let (server, mut provider, mut socket) = directing().await;
    let (card, version) = server.add_card(cast::of_three(), true).await;
    let view = server.chat_with(&[(version, "mira")], 0).await;
    let chat = format!("/api/chats/{}", view["chat"]["id"]);
    say(&server, &chat, "Well?").await;
    let asked = newest_id(&server, &chat).await;
    let (mira, _) = character(&server, &chat, 0).await;
    plant(&server, &chat, asked, |state, _| {
        feels(state, mira, Emotion::Fear)
    });
    let join = json!({ "card_id": card, "character": "odd" });
    let (status, joined) = server.post(&format!("{chat}/characters"), join).await;
    assert_eq!(status, 201, "{joined}");
    let odd = joined["characters"][1]["id"].as_i64().unwrap();

    let speaker = json!({ "speaker_id": odd });
    let (reply, _) = turn((&server, &mut provider, &mut socket), &chat, speaker).await;
    let kept = kept(&server, reply).unwrap();
    let mut first = State::default();
    first.join(&odd.to_string());
    let character = |state: &State| state.character(&odd.to_string()).cloned();
    assert_eq!(character(&kept.state), character(&first));
}

#[tokio::test]
async fn a_character_gone_leaves_with_its_values_and_nodes() {
    let (server, mut provider, mut socket) = directing().await;
    let (chat, [(mira, _), (odd, _)]) = of_two(&server).await;
    let asked = newest_id(&server, &chat).await;
    plant(&server, &chat, asked, |state, pool| {
        feels(state, odd, Emotion::Anger);
        let written = json!({
            "name": "odd_shivers", "kind": "event", "chance": 0.25, "wait": 2, "rest": 0,
            "lasting": 1, "lifetime": 12, "scope": "scene", "text": "Odd shivers.",
            "effects": { "values": [
                { "path": format!("character.{odd}.emotion.fear"), "change": 0.2 }
            ] }
        });
        let node = Node::read(&written, state).unwrap();
        pool.enter(node);
    });
    let place = format!("/api/chat-characters/{odd}");
    assert_eq!(server.call(Method::DELETE, &place, None).await.0, 200);

    let speaker = json!({ "speaker_id": mira });
    let (reply, _) = turn((&server, &mut provider, &mut socket), &chat, speaker).await;
    let kept = kept(&server, reply).unwrap();
    assert!(kept.state.character(&odd.to_string()).is_none());
    assert_eq!(kept.pool.nodes().count(), 0);
}

#[tokio::test]
async fn the_block_stands_after_the_memory_directly_before_the_newest_message() {
    let server = start().await;
    let fake = Fake::start().await;
    memory::setup(&server, &fake).await;
    director_on(&server).await;
    let chat = memory::chat(&server).await;
    let mut socket = server.listen().await;
    // A memory first, found by the helper in the chat's first 19 messages.
    fill(&server, &chat, 18).await;
    say(&server, &chat, "My sister Ana is coming tonight.").await;
    fake.finds("PRESENT: Mira, Guest\nFACTS:\nuser | sister | The user's sister is called Ana | personal | Mira, Guest | current\nEVENTS:\n");
    // The switch is on and no state stands yet: a setup run comes before this reply.
    let (_, first) = memory::reply(&server, &fake, &mut socket, &chat, json!({})).await;
    let said =
        |m: &Value| m["role"] == "user" && m["content"] == "My sister Ana is coming tonight.";
    assert!(first.as_array().unwrap().iter().any(said), "{first}");
    remembered(&mut socket).await;
    fake.finds(NOTHING);
    say(&server, &chat, "Will you like her?").await;
    let asked = newest_id(&server, &chat).await;
    plant(&server, &chat, asked, |_, _| {});

    set_dial(&server, &chat, ChatDial::Off, Rhythm::default());
    let (_, without) = memory::reply(&server, &fake, &mut socket, &chat, json!({})).await;
    set_dial(
        &server,
        &chat,
        ChatDial::On(Dial::Balanced),
        Rhythm::default(),
    );
    let again = json!({ "regenerate": true });
    let (_, with) = memory::reply(&server, &fake, &mut socket, &chat, again).await;
    let messages = with.as_array().unwrap();
    let block = block_of(&with).expect("a block");
    // The card's depth-0 note and last instructions come after the newest message.
    let newest = messages
        .iter()
        .position(|message| message["content"] == "Will you like her?");
    let at = newest.expect("the newest message") - 1;
    assert_eq!(messages[at]["content"], block.as_str(), "{with}");
    let memory = messages[at - 1]["content"].as_str().unwrap();
    assert!(memory.starts_with("[Memory]\n"), "{with}");
    assert_eq!(without_block(&with), without);
}

#[tokio::test]
async fn the_turn_is_kept_whether_the_reply_is_written_stopped_or_failed() {
    let (server, mut provider, mut socket, chat) = directed().await;
    let (written, _) = turn((&server, &mut provider, &mut socket), &chat, json!({})).await;
    assert!(kept(&server, written).is_some(), "written");

    let (stopped, reply, _) = started(&server, &mut provider, &chat, json!({})).await;
    reply.answer.send(says("The tide")).unwrap();
    // Stopped once its words are read: one stopped before any word is
    // removed with its state, as a failed one is.
    while event(&mut socket).await["type"] != "reply_text" {}
    server.post(&format!("{chat}/stop"), json!({})).await;
    let end = ended(&mut socket).await;
    assert!(
        kept(&server, stopped["id"].as_i64().unwrap()).is_some(),
        "stopped {end}"
    );

    // It fails after its first words, so its message stays (one failing before any word
    // is removed with its state: the ticket's Issues).
    let (failed, reply, _) = started(&server, &mut provider, &chat, json!({})).await;
    let failure = b"data: {\"error\":{\"message\":\"The model is overloaded\"}}\n\n";
    reply
        .answer
        .send([&says("The tide")[..], failure].concat())
        .unwrap();
    assert_ne!(ended(&mut socket).await["error"], Value::Null);
    assert!(
        kept(&server, failed["id"].as_i64().unwrap()).is_some(),
        "failed"
    );
}

/// A block too long for the prompt is left out, and its turn is neither kept
/// nor told to the page, as a turn that never ran. What fires now always
/// stays in the block (spec 8), so a text fired on the turn played, too long
/// for any prompt (kept through JSON), makes one.
#[tokio::test]
async fn a_block_that_does_not_fit_keeps_no_turn() {
    let (server, mut provider, mut socket, chat) = directed().await;
    let asked = newest_id(&server, &chat).await;
    let long = "The tide rises. ".repeat(40_000);
    plant(&server, &chat, asked, |state, pool| {
        lasts(pool, state, (&long, state.turn() + 1))
    });
    let planted = kept(&server, asked).unwrap();
    assert!(
        planted
            .pool
            .texts()
            .iter()
            .any(|lasting| lasting.text() == long)
    );
    let (message, reply, _) = started(&server, &mut provider, &chat, json!({})).await;
    let prompt = reply.body["messages"].clone();
    answers(reply, WRITTEN);
    assert_eq!(told_kept(&mut socket).await, Vec::<Value>::new());
    assert_eq!(block_of(&prompt), None, "{prompt}");
    assert!(kept(&server, message["id"].as_i64().unwrap()).is_none());
}
