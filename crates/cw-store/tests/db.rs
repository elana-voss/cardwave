use std::path::PathBuf;

use cw_key::DbKey;
use cw_key::FILE_NAME;
use cw_store::{Db, schema_version};

/// A scratch folder, removed on drop.
struct Scratch(tempfile::TempDir);

impl Scratch {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    fn db(&self) -> PathBuf {
        self.0.path().join(FILE_NAME)
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn file_is_encrypted_and_only_the_right_key_opens_it() {
    const MARK: &str = "ZEBRAMARKERPLAINTEXT";
    let scratch = Scratch::new();
    let key = DbKey::generate().unwrap();
    {
        let db = Db::open(&scratch.db(), &key).unwrap();
        db.with(|c| c.execute("insert into meta values ('mark', ?1)", [MARK]))
            .unwrap();
        // Read the files while the WAL still holds the row.
        for name in [FILE_NAME.to_string(), format!("{FILE_NAME}-wal")] {
            let raw = std::fs::read(scratch.0.path().join(&name)).unwrap();
            assert!(
                !raw.starts_with(b"SQLite format 3"),
                "{name} has a plain header"
            );
            assert!(!contains(&raw, MARK.as_bytes()), "{name} holds plain text");
        }
    }
    assert!(Db::open(&scratch.db(), &DbKey::generate().unwrap()).is_err());

    let reopened = Db::open(&scratch.db(), &DbKey::from_hex(&key.to_hex()).unwrap()).unwrap();
    let mark: String = reopened
        .with(|c| {
            c.query_row("select value from meta where key = 'mark'", [], |r| {
                r.get(0)
            })
        })
        .unwrap();
    assert_eq!(mark, MARK);
}

#[test]
fn schema_is_current_and_wal_is_on() {
    let scratch = Scratch::new();
    let key = DbKey::generate().unwrap();
    for _ in 0..2 {
        let db = Db::open(&scratch.db(), &key).unwrap();
        let (version, journal): (u32, String) = db
            .with(|c| {
                Ok((
                    c.pragma_query_value(None, "user_version", |r| r.get(0))?,
                    c.pragma_query_value(None, "journal_mode", |r| r.get(0))?,
                ))
            })
            .unwrap();
        assert_eq!(version as usize, schema_version());
        assert_eq!(journal, "wal");
    }
}

#[test]
fn text_search_and_vectors_work_in_the_encrypted_file() {
    let scratch = Scratch::new();
    let db = Db::open(&scratch.db(), &DbKey::generate().unwrap()).unwrap();
    let (text_hit, nearest): (i64, i64) = db
        .with(|c| {
            c.execute_batch(
                "create virtual table temp.t using fts5(body, tokenize='trigram');
                 insert into temp.t(rowid, body) values (1, 'a mountain garden'), (2, 'Straßenbahn');
                 create virtual table temp.v using vec0(embedding float[3]);
                 insert into temp.v(rowid, embedding) values (1, '[1, 0, 0]'), (2, '[0, 1, 0]');",
            )?;
            Ok((
                c.query_row("select rowid from temp.t where t match '\"ountai\"'", [], |r| r.get(0))?,
                c.query_row(
                    "select rowid from temp.v where embedding match '[0.1, 0.9, 0]' order by distance limit 1",
                    [],
                    |r| r.get(0),
                )?,
            ))
        })
        .unwrap();
    assert_eq!(text_hit, 1);
    assert_eq!(nearest, 2);
}

#[test]
fn key_hex_is_validated() {
    assert!(DbKey::from_hex("abc").is_err());
    assert!(DbKey::from_hex(&"zz".repeat(32)).is_err());
    assert!(DbKey::from_hex(&"0F".repeat(32)).is_ok());
}

/// A backup whose database a newer Cardwave wrote is told as newer, not as damaged.
#[test]
fn a_backup_from_a_newer_cardwave_is_told_as_newer() {
    let theirs = Scratch::new();
    let key = DbKey::generate().unwrap();
    let db = Db::open(&theirs.db(), &key).unwrap();
    db.with(|c| c.pragma_update(None, "user_version", schema_version() as u32 + 1))
        .unwrap();
    drop(db);
    let mut file = format!("Cardwave backup 1\n{{\"key\":\"{}\"}}\n", key.to_hex()).into_bytes();
    file.extend(std::fs::read(theirs.db()).unwrap());
    let backup = theirs.0.path().join("backup");
    std::fs::write(&backup, file).unwrap();

    let ours = Scratch::new();
    let our_key = DbKey::generate().unwrap();
    let db = Db::open(&ours.db(), &our_key).unwrap();
    let refused =
        cw_store::backup::restore(&db, &our_key, &backup, None, ours.0.path()).unwrap_err();
    let fail = refused.downcast_ref::<cw_core::Fail>().expect("a Fail");
    assert_eq!(
        fail.details.get("what").map(ToString::to_string).as_deref(),
        Some("backup_newer")
    );
}

#[test]
fn undo_of_a_deleted_written_tool_keeps_the_account_limit() {
    use cw_coding::tools::written::{MOST_TOOLS, NewTool, Storage};
    let scratch = Scratch::new();
    let db = Db::open(&scratch.db(), &DbKey::generate().unwrap()).unwrap();
    let user = db
        .with(|c| {
            c.execute("insert into users (name, created_at) values ('u', 0)", [])?;
            Ok::<_, rusqlite::Error>(c.last_insert_rowid())
        })
        .unwrap();
    let tool = |n: usize| NewTool {
        name: format!("tool_{n}"),
        description: String::new(),
        parameters: serde_json::json!({}),
        code: String::new(),
    };
    let first = db.add_written_tool(user, None, &tool(0)).unwrap().unwrap();
    for n in 1..MOST_TOOLS {
        db.add_written_tool(user, None, &tool(n)).unwrap().unwrap();
    }
    db.delete_written_tool(user, first).unwrap();
    db.add_written_tool(user, None, &tool(MOST_TOOLS))
        .unwrap()
        .unwrap();
    assert!(db.restore_written_tool(user, first).unwrap().is_err());
}

/// A restore while another connection holds the write lock is refused as busy
/// after the busy timeout, never retried without end, and the data stays.
#[test]
fn a_restore_while_the_database_is_busy_is_refused_as_busy() {
    let theirs = Scratch::new();
    let key = DbKey::generate().unwrap();
    drop(Db::open(&theirs.db(), &key).unwrap());
    let mut file = format!("Cardwave backup 1\n{{\"key\":\"{}\"}}\n", key.to_hex()).into_bytes();
    file.extend(std::fs::read(theirs.db()).unwrap());
    let backup = theirs.0.path().join("backup");
    std::fs::write(&backup, file).unwrap();

    let ours = Scratch::new();
    let our_key = DbKey::generate().unwrap();
    let db = Db::open(&ours.db(), &our_key).unwrap();
    db.with(|c| c.execute("insert into meta values ('mark', 'kept')", []))
        .unwrap();
    let holder = Db::open(&ours.db(), &our_key).unwrap();
    holder.with(|c| c.execute_batch("begin immediate")).unwrap();

    let refused =
        cw_store::backup::restore(&db, &our_key, &backup, None, ours.0.path()).unwrap_err();
    let fail = refused.downcast_ref::<cw_core::Fail>().expect("a Fail");
    assert_eq!(
        fail.details.get("what").map(ToString::to_string).as_deref(),
        Some("database_busy")
    );
    holder.with(|c| c.execute_batch("rollback")).unwrap();
    let mark: String = db
        .with(|c| {
            c.query_row("select value from meta where key = 'mark'", [], |r| {
                r.get(0)
            })
        })
        .unwrap();
    assert_eq!(mark, "kept");
}

/// An Off refused before the list said how this model is turned off (Anthropic's
/// `between_tools`, so a `disabled` was sent) is forgotten once the list says it,
/// the step the user set kept; a list saying nothing new keeps the refusal.
#[test]
fn a_refused_off_is_forgotten_when_the_list_tells_how_off_is_sent() {
    use cw_provider::kinds::Storage;
    use cw_provider::steps::{Listed, Step, Thinking};
    let scratch = Scratch::new();
    let db = Db::open(&scratch.db(), &DbKey::generate().unwrap()).unwrap();
    let entry = db
        .with(|c| {
            c.execute(
                "insert into users (id, name, created_at) values (1, 'u', 0)",
                [],
            )?;
            c.execute(
                "insert into provider_entries (user_id, name, base_url, api_key, created_at)
                 values (1, 'a', 'https://api.anthropic.com/v1', 'k', 0)",
                [],
            )?;
            Ok(c.last_insert_rowid())
        })
        .unwrap();
    let kept = || -> String {
        db.with(|c| c.query_row("select thinking from model_thinking", [], |r| r.get(0)))
            .unwrap()
    };
    let model = "claude-sonnet-5-5";
    for (refused, after) in [(None, ""), (Some(Step::Light), "light")] {
        db.set_thinking(1, entry, model, Thinking::Cannot(refused))
            .unwrap();
        db.set_listed(1, entry, model, Listed::default()).unwrap();
        assert!(
            kept().starts_with("cannot"),
            "{refused:?}: nothing new said"
        );
        let between_tools = Listed {
            between_tools: true,
            ..Listed::default()
        };
        db.set_listed(1, entry, model, between_tools).unwrap();
        assert_eq!(kept(), after, "{refused:?}");
        db.set_listed(1, entry, model, Listed::default()).unwrap();
    }
}

/// Whether the chat is unread after a continued reply of `stored`, continued
/// from byte 2000, is rewritten whole to `rewritten` and ended by the next start.
fn unread_after_a_rewrite(stored: &str, rewritten: &str) -> i64 {
    use cw_chat::chats::messages::Storage;
    let scratch = Scratch::new();
    let db = Db::open(&scratch.db(), &DbKey::generate().unwrap()).unwrap();
    let (user, message) = db
        .with(|c| {
            c.execute("insert into users (name, created_at) values ('u', 0)", [])?;
            let user = c.last_insert_rowid();
            c.execute(
                "insert into chats (user_id, title, created_at, updated_at) values (?1, 'c', 0, 0)",
                [user],
            )?;
            let chat = c.last_insert_rowid();
            c.execute(
                "insert into messages (chat_id, role, content, complete, continued_from, created_at)
                 values (?1, 'assistant', ?2, 0, 2000, 0)",
                rusqlite::params![chat, stored],
            )?;
            Ok::<_, rusqlite::Error>((user, c.last_insert_rowid()))
        })
        .unwrap();
    db.rewrite_reply(user, message, rewritten).unwrap();
    db.end_unwritten(None).unwrap();
    db.with(|c| c.query_row("select unread from chats", [], |r| r.get(0)))
        .unwrap()
}

/// Rewritten below where the continue began, the reply changed: unread.
#[test]
fn a_continued_reply_rewritten_shorter_is_unread_after_a_restart() {
    assert_eq!(
        unread_after_a_rewrite(&"a".repeat(2000), &"b".repeat(1500)),
        1
    );
}

/// Rewritten back to the text before the continue (its words drifted), nothing
/// changed: the chat stays read.
#[test]
fn a_continued_reply_rewritten_to_its_old_text_stays_read_after_a_restart() {
    let old = "a".repeat(2000);
    assert_eq!(unread_after_a_rewrite(&format!("{old}cc"), &old), 0);
}

/// A backup made up to 0.4.2, its key sealed by ChaCha20-Poly1305 without a `cipher`, still restores by its password.
#[test]
fn a_backup_sealed_by_chacha20_poly1305_still_restores() {
    let theirs = Scratch::new();
    let key = DbKey::generate().unwrap();
    let db = Db::open(&theirs.db(), &key).unwrap();
    db.with(|c| c.execute("insert into meta values ('mark', 'theirs')", []))
        .unwrap();
    drop(db);
    let header = serde_json::json!({
        "sealed": cw_accounts::password::sealed_as_up_to_0_4_2(&key, "harbour"),
    });
    let mut file = format!("Cardwave backup 1\n{header}\n").into_bytes();
    file.extend(std::fs::read(theirs.db()).unwrap());
    let backup = theirs.0.path().join("backup");
    std::fs::write(&backup, file).unwrap();

    let ours = Scratch::new();
    let our_key = DbKey::generate().unwrap();
    let db = Db::open(&ours.db(), &our_key).unwrap();
    let locked =
        cw_store::backup::restore(&db, &our_key, &backup, Some("harbour"), ours.0.path()).unwrap();
    assert!(!locked);
    let mark: String = db
        .with(|c| {
            c.query_row("select value from meta where key = 'mark'", [], |r| {
                r.get(0)
            })
        })
        .unwrap();
    assert_eq!(mark, "theirs");
}

/// Of a card's greeted chats, one holding only its greeting is answered; one where the same character
/// also holds a reply a model wrote is not (`regreet` would refuse it, so only this shows the query).
#[test]
fn greeted_chats_leave_out_a_chat_with_a_reply_by_a_model() {
    use cw_chat::chats::Storage;
    let scratch = Scratch::new();
    let db = Db::open(&scratch.db(), &DbKey::generate().unwrap()).unwrap();
    let (user, card, greeted) = db
        .with(|c| {
            c.execute("insert into users (name, created_at) values ('u', 0)", [])?;
            let user = c.last_insert_rowid();
            c.execute("insert into blobs (hash, data) values (x'00', x'00')", [])?;
            let blob = c.last_insert_rowid();
            c.execute(
                "insert into cards (user_id, title, created_at, updated_at) values (?1, 'Ada', 0, 0)",
                [user],
            )?;
            let card = c.last_insert_rowid();
            c.execute(
                "insert into card_versions (card_id, number, image_id, created_at) values (?1, 1, ?2, 0)",
                [card, blob],
            )?;
            let version = c.last_insert_rowid();
            let mut chats = Vec::new();
            for replied in [false, true] {
                c.execute(
                    "insert into chats (user_id, title, greeted_group, created_at, updated_at)
                     values (?1, 'c', 0, 0, 0)",
                    [user],
                )?;
                let chat = c.last_insert_rowid();
                c.execute(
                    "insert into chat_characters (chat_id, position, version_id, character)
                     values (?1, 0, ?2, 'Ada')",
                    [chat, version],
                )?;
                let speaker = c.last_insert_rowid();
                c.execute(
                    "insert into messages (chat_id, role, speaker_id, content, created_at)
                     values (?1, 'assistant', ?2, 'Hello.', 0)",
                    [chat, speaker],
                )?;
                if replied {
                    let greeting = c.last_insert_rowid();
                    c.execute(
                        "insert into messages (chat_id, parent_id, role, speaker_id, content, model, created_at)
                         values (?1, ?2, 'assistant', ?3, 'Again.', 'm', 0)",
                        [chat, greeting, speaker],
                    )?;
                }
                chats.push(chat);
            }
            Ok::<_, rusqlite::Error>((user, card, chats[0]))
        })
        .unwrap();
    let answered: Vec<i64> = db
        .greeted_chats(user, card)
        .unwrap()
        .iter()
        .map(|g| g.chat_id)
        .collect();
    assert_eq!(answered, [greeted]);
}
