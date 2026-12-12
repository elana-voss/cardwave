//! The vectors of cards, texts and messages that searches read, kept in memory beside the connection until no search
//! used them for a while (`Db::forget_idle`): read at each search, 20,000 took longer than a search may, as SQLCipher
//! decrypts every page they fill. They mend themselves: each search reads the rows' keys alone, from an index, loads
//! those not held and drops those gone, so no write needs a hook.
//! Trap: this rests on a key never standing for another vector. The rows' IDs are never used again (`autoincrement`);
//! a row of `search_texts` is given its vector in place, so the model is part of its key. A restored database is
//! another one, so `backup_sql` forgets them all. Called with the connection held, which is taken before them.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::sync::{Arc, Mutex, TryLockError};
use std::time::{Duration, Instant};

use cw_core::lock;
use rusqlite::{Connection, Row};

use crate::Db;

/// What a search holds of one kind, by the rows' keys.
pub(crate) type Rows<K, V> = Arc<HashMap<K, Arc<V>>>;

/// The vectors of one kind, with when a search last used them, where one did.
pub(crate) struct Held<K, V>(Mutex<Option<(Instant, Rows<K, V>)>>);

impl<K, V> Default for Held<K, V> {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

impl<K: Eq + Hash + Clone, V> Held<K, V> {
    /// The rows now: `keys` selects the keys there are, `rows` the rows of the IDs `?1` (a JSON list), which `key` and
    /// `row` read; `id` is a key's.
    fn now(
        &self,
        conn: &Connection,
        (keys, rows): (&str, &str),
        id: impl Fn(&K) -> i64,
        key: impl Fn(&Row<'_>) -> rusqlite::Result<K>,
        row: impl Fn(&Row<'_>) -> rusqlite::Result<V>,
    ) -> rusqlite::Result<Rows<K, V>> {
        let mut held = lock(&self.0);
        let (used, held) = held.get_or_insert_with(|| (Instant::now(), Rows::default()));
        let there: HashSet<K> = conn
            .prepare_cached(keys)?
            .query_map([], &key)?
            .collect::<rusqlite::Result<_>>()?;
        let missing: Vec<i64> = there
            .iter()
            .filter(|key| !held.contains_key(*key))
            .map(id)
            .collect();
        if !missing.is_empty() || there.len() != held.len() {
            let mut query = conn.prepare_cached(rows)?;
            let new: Vec<(K, V)> = query
                .query_map([serde_json::json!(missing).to_string()], |r| {
                    Ok((key(r)?, row(r)?))
                })?
                .collect::<rusqlite::Result<_>>()?;
            let held = Arc::make_mut(held);
            held.retain(|key, _| there.contains(key));
            held.extend(new.into_iter().map(|(key, row)| (key, Arc::new(row))));
        }
        *used = Instant::now();
        Ok(held.clone())
    }

    fn forget(&self) {
        *lock(&self.0) = None;
    }

    /// Lets them go where no search used them for `idle`; those a search is reading now stay.
    fn forget_idle(&self, idle: Duration) {
        let mut held = match self.0.try_lock() {
            Ok(held) => held,
            Err(TryLockError::Poisoned(held)) => held.into_inner(),
            Err(TryLockError::WouldBlock) => return,
        };
        if held
            .as_ref()
            .is_some_and(|(used, _)| used.elapsed() >= idle)
        {
            *held = None;
        }
    }
}

/// The vectors held of each kind.
#[derive(Default)]
pub(crate) struct Vectors {
    cards: Held<i64, CardPiece>,
    texts: Held<(i64, String), TextVectors>,
    messages: Held<i64, MessagePiece>,
}

/// A piece of a card: whose it is, the stamp of the model that read it and its vector.
pub(crate) struct CardPiece {
    pub card: i64,
    pub model: String,
    pub embedding: Vec<u8>,
}

/// The cards' pieces as `cw_search::rank` takes them: card, model's stamp, vector.
pub(crate) fn card_pieces(
    pieces: &Rows<i64, CardPiece>,
) -> impl Iterator<Item = (i64, &str, &[u8])> {
    pieces
        .values()
        .map(|p| (p.card, p.model.as_str(), p.embedding.as_slice()))
}

/// A row of `search_texts`: its user and the vectors of its pieces one after the other, none where the model could
/// not read it. Its key is its ID and the stamp of the model.
pub(crate) struct TextVectors {
    pub user: i64,
    pub embedding: Vec<u8>,
}

/// A piece of a message: whose it is, the stamp of the model that read it, how the piece begins and its vector.
pub(crate) struct MessagePiece {
    pub message_id: i64,
    pub user: i64,
    pub model: String,
    pub line: String,
    pub embedding: Vec<u8>,
}

impl Vectors {
    /// Those of `card_chunks`.
    pub(crate) fn cards(&self, conn: &Connection) -> rusqlite::Result<Rows<i64, CardPiece>> {
        self.cards.now(
            conn,
            (
                "select id from card_chunks indexed by card_chunks_by_card",
                "select ch.id, ch.card_id, s.model, ch.embedding
                 from card_chunks ch join card_search s on s.card_id = ch.card_id
                 where ch.id in (select value from json_each(?1))",
            ),
            |id| *id,
            |r| r.get(0),
            |r| {
                Ok(CardPiece {
                    card: r.get(1)?,
                    model: r.get(2)?,
                    embedding: r.get(3)?,
                })
            },
        )
    }

    /// Those of `search_texts`.
    pub(crate) fn texts(
        &self,
        conn: &Connection,
    ) -> rusqlite::Result<Rows<(i64, String), TextVectors>> {
        self.texts.now(
            conn,
            (
                "select id, model from search_texts where model is not null",
                "select id, model, user_id, embedding from search_texts
                 where model is not null and id in (select value from json_each(?1))",
            ),
            |(id, _)| *id,
            |r| Ok((r.get(0)?, r.get(1)?)),
            |r| {
                Ok(TextVectors {
                    user: r.get(2)?,
                    embedding: r.get(3)?,
                })
            },
        )
    }

    /// Those of `message_vectors`.
    pub(crate) fn messages(&self, conn: &Connection) -> rusqlite::Result<Rows<i64, MessagePiece>> {
        self.messages.now(
            conn,
            (
                "select id from message_vectors indexed by message_vectors_by_message",
                "select v.id, v.message_id, c.user_id, v.model, v.line, v.embedding
                 from message_vectors v join messages m on m.id = v.message_id join chats c on c.id = m.chat_id
                 where v.id in (select value from json_each(?1))",
            ),
            |id| *id,
            |r| r.get(0),
            |r| {
                Ok(MessagePiece {
                    message_id: r.get(1)?,
                    user: r.get(2)?,
                    model: r.get(3)?,
                    line: r.get(4)?,
                    embedding: r.get(5)?,
                })
            },
        )
    }

    /// Lets all go.
    pub(crate) fn forget(&self) {
        self.cards.forget();
        self.texts.forget();
        self.messages.forget();
    }
}

impl Db {
    /// Lets the vectors go that no search used for `idle`.
    pub fn forget_idle(&self, idle: Duration) {
        self.vectors.cards.forget_idle(idle);
        self.vectors.texts.forget_idle(idle);
        self.vectors.messages.forget_idle(idle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cw_key::DbKey;
    use cw_provider::embedder::{MODEL, to_bytes};
    use cw_search::Index;
    use cw_search::kept::Storage;

    /// A database in memory with the user 1, their card 1 and their lorebook 1.
    fn db() -> Db {
        let db = Db::open(":memory:".as_ref(), &DbKey::generate().unwrap()).unwrap();
        db.with(|conn| {
            conn.pragma_update(None, "foreign_keys", false)?;
            conn.execute("insert into cards (id, user_id, title, created_at, updated_at) values (1, 1, 'Ann', 0, 0)", [])
        })
        .unwrap();
        db
    }

    fn put_text(db: &Db, text: &str, model: &str, vector: &[f32]) {
        db.with(|conn| {
            conn.execute("delete from search_texts", [])?;
            conn.execute(
                "insert into search_texts (user_id, lorebook_id, title, text, model, embedding)
                 values (1, 1, 'Book', ?1, ?2, ?3)",
                rusqlite::params![text, model, to_bytes(vector)],
            )
        })
        .unwrap();
    }

    fn near(found: Vec<(i64, f32)>) -> Vec<f32> {
        found.into_iter().map(|(_, near)| near).collect()
    }

    #[test]
    fn vectors_no_search_used_for_a_while_are_let_go_and_read_anew() {
        let db = db();
        put_text(&db, "old", MODEL, &[1.0, 0.0]);
        db.keep_card_vectors(1, 1, MODEL, &[(0, vec![1.0, 0.0])])
            .unwrap();
        let search = || {
            assert_eq!(near(db.near_texts(1, &[1.0, 0.0]).unwrap()), [1.0]);
            assert_eq!(near(db.near_cards(1, &[1.0, 0.0]).unwrap()), [1.0]);
            cw_search::messages::Storage::near_messages(&db, 1, &[1.0, 0.0]).unwrap();
        };
        let held = || {
            [
                lock(&db.vectors.cards.0).is_some(),
                lock(&db.vectors.texts.0).is_some(),
                lock(&db.vectors.messages.0).is_some(),
            ]
        };
        search();
        db.forget_idle(Duration::from_secs(60));
        assert_eq!(held(), [true; 3]);
        db.forget_idle(Duration::ZERO);
        assert_eq!(held(), [false; 3]);
        search();
    }

    #[test]
    fn a_row_written_anew_is_searched_by_its_new_vector() {
        let db = db();
        for vector in [[1.0, 0.0], [0.0, 1.0]] {
            put_text(&db, "text", MODEL, &vector);
            db.keep_card_vectors(1, 1, MODEL, &[(0, vector.to_vec())])
                .unwrap();
            assert_eq!(near(db.near_texts(1, &vector).unwrap()), [1.0]);
            assert_eq!(near(db.near_cards(1, &vector).unwrap()), [1.0]);
        }
    }

    #[test]
    fn a_text_read_by_another_model_is_searched_by_its_new_vector() {
        let db = db();
        put_text(&db, "text", "another", &[1.0, 0.0]);
        assert!(db.near_texts(1, &[0.0, 1.0]).unwrap().is_empty());
        let id = db
            .with(|c| c.query_row("select id from search_texts", [], |r| r.get(0)))
            .unwrap();
        db.keep_text_vectors(MODEL, &[(id, to_bytes(&[0.0, 1.0]))])
            .unwrap();
        assert_eq!(near(db.near_texts(1, &[0.0, 1.0]).unwrap()), [1.0]);
        // One the model could not read is near nothing.
        db.keep_text_vectors("another", &[(id, Vec::new())])
            .unwrap();
        db.near_texts(1, &[0.0, 1.0]).unwrap();
        db.keep_text_vectors(MODEL, &[(id, Vec::new())]).unwrap();
        assert!(db.near_texts(1, &[0.0, 1.0]).unwrap().is_empty());
    }
}
