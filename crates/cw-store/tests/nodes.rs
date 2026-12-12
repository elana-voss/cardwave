//! NODES kept in a chat (`cw_chat::nodes` over `cw_store::nodes`): what is kept
//! where, the state in force along a branch, versions, delete and Undo, "Try
//! another way from here", editing, Start over, a new chat's dial, and that
//! rows go with their chat or message, ride a backup and stay out of an export; and the account's experimental settings kept.
//!
//! Traps: a plain chat has no characters, so a state with characters is read
//! back by `Kept::from_json` (`start` would leave them out as gone); the setup
//! answer's nodes name no character for the same reason.

use cw_chat::chats::messages::Storage as _;
use cw_chat::chats::{NewMessage, Storage as _};
use cw_chat::nodes::{self, ChatDial, Played, Start, Storage as _};
use cw_key::{DbKey, FILE_NAME};
use cw_nodes::{Dial, Dice, Kept, Node, Pool, Rhythm, Run, State, play_turn};
use cw_prompt::Role;
use cw_store::Db;
use serde_json::json;

struct Chat {
    _folder: tempfile::TempDir,
    db: Db,
    key: DbKey,
    user: i64,
    id: i64,
}

impl Chat {
    /// A plain chat of a new user in a database of its own.
    fn new() -> Chat {
        let folder = tempfile::tempdir().unwrap();
        let key = DbKey::generate().unwrap();
        let db = Db::open(&folder.path().join(FILE_NAME), &key).unwrap();
        let user = db
            .with(|c| {
                c.execute("insert into users (name, created_at) values ('u', 0)", [])?;
                Ok::<_, rusqlite::Error>(c.last_insert_rowid())
            })
            .unwrap();
        let id = db.start_plain_chat(user).unwrap();
        Chat {
            _folder: folder,
            db,
            key,
            user,
            id,
        }
    }

    /// Appends a message of `role` after the head; its ID.
    fn say(&self, role: Role, text: &str) -> i64 {
        self.db
            .append_message(self.user, self.id, &NewMessage::new(role, text))
            .unwrap()
    }

    fn start(&self, follows: Option<i64>) -> Start {
        nodes::start_of(&self.db, self.user, self.id, follows).unwrap()
    }

    /// A reply after `follows` played with `seed` (the setup answer where
    /// none is in force) and kept on `reply`.
    fn keep(&self, follows: i64, reply: i64, seed: u64) -> Played {
        let start = self.start(Some(follows));
        let answer = (start.run == Run::Setup).then(setup);
        let played = nodes::play(
            start,
            answer.as_deref(),
            (Dial::Balanced, Rhythm::Every1),
            &mut Dice::seeded(seed),
        );
        nodes::keep(&self.db, self.user, self.id, reply, Some(follows), &played).unwrap();
        played
    }

    fn count(&self, table: &str) -> i64 {
        self.db
            .with(|c| c.query_row(&format!("select count(*) from {table}"), [], |r| r.get(0)))
            .unwrap()
    }
}

/// A setup answer of six nodes of even chance, so two seeds fire others.
fn setup() -> String {
    let nodes: Vec<_> = (0..6)
        .map(|n| {
            json!({ "name": format!("turn_{n}"), "kind": "event", "scope": "scene",
                    "chance": 0.5, "wait": 0, "rest": 0, "lasting": 1, "lifetime": 12,
                    "text": format!("Something {n} happens.") })
        })
        .collect();
    json!({ "goal": "Find the key.", "nodes": nodes }).to_string()
}

/// The state and pool in force for a reply after `follows`, none for a setup turn.
fn in_force(chat: &Chat, follows: i64) -> Option<(State, Pool)> {
    let start = chat.start(Some(follows));
    (start.run == Run::Director).then_some((start.state, start.pool))
}

/// What a played turn leaves in force.
fn left(played: &Played) -> Option<(State, Pool)> {
    Some((played.kept.state.clone(), played.kept.pool.clone()))
}

/// D2: a whole state with two characters, pool, timers, lasting texts,
/// lockouts, the awaiting mark, the record and the block, and the answer on
/// the message the reply follows or on the chat.
#[test]
fn a_whole_state_and_its_answer_are_kept_and_read_back_equal() {
    let chat = Chat::new();
    let mut state = State::default();
    state.join("1");
    state.join("2");
    let mut pool = Pool::default();
    let fright = json!({ "name": "fright", "kind": "event", "scope": "scene", "chance": 1,
        "wait": 0, "rest": 2, "lasting": 3, "lifetime": 12, "text": "A crash downstairs.",
        "condition": "character.1.emotion.fear < 0.9",
        "effects": { "values": [ { "path": "character.1.emotion.fear", "change": 0.5 } ],
                     "scene_change": true } });
    let later = json!({ "name": "later", "kind": "pause", "scope": "scene", "chance": 0.5,
        "wait": 4, "rest": 0, "lasting": 1, "lifetime": 12, "text": "A quiet moment." });
    for written in [fright, later] {
        let node = Node::read(&written, &state).unwrap();
        pool.enter(node);
    }
    // A node never fires on the turn it enters, and a turn's roll can be
    // lost: turns are played until `fright` fires.
    let mut dice = Dice::seeded(3);
    let mut record = None;
    for _ in 0..50 {
        record = Some(play_turn(
            &mut state,
            &mut pool,
            Dial::Balanced,
            &mut dice,
            &[],
            true,
        ));
        if state.scene_awaits() {
            break;
        }
    }
    let record = record.unwrap();
    assert!(state.scene_awaits() && !pool.texts().is_empty());
    let kept = Kept {
        state,
        pool,
        record,
        block: "[Story direction] The crash.".into(),
    };
    let user = chat.say(Role::User, "Hello.");
    let reply = chat.say(Role::Assistant, "Hi.");
    let answer = cw_nodes::KeptAnswer {
        run: Run::Setup,
        text: setup(),
        verdicts: Vec::new(),
        unread: None,
    };
    // A turn played from the chat's start, its kept parts set to these.
    let mut played = nodes::play(
        chat.start(None),
        None,
        (Dial::Balanced, Rhythm::Every1),
        &mut Dice::seeded(0),
    );
    played.kept = kept.clone();
    played.answer = Some(answer.clone());
    nodes::keep(&chat.db, chat.user, chat.id, reply, Some(user), &played).unwrap();
    let back = chat
        .db
        .nodes_in_force(chat.id, reply)
        .unwrap()
        .unwrap()
        .kept;
    assert_eq!(Kept::from_json(&back).unwrap(), kept);
    let on_message = chat.db.nodes_answer(chat.id, Some(user)).unwrap().unwrap();
    assert_eq!(
        cw_nodes::KeptAnswer::from_json(&on_message).unwrap(),
        answer
    );
    assert_eq!(chat.db.nodes_answer(chat.id, None).unwrap(), None);
    nodes::keep(&chat.db, chat.user, chat.id, reply, None, &played).unwrap();
    assert!(chat.db.nodes_answer(chat.id, None).unwrap().is_some());
}

/// D4: none in force at the start; the reply two back; past a reply kept
/// without NODES.
#[test]
fn the_state_in_force_is_the_nearest_earlier_reply_carrying_one() {
    let chat = Chat::new();
    assert_eq!(chat.start(None).run, Run::Setup);
    let first = chat.say(Role::User, "One.");
    assert_eq!(chat.start(Some(first)).run, Run::Setup);
    let reply = chat.say(Role::Assistant, "Two.");
    let played = chat.keep(first, reply, 1);
    let second = chat.say(Role::User, "Three.");
    assert_eq!(in_force(&chat, second), left(&played));
    chat.say(Role::Assistant, "Four, no NODES.");
    let third = chat.say(Role::User, "Five.");
    assert_eq!(in_force(&chat, third), left(&played));
}

/// D5: each version of a reply carries its own state.
#[test]
fn versions_each_carry_their_own_state() {
    let chat = Chat::new();
    let first = chat.say(Role::User, "One.");
    let reply = chat.say(Role::Assistant, "Two.");
    let one = chat.keep(first, reply, 1);
    let other = chat
        .db
        .add_swipe(chat.user, reply, "Two, again.", true)
        .unwrap();
    // A setup turn fires nothing: the second version's setup answer differs.
    let answer = setup().replace("Find the key.", "Find the door.");
    let start = chat.start(Some(first));
    let two = nodes::play(
        start,
        Some(&answer),
        (Dial::Balanced, Rhythm::Every1),
        &mut Dice::seeded(2),
    );
    nodes::keep(&chat.db, chat.user, chat.id, other, Some(first), &two).unwrap();
    assert_ne!(left(&one), left(&two));
    assert_eq!(in_force(&chat, other), left(&two));
    assert_eq!(in_force(&chat, reply), left(&one));
}

/// D5: a deleted reply's state is no longer in force; Undo brings it back.
#[test]
fn delete_and_undo_take_and_give_back_a_replys_state() {
    let chat = Chat::new();
    let first = chat.say(Role::User, "One.");
    let reply = chat.say(Role::Assistant, "Two.");
    let one = chat.keep(first, reply, 1);
    let second = chat.say(Role::User, "Three.");
    let later = chat.say(Role::Assistant, "Four.");
    let two = chat.keep(second, later, 2);
    assert_ne!(left(&one), left(&two));
    chat.db.delete_message(chat.user, later, true).unwrap();
    assert_eq!(in_force(&chat, later), left(&one));
    chat.db.restore_messages(chat.user, later).unwrap();
    assert_eq!(in_force(&chat, later), left(&two));
}

/// D5: "Try another way from here" goes on from that message's state.
#[test]
fn another_way_goes_on_from_that_messages_state() {
    let chat = Chat::new();
    let first = chat.say(Role::User, "One.");
    let reply = chat.say(Role::Assistant, "Two.");
    let one = chat.keep(first, reply, 1);
    let second = chat.say(Role::User, "Three.");
    let later = chat.say(Role::Assistant, "Four.");
    chat.keep(second, later, 2);
    assert!(chat.db.move_head(chat.user, chat.id, reply).unwrap());
    let other = chat.say(Role::User, "Three, another way.");
    assert_eq!(in_force(&chat, other), left(&one));
}

/// D5: editing a message changes no state (Continue's no turn: the server's
/// `continue_sends_the_kept_block_and_a_reply_without_a_turn_none`).
#[test]
fn editing_changes_no_state() {
    let chat = Chat::new();
    let first = chat.say(Role::User, "One.");
    let reply = chat.say(Role::Assistant, "Two.");
    chat.keep(first, reply, 1);
    let before = chat.db.nodes_in_force(chat.id, reply).unwrap();
    assert!(
        chat.db
            .rewrite_message(chat.user, first, "One, edited.")
            .unwrap()
    );
    assert_eq!(chat.db.nodes_in_force(chat.id, reply).unwrap(), before);
    assert_eq!(
        (chat.count("nodes_states"), chat.count("nodes_answers")),
        (1, 1)
    );
}

/// D6: Start over clears every branch; the next reply is a setup turn; the
/// dial stays.
#[test]
fn start_over_clears_every_branch() {
    let chat = Chat::new();
    let first = chat.say(Role::User, "One.");
    let reply = chat.say(Role::Assistant, "Two.");
    chat.keep(first, reply, 1);
    let other = chat
        .db
        .add_swipe(chat.user, reply, "Two, again.", true)
        .unwrap();
    chat.keep(first, other, 2);
    nodes::set_dial(&chat.db, chat.user, chat.id, ChatDial::Off, Rhythm::Every3).unwrap();
    nodes::start_over(&chat.db, chat.user, chat.id).unwrap();
    for message in [reply, other] {
        assert_eq!(chat.start(Some(message)).run, Run::Setup);
    }
    assert_eq!(
        (chat.count("nodes_states"), chat.count("nodes_answers")),
        (0, 0)
    );
    assert_eq!(
        dial(&chat, chat.id).unwrap(),
        (ChatDial::Off, Rhythm::Every3)
    );
}

/// The chat `id`'s dial and rhythm, as the product reads them of a chat found.
fn dial(chat: &Chat, id: i64) -> anyhow::Result<(ChatDial, Rhythm)> {
    let found = cw_chat::chats::get(&chat.db, chat.user, id)?.expect("the chat");
    nodes::dial_of(&chat.db, &found)
}

/// D7: a new chat, also one made from another chat's characters, starts at
/// Balanced and every reply.
#[test]
fn a_new_chat_starts_balanced_every_reply() {
    let chat = Chat::new();
    let balanced = (ChatDial::On(Dial::Balanced), Rhythm::Every1);
    assert_eq!(dial(&chat, chat.id).unwrap(), balanced);
    nodes::set_dial(
        &chat.db,
        chat.user,
        chat.id,
        ChatDial::On(Dial::TotalChaos),
        Rhythm::Every5,
    )
    .unwrap();
    let copy = chat.db.start_plain_chat(chat.user).unwrap();
    chat.db.copy_chat_settings(chat.id, copy, &[]).unwrap();
    assert_eq!(dial(&chat, copy).unwrap(), balanced);
}

/// D3: rows go with a message deleted forever and with a chat deleted for good.
#[test]
fn rows_go_with_their_message_or_chat_deleted_forever() {
    use cw_library::trash::Storage as _;
    let chat = Chat::new();
    let first = chat.say(Role::User, "One.");
    let reply = chat.say(Role::Assistant, "Two.");
    chat.keep(first, reply, 1);
    let second = chat.say(Role::User, "Three.");
    let later = chat.say(Role::Assistant, "Four.");
    chat.keep(second, later, 2);
    chat.db.delete_message(chat.user, second, true).unwrap();
    chat.db.purge_deleted_messages().unwrap();
    assert_eq!(
        (chat.count("nodes_states"), chat.count("nodes_answers")),
        (1, 1)
    );
    nodes::set_dial(&chat.db, chat.user, chat.id, ChatDial::Off, Rhythm::Every2).unwrap();
    chat.db.trash_chat(chat.user, chat.id).unwrap();
    chat.db.delete_chat(chat.user, chat.id).unwrap();
    assert_eq!(
        [
            chat.count("nodes_states"),
            chat.count("nodes_answers"),
            chat.count("nodes_chats")
        ],
        [0, 0, 0]
    );
}

/// D3: a backup and its restore carry the rows; an exported chat carries
/// nothing of NODES.
#[test]
fn a_backup_carries_nodes_and_an_export_does_not() {
    const MARK: &str = "ZEBRAMARKERNODES";
    let chat = Chat::new();
    let first = chat.say(Role::User, "One.");
    let reply = chat.say(Role::Assistant, "Two.");
    let mut played = chat.keep(first, reply, 1);
    played.kept.block = MARK.into();
    nodes::keep(&chat.db, chat.user, chat.id, reply, Some(first), &played).unwrap();
    let exported = cw_chat::chats::export(&chat.db, chat.user, chat.id).unwrap();
    assert!(!String::from_utf8_lossy(&exported.data).contains(MARK));

    let live = chat._folder.path().join(FILE_NAME);
    let copy = chat._folder.path().join("copy");
    let sealed = cw_accounts::password::seal(&chat.key, "harbour").unwrap();
    let mut file = cw_store::backup::snapshot(&live, &chat.key, sealed, false, &copy).unwrap();
    file.extend(std::fs::read(&copy).unwrap());
    let backup = chat._folder.path().join("backup");
    std::fs::write(&backup, file).unwrap();

    let other = Chat::new();
    cw_store::backup::restore(
        &other.db,
        &other.key,
        &backup,
        Some("harbour"),
        other._folder.path(),
    )
    .unwrap();
    let back = other
        .db
        .nodes_in_force(chat.id, reply)
        .unwrap()
        .unwrap()
        .kept;
    assert_eq!(Kept::from_json(&back).unwrap(), played.kept);
    assert!(
        other
            .db
            .nodes_answer(chat.id, Some(first))
            .unwrap()
            .is_some()
    );
}

/// Spec 11: the switch, "the Experimental section has appeared" and "Show
/// what it does" are the account's settings, off at first, stored and read back.
#[test]
fn the_experimental_settings_are_stored_and_read_back() {
    use cw_library::settings::{self, ChangeExperimental, ChangeSettings, Experimental};
    let chat = Chat::new();
    let off = Experimental::default();
    assert_eq!(
        settings::get(&chat.db, chat.user).unwrap().experimental,
        off
    );
    let on = Experimental {
        appeared: true,
        nodes: true,
        show_nodes: true,
    };
    let change = ChangeSettings {
        experimental: Some(ChangeExperimental {
            appeared: Some(true),
            nodes: Some(true),
            show_nodes: Some(true),
        }),
        ..ChangeSettings::default()
    };
    settings::change(&chat.db, chat.user, &change).unwrap();
    assert_eq!(settings::get(&chat.db, chat.user).unwrap().experimental, on);
}
