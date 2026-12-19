//! The schema steps run on rows from before them.

use super::*;
use crate::register_vec;
use rusqlite::params;

/// Before schema step 6 a card went to the Trash without its chats. The
/// step sends them after it, so that deleting the card for good takes no
/// chat the user still sees among the others.
#[test]
fn the_chats_of_cards_already_in_the_trash_follow_them() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    for step in steps::all().take(5) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", 5).unwrap();
    conn.execute_batch(
        "insert into users (id, name, created_at) values (1, 'erin', 0);
         insert into blobs (id, hash, data) values (1, x'00', x'00');
         insert into cards (id, user_id, title, trashed_at, created_at, updated_at) values
            (1, 1, 'Gone', 500, 0, 0), (2, 1, 'Here', null, 0, 0), (3, 1, 'Gone later', 700, 0, 0);
         insert into card_versions (id, card_id, number, image_id, created_at) values
            (1, 1, 1, 1, 0), (2, 2, 1, 1, 0), (3, 3, 1, 1, 0);
         insert into chats (id, user_id, title, trashed_at, created_at, updated_at) values
            (1, 1, 'with the one gone', null, 0, 0), (2, 1, 'with the one here', null, 0, 0),
            (3, 1, 'deleted by itself', 900, 0, 0), (4, 1, 'with both gone', null, 0, 0),
            (5, 1, 'with one gone and one here', null, 0, 0);
         insert into chat_characters (chat_id, position, version_id, character) values
            (1, 0, 1, 'a'), (2, 0, 2, 'a'), (3, 0, 1, 'a'), (4, 0, 3, 'a'), (4, 1, 1, 'a'),
            (5, 0, 2, 'a'), (5, 1, 3, 'a');",
    )
    .unwrap();

    migrate(&mut conn).unwrap();
    let chats: Vec<(i64, Option<i64>, Option<i64>)> = conn
        .prepare("select id, trashed_at, trashed_with from chats order by id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    // In the Trash since its card is, and back with it; one deleted by itself stays so.
    let expected = [
        (1, Some(500), Some(1)),
        (2, None, None),
        (3, Some(900), None),
        (4, Some(500), Some(1)),
        (5, Some(700), Some(3)),
    ];
    assert_eq!(chats, expected);
}

/// Schema step 10 makes `chat_lorebook_off` anew. What chats had left out
/// stays, and from then on a chat leaves things out of a lorebook it did
/// not take along itself: one it has through its card.
#[test]
fn what_chats_left_out_of_their_lorebooks_stays_when_the_table_is_made_anew() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    conn.pragma_update(None, "foreign_keys", true).unwrap();
    for step in steps::all().take(9) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", 9).unwrap();
    conn.execute_batch(
        "insert into users (id, name, created_at) values (1, 'erin', 0);
         insert into chats (id, user_id, title, created_at, updated_at) values (1, 1, 'chat', 0, 0);
         insert into lorebooks (id, user_id, name, toml, entries, entry_names, created_at) values
            (1, 1, 'Taken', '', 1, '[]', 0), (2, 1, 'Not taken', '', 1, '[]', 0);
         insert into chat_lorebooks (chat_id, lorebook_id, added_at) values (1, 1, 0);
         insert into chat_lorebook_off (chat_id, lorebook_id, reference) values (1, 1, 'lore.pier');",
    )
    .unwrap();
    let left_out = |conn: &Connection| -> Vec<(i64, String)> {
        conn.prepare("select lorebook_id, reference from chat_lorebook_off order by lorebook_id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    };
    let other = "insert into chat_lorebook_off (chat_id, lorebook_id, reference) values (1, 2, 'lore.bell')";
    assert!(conn.execute(other, []).is_err());

    migrate(&mut conn).unwrap();
    assert_eq!(left_out(&conn), [(1, "lore.pier".to_string())]);
    conn.execute(other, []).unwrap();
    // The rows go with their lorebook and with their chat.
    conn.execute("delete from lorebooks where id = 2", [])
        .unwrap();
    assert_eq!(left_out(&conn), [(1, "lore.pier".to_string())]);
    conn.execute("delete from chats where id = 1", []).unwrap();
    assert_eq!(left_out(&conn), []);
}

/// Schema step 13 gives a chat its turn order. A chat from before it has
/// the natural one and nobody picked by hand, no other order is one, and
/// the one picked is forgotten with its character.
#[test]
fn a_chat_from_before_the_turn_order_has_the_natural_one() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    conn.pragma_update(None, "foreign_keys", true).unwrap();
    for step in steps::all().take(12) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", 12).unwrap();
    assert!(conn.prepare("select turn_order from chats").is_err());
    conn.execute_batch(
        "insert into users (id, name, created_at) values (1, 'erin', 0);
         insert into blobs (id, hash, data) values (1, x'00', x'00');
         insert into cards (id, user_id, title, created_at, updated_at) values (1, 1, 'Card', 0, 0);
         insert into card_versions (id, card_id, number, image_id, created_at) values (1, 1, 1, 1, 0);
         insert into chats (id, user_id, title, created_at, updated_at) values (1, 1, 'chat', 0, 0);
         insert into chat_characters (id, chat_id, position, version_id, character) values
            (7, 1, 0, 1, 'a'), (8, 1, 1, 1, 'b');",
    )
    .unwrap();

    migrate(&mut conn).unwrap();
    let turn = |conn: &Connection| -> (String, Option<i64>) {
        conn.query_row("select turn_order, replier_id from chats", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap()
    };
    assert_eq!(turn(&conn), ("natural".to_string(), None));
    let set = "update chats set turn_order = ?1, replier_id = ?2";
    assert!(conn.execute(set, params!["sideways", 8]).is_err());
    assert!(conn.execute(set, params!["list", 9]).is_err());
    conn.execute(set, params!["list", 8]).unwrap();
    conn.execute("delete from chat_characters where id = 8", [])
        .unwrap();
    assert_eq!(turn(&conn), ("list".to_string(), None));
    // Who is picked in which chat is found by index when a character goes.
    let plan: String = conn
        .query_row(
            "explain query plan select 1 from chats where replier_id = 8",
            [],
            |r| r.get(3),
        )
        .unwrap();
    assert!(plan.contains("chats_by_replier"), "{plan}");
}

/// Schema step 14 has a chat's character muted or not. One from before
/// it is not muted, a new one neither, and nothing else is said of it.
#[test]
fn a_chat_character_from_before_muting_is_not_muted() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    conn.pragma_update(None, "foreign_keys", true).unwrap();
    for step in steps::all().take(13) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", 13).unwrap();
    assert!(conn.prepare("select muted from chat_characters").is_err());
    conn.execute_batch(
        "insert into users (id, name, created_at) values (1, 'erin', 0);
         insert into blobs (id, hash, data) values (1, x'00', x'00');
         insert into cards (id, user_id, title, created_at, updated_at) values (1, 1, 'Card', 0, 0);
         insert into card_versions (id, card_id, number, image_id, created_at) values (1, 1, 1, 1, 0);
         insert into chats (id, user_id, title, created_at, updated_at) values (1, 1, 'chat', 0, 0);
         insert into chat_characters (id, chat_id, position, version_id, character) values (7, 1, 0, 1, 'a');",
    )
    .unwrap();

    migrate(&mut conn).unwrap();
    conn.execute(
        "insert into chat_characters (id, chat_id, position, version_id, character) values (8, 1, 1, 1, 'b')",
        [],
    )
    .unwrap();
    let muted = |conn: &Connection| -> Vec<bool> {
        conn.prepare("select muted from chat_characters order by id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    };
    assert_eq!(muted(&conn), [false, false]);
    let set = "update chat_characters set muted = ?1 where id = 8";
    assert!(conn.execute(set, [2]).is_err());
    assert!(conn.execute(set, [Option::<i64>::None]).is_err());
    conn.execute(set, [1]).unwrap();
    assert_eq!(muted(&conn), [false, true]);
}

/// Schema step 15 marks this computer's account, which was known by its
/// name, `local`: a database from before it has that user marked and no
/// other, and at most one user is marked. Step 16 gives a provider a name
/// of the user's, and one from before it has none.
#[test]
fn the_user_called_local_is_marked_as_this_computers_account() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    conn.pragma_update(None, "foreign_keys", true).unwrap();
    for step in steps::all().take(14) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", 14).unwrap();
    conn.execute_batch(
        "insert into users (id, name, created_at) values (1, 'sam', 0), (2, 'local', 0);
         insert into providers (user_id, base_url, api_key, model, sampling, updated_at)
            values (2, 'https://api.example.com/v1', '', 'tide-1', '{}', 0);",
    )
    .unwrap();
    migrate(&mut conn).unwrap();
    let marked = |conn: &Connection| -> Vec<(String, bool)> {
        conn.prepare("select name, local from users order by id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    };
    let users = [("sam".to_string(), false), ("local".to_string(), true)];
    assert_eq!(marked(&conn), users);
    // A second one cannot be marked, and the mark is yes or no.
    let mark = "update users set local = ?1 where id = 1";
    assert!(conn.execute(mark, [1]).is_err());
    assert!(conn.execute(mark, [2]).is_err());
    assert_eq!(marked(&conn), users);
    // Renamed, the marked one is still the one.
    conn.execute("update users set name = 'Rowan' where id = 2", [])
        .unwrap();
    assert_eq!(marked(&conn)[1], ("Rowan".to_string(), true));

    let name: String = conn
        .query_row(
            "select name from provider_entries where user_id = 2",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(name, "");
}

/// The last step gives a chat its reply length and Code mode: a chat from
/// before has the response length and the Code mode its account had, or
/// 350 tokens where the account set no length.
#[test]
fn a_chat_keeps_the_code_mode_and_length_its_account_had() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    // The step that gave chats their code mode, and the steps after it, run on the rows below.
    let before = steps::all()
        .position(|step| step.contains("add column code_mode"))
        .unwrap();
    for step in steps::all().take(before) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", before as u32)
        .unwrap();
    conn.execute_batch(
        r#"insert into users (id, name, created_at, settings) values
            (1, 'erin', 0, '{"tools": {"code": true}}'), (2, 'odo', 0, '{"tools": {"code": false}}'), (3, 'mira', 0, '{}');
         insert into providers (user_id, base_url, api_key, model, sampling, updated_at) values
            (1, 'http://a', '', 'm', '{"max_response_length": 900}', 0), (2, 'http://b', '', 'm', '{"max_response_length": null}', 0);
         insert into chats (id, user_id, title, created_at, updated_at) values (1, 1, 'a', 0, 0), (2, 2, 'b', 0, 0), (3, 3, 'c', 0, 0);"#,
    )
    .unwrap();
    migrate(&mut conn).unwrap();
    let chats: Vec<(i64, bool)> = conn
        .prepare("select reply_length, code_mode from chats order by id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(chats, [(900, true), (350, false), (350, false)]);
}

/// Which chats have which lorebook is asked of `cw_store::lorebooks::HAD`, by the
/// Trash's list for every chat and lorebook there is. It is searched by
/// index for the two asked for, and never read as a whole each time.

#[test]
fn the_lorebooks_chats_have_are_searched_by_index() {
    register_vec();
    let conn = Connection::open_in_memory().unwrap();
    for step in steps::all() {
        conn.execute_batch(step).unwrap();
    }
    let asked = format!(
        "explain query plan select 1 from chats x, lorebooks y
         where exists (select 1 from {} h where h.chat_id = x.id and h.lorebook_id = y.id)",
        crate::lorebooks::HAD
    );
    let plan: Vec<String> = conn
        .prepare(&asked)
        .unwrap()
        .query_map([], |r| r.get(3))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let whole = |step: &&String| {
        step.starts_with("SCAN") && !step.starts_with("SCAN x") && !step.starts_with("SCAN y")
    };
    assert_eq!(plan.iter().filter(whole).count(), 0, "{plan:#?}");
    for half in [
        "SEARCH a ",
        "SEARCH chat_lorebooks ",
        "SEARCH l ",
        "SEARCH g ",
    ] {
        assert!(
            plan.iter().any(|step| step.starts_with(half)),
            "{half}: {plan:#?}"
        );
    }
}

/// The last step makes the account's providers a list: the stored provider,
/// the image model's own address and each preset's provider become its
/// entries, once each; the chat, background and image models kinds at them;
/// the stored values for a reply the account's. What a preset kept for an
/// Undo goes.
#[test]
fn the_stored_provider_the_image_model_and_the_presets_become_the_list() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    conn.pragma_update(None, "foreign_keys", true).unwrap();
    let before = steps::all()
        .position(|step| step.contains("create table provider_entries"))
        .unwrap();
    for step in steps::all().take(before) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", before as u32)
        .unwrap();
    conn.execute_batch(
        r#"insert into users (id, name, created_at) values (1, 'erin', 0), (2, 'odo', 0), (3, 'mira', 0);
         insert into providers (user_id, name, base_url, api_key, model, sampling, worker_model, updated_at) values
            (1, 'Rig', 'http://rig', 'k1', 'tide-1', '{"temperature": 0.7}', 'small-1', 5),
            (2, '', 'http://odo', '', 'tide-2', '{}', '', 6);
         insert into image_models (user_id, base_url, api_key, model, updated_at) values
            (1, 'http://pics', 'k2', 'paint-1', 7), (2, null, '', 'paint-2', 8), (3, null, '', 'paint-3', 9);
         insert into presets (user_id, name, base_url, api_key, model, sampling, provider_name, replaced, created_at) values
            (1, 'Same', 'http://rig', 'k1', 'tide-9', '{}', 'Rig', 0, 1),
            (1, 'Pics', 'http://pics', 'k2', 'tide-8', '{}', '', 0, 2),
            (1, 'New', 'http://new', 'k3', 'tide-7', '{}', 'New one', 0, 3),
            (1, 'New two', 'http://new', 'k3', 'tide-6', '{}', 'New one', 0, 4),
            (1, '', 'http://old', '', 'tide-5', '{}', '', 1, 5);"#,
    )
    .unwrap();
    migrate(&mut conn).unwrap();

    let entries: Vec<(i64, i64, String, String, String)> = conn
        .prepare("select id, user_id, name, base_url, api_key from provider_entries order by id")
        .unwrap()
        .query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let entry = |id: i64, user: i64, name: &str, url: &str, key: &str| {
        (id, user, name.to_string(), url.to_string(), key.to_string())
    };
    assert_eq!(
        entries,
        [
            entry(1, 1, "Rig", "http://rig", "k1"),
            entry(2, 2, "", "http://odo", ""),
            entry(3, 1, "", "http://pics", "k2"),
            entry(4, 1, "New one", "http://new", "k3"),
        ]
    );
    let kinds: Vec<(i64, String, i64, String)> = conn
        .prepare("select user_id, kind, entry_id, model from model_kinds order by user_id, kind")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let kind = |user: i64, kind: &str, entry: i64, model: &str| {
        (user, kind.to_string(), entry, model.to_string())
    };
    // Mira's image model was at a chat provider she has none of: it goes.
    assert_eq!(
        kinds,
        [
            kind(1, "background", 1, "small-1"),
            kind(1, "chat", 1, "tide-1"),
            kind(1, "images", 3, "paint-1"),
            kind(2, "chat", 2, "tide-2"),
            kind(2, "images", 2, "paint-2"),
        ]
    );
    let sampling: Vec<String> = conn
        .prepare("select sampling from users order by id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(sampling, [r#"{"temperature": 0.7}"#, "{}", "{}"]);
    let presets: i64 = conn
        .query_row("select count(*) from presets", [], |r| r.get(0))
        .unwrap();
    assert_eq!(presets, 4);
}

/// By need orders by each need's rank, which answers from before it lack: they are dropped and asked anew. A
/// refusal holds no needs, and one by the describer would not be queued again, so it stays.
#[test]
fn the_needs_answered_before_ranks_are_dropped_and_refusals_stay() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    let after = 1 + steps::all()
        .position(|step| step.contains("create table card_needs"))
        .unwrap();
    for step in steps::all().take(after) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", after as u32)
        .unwrap();
    conn.execute_batch(
        "insert into users (id, name, created_at, settings) values (1, 'erin', 0, '{}');
         insert into cards (id, user_id, title, created_at, updated_at) values
            (1, 1, 'a', 0, 0), (2, 1, 'b', 0, 0), (3, 1, 'c', 0, 0), (4, 1, 'd', 0, 0);
         insert into card_needs (card_id, state, levels, updated_at) values
            (1, 'asked', '[]', 0), (2, 'failed', '[]', 0), (3, 'queued', '[]', 0), (4, 'refused', '[]', 0);",
    )
    .unwrap();
    migrate(&mut conn).unwrap();
    let left: Vec<String> = conn
        .prepare("select state from card_needs order by card_id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(left, ["refused"]);
}

/// A deleted chat's, message's, card's or lorebook's unsaved texts go with it:
/// SQLite gives its number to the next row made, which would show them.
#[test]
fn the_unsaved_texts_of_a_row_deleted_go_with_it() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    conn.execute_batch(
        r#"pragma foreign_keys = on;
         insert into users (id, name, created_at) values (1, 'erin', 0);
         insert into cards (id, user_id, title, created_at, updated_at) values (1, 1, 'Gone', 0, 0);
         insert into chats (id, user_id, title, created_at, updated_at) values (1, 1, 'Gone', 0, 0);
         insert into messages (id, chat_id, role, content, created_at) values (1, 1, 'user', 'hi', 0);
         insert into lorebooks (id, user_id, name, toml, entries, entry_names, created_at)
            values (1, 1, 'Gone', '', 0, '', 0);
         insert into unsaved (user_id, field, text, updated_at) values
            (1, 'chat.1', 'a', 0), (1, 'message.1', 'a', 0), (1, 'card.1.en.name', 'a', 0),
            (1, 'lorebook.{"card":1}.content', 'a', 0), (1, 'lorebook.{"card":1,"book":"b"}.name', 'a', 0),
            (1, 'lorebook.{"library":1}.name', 'a', 0),
            (1, 'chat.12', 'kept', 0), (1, 'card.12..name', 'kept', 0), (1, 'lorebook.{"card":12}.name', 'kept', 0),
            (1, 'lorebook.{"library":12}.name', 'kept', 0), (1, 'interview', 'kept', 0);
         delete from chats where id = 1;
         delete from cards where id = 1;
         delete from lorebooks where id = 1;"#,
    )
    .unwrap();
    let left: Vec<String> = conn
        .prepare("select field from unsaved order by field")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let kept = [
        "card.12..name",
        "chat.12",
        "interview",
        r#"lorebook.{"card":12}.name"#,
        r#"lorebook.{"library":12}.name"#,
    ];
    assert_eq!(left, kept);
}

/// The database's check on a message's ending allows the names of
/// `Ending::NAMES`, no other.
#[test]
fn the_endings_a_message_may_keep_are_those_of_the_one_list() {
    let names: Vec<String> = cw_chat::chats::Ending::NAMES
        .iter()
        .map(|(_, name)| format!("'{name}'"))
        .collect();
    let check = format!("check (ending in ({}))", names.join(", "));
    assert!(steps::all().any(|step| step.contains(&check)), "{check}");
}

/// A model's thinking as Anthropic's list told it before `between_tools` was
/// kept is dropped, so the list is read anew when the model is picked; what
/// another list told (no `adaptive`) stays with its step.
#[test]
fn what_anthropic_s_list_told_before_between_tools_is_dropped() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    let before = steps::all()
        .position(|step| step.contains("add column between_tools"))
        .unwrap();
    for step in steps::all().take(before) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", before as u32)
        .unwrap();
    conn.execute_batch(
        "insert into users (id, name, created_at, settings) values (1, 'erin', 0, '{}');
         insert into provider_entries (id, user_id, name, base_url, api_key, created_at) values
            (1, 1, 'chat', 'https://api.anthropic.com/v1', 'k', 0),
            (2, 1, 'chat', 'https://openrouter.ai/api/v1', 'k', 0);
         insert into model_thinking (entry_id, model, thinking, thinks, adaptive) values
            (1, 'claude-sonnet-5-5', 'deep', 1, 1), (2, 'some/model', 'light', 1, null);",
    )
    .unwrap();
    migrate(&mut conn).unwrap();
    let left: Vec<(String, String)> = conn
        .prepare("select model, thinking from model_thinking order by entry_id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(left, [("some/model".to_string(), "light".to_string())]);
}

/// What the search model read is kept, each row with its ID, where its tables are made anew so that no ID is used
/// twice; the IDs after go on from there.
#[test]
fn the_vectors_of_cards_and_texts_stay_when_their_tables_are_made_anew() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    conn.pragma_update(None, "foreign_keys", true).unwrap();
    let before = steps::all()
        .position(|step| step.contains("create table card_chunks_new"))
        .unwrap();
    for step in steps::all().take(before) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", before as u32)
        .unwrap();
    conn.execute_batch(
        "insert into users (id, name, created_at, settings) values (1, 'erin', 0, '{}');
         insert into cards (id, user_id, title, created_at, updated_at) values (3, 1, 'Ann', 0, 0);
         insert into card_chunks (id, card_id, field, embedding) values (4, 3, 2, x'01'), (9, 3, 5, x'02');
         insert into search_texts (id, user_id, card_id, book, entry, title, within, keys, text, line, model, embedding)
            values (6, 1, 3, 'b', 'e', 't', 'w', 'k', 'x', 'l', 'm', x'03');
         insert into search_texts (id, user_id, card_id, title) values (8, 1, 3, 'unread');",
    )
    .unwrap();
    let rows = |conn: &Connection, table: &str| -> Vec<Vec<rusqlite::types::Value>> {
        let mut all = conn
            .prepare(&format!("select * from {table} order by id"))
            .unwrap();
        let count = all.column_count();
        all.query_map([], |r| (0..count).map(|i| r.get(i)).collect())
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    };
    let tables = ["card_chunks", "search_texts"];
    let old = tables.map(|table| rows(&conn, table));
    let objects = |conn: &Connection| -> Vec<String> {
        conn.prepare(
            "select name from sqlite_schema where tbl_name in ('card_chunks', 'search_texts') order by name",
        )
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
    };
    let had = objects(&conn);
    migrate(&mut conn).unwrap();
    assert_eq!(tables.map(|table| rows(&conn, table)), old);
    let has = objects(&conn);
    assert!(had.iter().all(|name| has.contains(name)), "{has:?}");
    conn.execute_batch(
        "delete from card_chunks; delete from search_texts;
         insert into card_chunks (card_id, field, embedding) values (3, 2, x'01');
         insert into search_texts (user_id, card_id, title) values (1, 3, 'new');",
    )
    .unwrap();
    let new = tables.map(|table| rows(&conn, table).remove(0).remove(0));
    assert_eq!(new, [10.into(), 9.into()]);
    conn.execute_batch("delete from cards").unwrap();
    assert!(tables.iter().all(|table| rows(&conn, table).is_empty()));
}

/// A deleted chat's waiting quote goes with it too, also one whose chat was
/// deleted before the step that says so; another chat's stays.
#[test]
fn the_waiting_quote_of_a_chat_deleted_goes_with_it() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    let before = steps::all()
        .position(|step| step.contains("drop trigger unsaved_of_chat"))
        .unwrap_or(steps::all().count());
    for step in steps::all().take(before) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", before as u32)
        .unwrap();
    conn.execute_batch(
        "insert into users (id, name, created_at) values (1, 'erin', 0);
         insert into chats (id, user_id, title, created_at, updated_at) values
            (1, 1, 'Gone', 0, 0), (12, 1, 'Here', 0, 0);
         insert into unsaved (user_id, field, text, updated_at) values
            (1, 'chat.1.quote', 'a', 0), (1, 'chat.2.quote', 'of one long gone', 0),
            (1, 'chat.12', 'kept', 0), (1, 'chat.12.quote', 'kept', 0), (1, 'interview', 'kept', 0);",
    )
    .unwrap();
    migrate(&mut conn).unwrap();
    conn.execute_batch("delete from chats where id = 1;")
        .unwrap();
    let left: Vec<String> = conn
        .prepare("select field from unsaved order by field")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(left, ["chat.12", "chat.12.quote", "interview"]);
}

/// The last release published, its number of schema steps (`steps::all().count()`, a folded first step counting
/// one) and their fingerprint (`fingerprint`); the publishing of each release, a consolidation's too, sets it to
/// that release (the skill cardwave-release).
const RELEASED: (&str, usize, u64) = ("0.5.1", 104, 0x1b7c_7206_2c7b_4c1b);

/// FNV-1a over the steps' texts, each ended by a zero byte: stable across Rust versions, as `DefaultHasher` is not.
fn fingerprint(steps: &[&str]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in steps.iter().flat_map(|step| step.bytes().chain([0])) {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// An ordinary update keeps the user's installation: the steps the last release ran are unchanged, and a
/// database it wrote opens in this build, which runs only the steps after them.
#[test]
fn a_database_of_the_last_release_opens_and_its_steps_are_unchanged() {
    let (release, count, expected) = RELEASED;
    let theirs: Vec<&str> = steps::all().take(count).collect();
    assert_eq!(
        theirs.len(),
        count,
        "this build has fewer steps than {release}"
    );
    assert_eq!(
        fingerprint(&theirs),
        expected,
        "a step {release} had changed (fingerprint {:#x})",
        fingerprint(&theirs)
    );
    let mut conn = Connection::open_in_memory().unwrap();
    for step in &theirs {
        conn.execute_batch(step).unwrap();
    }
    // After a consolidation the first step stands for `FOLDED` steps (`run`).
    let offset = steps::FOLDED.saturating_sub(1);
    conn.pragma_update(None, "user_version", (count + offset) as u32)
        .unwrap();
    migrate(&mut conn).unwrap();
    let now = conn
        .pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
        .unwrap();
    assert_eq!(now as usize, schema_version());
}

/// After a consolidation folded the steps up to the floor into one, a database that ran some but not all of
/// them is refused, untouched, naming the floor; one at the floor runs only the steps after; a new one runs all.
#[test]
fn a_database_below_the_floor_is_refused_untouched() {
    let folded = [
        "create table a (x); create table b (x); create table c (x);",
        "create table d (x);",
    ];
    let version = |conn: &Connection| {
        conn.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
            .unwrap()
    };

    let mut below = Connection::open_in_memory().unwrap();
    below
        .execute_batch("create table a (x); pragma user_version = 1;")
        .unwrap();
    let refused = run(&mut below, &folded, 3, "9.9.9").unwrap_err();
    let fail = cw_core::failed_as(&refused, BELOW_FLOOR).expect("refused as below the floor");
    assert!(fail.has("floor", "9.9.9"));
    assert_eq!(version(&below), 1);

    let mut at = Connection::open_in_memory().unwrap();
    at.execute_batch(
        "create table a (x); create table b (x); create table c (x); pragma user_version = 3;",
    )
    .unwrap();
    run(&mut at, &folded, 3, "9.9.9").unwrap();
    assert_eq!(version(&at), 4);

    let mut new = Connection::open_in_memory().unwrap();
    run(&mut new, &folded, 3, "9.9.9").unwrap();
    assert_eq!(version(&new), 4);
}

/// The step that makes prompt presets entries: a chat that went by the preset in use keeps it as its own,
/// one that chose its own keeps it, the preset in use goes, and a preset from before has no entries yet
/// (read from its `blocks`), nothing else kept and is not imported.
#[test]
fn a_chat_that_went_by_the_preset_in_use_keeps_it_as_its_own() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    let before = steps::all()
        .position(|step| step.contains("create table card_prompt_presets"))
        .unwrap();
    for step in steps::all().take(before) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", before as u32)
        .unwrap();
    conn.execute_batch(
        r#"insert into users (id, name, created_at, settings) values (1, 'erin', 0, '{}'), (2, 'odo', 0, '{}');
         insert into prompt_presets (id, user_id, name, blocks, created_at) values
            (1, 1, 'Terse', '[prompt.system]
text = "Write tersely."', 0), (2, 1, 'Noted', '[prompt.authors-note]
text = "Rain."
depth = 2', 0);
         update users set prompt_preset_id = 1 where id = 1;
         insert into chats (id, user_id, title, created_at, updated_at, prompt_preset_own, prompt_preset_id) values
            (1, 1, 'by the one in use', 0, 0, 0, null), (2, 1, 'its own', 0, 0, 1, 2),
            (3, 1, 'the card', 0, 0, 1, null), (4, 2, 'none in use', 0, 0, 0, null);"#,
    )
    .unwrap();
    migrate(&mut conn).unwrap();
    let chats: Vec<Option<i64>> = conn
        .prepare("select prompt_preset_id from chats order by id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(chats, [Some(1), Some(2), None, None]);
    let presets: Vec<(Option<String>, String)> = conn
        .prepare("select entries, kept || imported from prompt_presets order by id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(
        presets,
        [(None, "{}0".to_string()), (None, "{}0".to_string())]
    );
    let gone = |table: &str, column: &str| {
        let sql =
            format!("select count(*) from pragma_table_info('{table}') where name = '{column}'");
        conn.query_row(&sql, [], |r| r.get::<_, i64>(0)).unwrap() == 0
    };
    assert!(gone("users", "prompt_preset_id") && gone("chats", "prompt_preset_own"));
}

/// A folder that ran 229c before a preset's `imported` was stored (229c as at 4e386537) is given the column by
/// the step after it, and a preset saves there.
#[test]
fn a_folder_that_ran_229c_without_imported_gets_it() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    let through = steps::all()
        .position(|step| step.contains("create table prompt_entry_drafts"))
        .unwrap()
        + 1;
    for step in steps::all().take(through) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", through as u32)
        .unwrap();
    conn.execute_batch("insert into users (id, name, created_at) values (1, 'erin', 0);")
        .unwrap();
    migrate(&mut conn).unwrap();
    let saved = conn.execute(
        "insert into prompt_presets (user_id, name, blocks, entries, kept, imported, created_at)
         values (1, 'Noir', '', '[]', '{}', 1, 0)",
        [],
    );
    assert_eq!(saved.map_err(|e| e.to_string()), Ok(1));
}

/// A preset whose entries were stored before they had a `kind` (dcce6f94 to 98f60701: every field on every
/// entry, `slot` and `special` null where not one) opens with its own entries, not Default's.
#[test]
fn a_preset_stored_before_entry_kinds_keeps_its_entries() {
    use cw_prompt::preset::{EntryKind, PromptEntry, Slot, Special};
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    let through = steps::all()
        .position(|step| step.contains("add column imported"))
        .unwrap()
        + 1;
    for step in steps::all().take(through) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", through as u32)
        .unwrap();
    let before = r#"[{"id":1,"name":"","on":true,"role":"system","text":"Write tersely.","slot":null,"special":"main","card_may_replace":false,"depth":null,"order":100},{"id":2,"name":"","on":false,"role":"system","text":"","slot":"chat","special":null,"card_may_replace":false,"depth":null,"order":100},{"id":3,"name":"Note","on":true,"role":"user","text":"Rain.","slot":null,"special":null,"card_may_replace":false,"depth":2,"order":90},{"id":4,"name":"","on":true,"role":"system","text":"","slot":null,"special":"post_history","card_may_replace":true,"depth":null,"order":100}]"#;
    conn.execute(
        "insert into users (id, name, created_at) values (1, 'erin', 0);",
        [],
    )
    .unwrap();
    conn.execute(
        "insert into prompt_presets (user_id, name, blocks, entries, kept, imported, created_at)
         values (1, 'Noir', '', ?1, '{}', 1, 0)",
        [before],
    )
    .unwrap();
    migrate(&mut conn).unwrap();
    let kept: String = conn
        .query_row("select entries from prompt_presets", [], |r| r.get(0))
        .unwrap();
    // The stored JSON itself, so an unreadable form fails here rather than reading as Default's.
    let entries: Vec<PromptEntry> = serde_json::from_str(&kept).unwrap();
    let kinds: Vec<_> = entries.iter().map(|e| e.kind.clone()).collect();
    assert_eq!(
        kinds,
        [
            EntryKind::Special {
                special: Special::Main,
                text: "Write tersely.".to_string(),
                card_may_replace: false
            },
            EntryKind::Slot { slot: Slot::Chat },
            EntryKind::Text {
                text: "Rain.".to_string(),
                depth: Some(2)
            },
            EntryKind::Special {
                special: Special::PostHistory,
                text: String::new(),
                card_may_replace: true
            },
        ]
    );
    let common: Vec<_> = entries
        .iter()
        .map(|e| (e.id, e.name.as_str(), e.on, e.role, e.order))
        .collect();
    assert_eq!(
        common,
        [
            (1, "", true, cw_prompt::Role::System, 100),
            (2, "", false, cw_prompt::Role::System, 100),
            (3, "Note", true, cw_prompt::Role::User, 90),
            (4, "", true, cw_prompt::Role::System, 100),
        ]
    );
}

/// NODES' second build (243k) changes what a kept state holds, so a step empties its states and answers
/// (docs/nodes-spec.md, section 14); chats, their messages and cards stay, and each chat's dial and rhythm
/// with them, a chat set to Off still Off.
#[test]
fn the_reset_of_nodes_empties_its_states_and_answers_only() {
    register_vec();
    let mut conn = Connection::open_in_memory().unwrap();
    let before = steps::all()
        .position(|step| step.contains("delete from nodes_states"))
        .expect("the reset step of NODES' second build");
    for step in steps::all().take(before) {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "user_version", before as u32)
        .unwrap();
    conn.execute_batch(
        r#"insert into users (id, name, created_at) values (1, 'erin', 0);
         insert into cards (id, user_id, title, created_at, updated_at) values (1, 1, 'Card', 0, 0);
         insert into chats (id, user_id, title, created_at, updated_at) values (1, 1, 'a', 0, 0), (2, 1, 'b', 0, 0);
         insert into messages (id, chat_id, role, content, created_at) values
            (1, 1, 'user', 'hi', 0), (2, 1, 'assistant', 'hello', 0), (3, 2, 'assistant', 'hey', 0);
         insert into nodes_states (message_id, kept) values (2, '{"state": {}}'), (3, '{"state": {}}');
         insert into nodes_answers (chat_id, message_id, answer) values (1, 1, '{}'), (2, null, '{}');
         insert into nodes_chats (chat_id, dial, rhythm) values (1, 'off', 'every3'), (2, 'bold', 'every1');"#,
    )
    .unwrap();
    migrate(&mut conn).unwrap();
    let count = |table: &str| -> i64 {
        conn.query_row(&format!("select count(*) from {table}"), [], |r| r.get(0))
            .unwrap()
    };
    assert_eq!((count("nodes_states"), count("nodes_answers")), (0, 0));
    assert_eq!(
        (count("chats"), count("messages"), count("cards")),
        (2, 3, 1)
    );
    let dials: Vec<(String, String)> = conn
        .prepare("select dial, rhythm from nodes_chats order by chat_id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let want = [("off", "every3"), ("bold", "every1")].map(|(d, r)| (d.to_string(), r.to_string()));
    assert_eq!(dials, want);
}
