//! The background reading (`read`): cards, then documents, then Search
//! Cardwave's texts (`find.rs`) and the chats' messages, one task at a time.
//! What holds of it is in `reader.rs`'s head.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cw_chat::documents;
use cw_core::PageEvent;
use cw_library::cards;
use cw_provider::embedder::{self, MODEL, Reader};
use cw_search as search;
use cw_search::kept::{ReadRow, UnreadRows};

use super::{BATCH, Search, at_of};
use crate::place::Place;
use crate::{Host, LINE, work};

/// What `read` reads next, with its user and their stamp.
struct Next {
    user: i64,
    stamp: String,
    what: What,
}

/// A card, by its newest version and title, or else a document, by its text, or
/// else rows of Search Cardwave's texts or of the messages.
enum What {
    Card {
        id: i64,
        version: i64,
        title: String,
    },
    Document {
        id: i64,
        text: String,
    },
    Rows(Kind, Vec<(i64, String)>),
}

/// Whose rows are read.
#[derive(Clone, Copy)]
enum Kind {
    Texts,
    Messages,
}

impl Next {
    fn rows(kind: Kind, unread: UnreadRows) -> Self {
        Self {
            user: unread.user,
            stamp: unread.stamp,
            what: What::Rows(kind, unread.rows),
        }
    }
}

/// How many of Search Cardwave's rows or of the messages are read at a time.
const TEXTS_AT_ONCE: usize = 16;

/// The least time between two events a user's pages get of the texts and messages read: each has them count what is left.
const TOLD_EVERY: Duration = Duration::from_secs(1);

/// Who was told of the texts and messages read, and when; those not told of the last are when it is dropped, as the
/// reading ends.
struct Told<'a> {
    state: &'a dyn Host,
    users: HashMap<i64, (Instant, bool)>,
}

impl Told<'_> {
    fn read(&mut self, user: i64) {
        match self.users.get_mut(&user) {
            Some((last, waiting)) if last.elapsed() < TOLD_EVERY => *waiting = true,
            _ => {
                self.state.push(user, &PageEvent::Search);
                self.users.insert(user, (Instant::now(), false));
            }
        }
    }
}

impl Drop for Told<'_> {
    fn drop(&mut self) {
        for (user, (_, waiting)) in &self.users {
            if *waiting {
                self.state.push(*user, &PageEvent::Search);
            }
        }
    }
}

/// The model of `stamp` for `user`'s texts, as the reading asks it: this
/// computer's started where it does not run, a provider's while it is still
/// the user's search kind. None where it cannot be had: it is skipped.
async fn reader_for(
    state: &dyn Host,
    readers: &mut HashMap<String, Reader>,
    user: i64,
    stamp: &str,
) -> Option<Reader> {
    if let Some(reader) = readers.get(stamp) {
        return Some(reader.clone());
    }
    let search = state.search();
    let reader = if stamp == MODEL {
        match search.running().await {
            Ok(running) => Reader::Local(running),
            Err(failure) => {
                search.failed(MODEL, &failure).await;
                state.push_all(&PageEvent::Search);
                return None;
            }
        }
    } else {
        let at = work(state, move |db| at_of(db, user))
            .await
            .ok()
            .flatten()?;
        // Picked otherwise meanwhile: the next round reads by the new one.
        if at.stamp() != stamp {
            return None;
        }
        Reader::At(Arc::new(at))
    };
    readers.insert(stamp.to_string(), reader.clone());
    Some(reader)
}

/// Reads one card after the other, each by its user's model, then one
/// document after the other, then the texts and the messages. Where a model fails it is held back until
/// `RETRY` has passed, and the texts of its stamp are skipped; where it
/// answers but cannot read a card, the card is kept without vectors, not to
/// hold back those after it, and read again when it has another version; a
/// document so is kept without pieces.
pub(super) async fn read(held: Arc<dyn Host>, place: Place) {
    let state = &*held;
    let search = state.search();
    let mut skip = search.skipped();
    let mut told = Told {
        state,
        users: HashMap::new(),
    };
    let mut readers: HashMap<String, Reader> = HashMap::new();
    loop {
        let taken = state.held();
        let skipping = skip.clone();
        let next = work(state, move |db| {
            let mut reading = taken.search().reading();
            let mut skip = skipping;
            // A model removed meanwhile reads nothing more.
            if !taken.search().ready() {
                skip.push(MODEL.to_string());
            }
            let next = db.unread_card(&skip).and_then(|card| match card {
                Some((card, user, version, title, stamp)) => Ok(Some(Next {
                    user,
                    stamp,
                    what: What::Card {
                        id: card,
                        version,
                        title,
                    },
                })),
                None => match documents::next(db, &skip)? {
                    Some((id, user, text, stamp)) => Ok(Some(Next {
                        user,
                        stamp,
                        what: What::Document { id, text },
                    })),
                    None => match db.unread_texts(&skip, TEXTS_AT_ONCE)? {
                        Some(unread) => Ok(Some(Next::rows(Kind::Texts, unread))),
                        None => Ok(db
                            .unread_messages(&skip, TEXTS_AT_ONCE)?
                            .map(|unread| Next::rows(Kind::Messages, unread))),
                    },
                },
            });
            if !matches!(next, Ok(Some(_))) {
                *reading = false;
            }
            Ok(next)
        })
        .await;
        let next = match next {
            Ok(Ok(Some(next))) => next,
            Ok(given_up) => {
                place.release();
                if let Err(failure) = given_up {
                    tracing::error!("the cards to read cannot be found: {failure:#}");
                }
                return;
            }
            Err(failure) => {
                tracing::error!("the reading of the cards broke off: {failure:#}");
                return;
            }
        };
        let Next { user, stamp, what } = next;
        let Some(reader) = reader_for(state, &mut readers, user, &stamp).await else {
            skip.push(stamp);
            continue;
        };
        let read = match what {
            What::Card { id, version, title } => {
                read_card(state, &reader, (id, user, version), title).await
            }
            What::Document { id, text } => read_document(state, &reader, id, user, &text).await,
            What::Rows(kind, rows) => {
                let read = read_rows(state, &reader, kind, rows).await;
                match read {
                    Ok(true) => told.read(user),
                    Ok(false) => state.push(user, &PageEvent::Search),
                    Err(()) => {}
                }
                read
            }
        };
        match read {
            Ok(true) => {}
            Ok(false) => {
                skip.push(stamp.clone());
                readers.remove(&stamp);
            }
            Err(()) => return,
        }
    }
}

/// Reads a card by `reader` and keeps its vectors. False where the model
/// failed; an error where the database did.
async fn read_card(
    state: &dyn Host,
    reader: &Reader,
    (card_id, user, version_id): (i64, i64, i64),
    title: String,
) -> Result<bool, ()> {
    let search = state.search();
    let document = work(state, move |db| cards::document_of(db, version_id)).await;
    let texts = match &document {
        Ok(document) => search::texts(&title, document),
        // The database failing is tried again at the next start of the reading.
        Err(failure) if state.storage().failed_in(failure) => {
            tracing::error!("card {card_id} cannot be read: {failure:#}");
            return Err(());
        }
        // A card whose files cannot be read is read by its title alone.
        Err(_) => vec![vec![title]],
    };
    let stamp = reader.stamp();
    let vectors = match vectors_of(search, reader, &texts).await {
        Ok(vectors) => {
            search.failure().remove(&stamp);
            vectors
        }
        Err(failure) if reader.answers(&search.http, &failure).await => {
            tracing::warn!("card {card_id} cannot be read by the search model: {failure:#}");
            Vec::new()
        }
        Err(failure) => {
            search.failed(&stamp, &failure).await;
            state.push(user, &PageEvent::Search);
            return Ok(false);
        }
    };
    let vectors: Vec<(usize, Vec<f32>)> = vectors
        .into_iter()
        .map(|(field, _, vector)| (field, vector))
        .collect();
    if let Err(failure) = work(state, move |db| {
        db.keep_card_vectors(card_id, version_id, &stamp, &vectors)
    })
    .await
    {
        tracing::error!("card {card_id}'s vectors cannot be kept: {failure:#}");
        return Err(());
    }
    state.push(user, &PageEvent::Search);
    Ok(true)
}

/// Reads a document's pieces by `reader` and keeps them (none where the model
/// cannot read them). False where the model failed; an error where the
/// pieces cannot be kept.
async fn read_document(
    state: &dyn Host,
    reader: &Reader,
    id: i64,
    user: i64,
    text: &str,
) -> Result<bool, ()> {
    let search = state.search();
    let pieces = documents::pieces(text);
    let texts: Vec<Vec<String>> = pieces.iter().map(|piece| vec![piece.clone()]).collect();
    let stamp = reader.stamp();
    let kept = match vectors_of(search, reader, &texts).await {
        Ok(vectors) => {
            let mut kept: Vec<(String, Vec<u8>)> = pieces
                .into_iter()
                .map(|piece| (piece, Vec::new()))
                .collect();
            for (at, _, vector) in vectors {
                kept[at].1.extend(embedder::to_bytes(&vector));
            }
            kept
        }
        Err(failure) if reader.answers(&search.http, &failure).await => {
            tracing::warn!("document {id} cannot be read by the search model: {failure:#}");
            Vec::new()
        }
        Err(failure) => {
            search.failed(&stamp, &failure).await;
            state.push(user, &PageEvent::Search);
            return Ok(false);
        }
    };
    if let Err(failure) = work(state, move |db| documents::keep(db, id, &stamp, &kept)).await {
        tracing::error!("document {id}'s pieces cannot be kept: {failure:#}");
        return Err(());
    }
    state.push(user, &PageEvent::Documents);
    state.push(user, &PageEvent::Search);
    Ok(true)
}

/// Reads `rows` of the kind `kind` by `reader` and keeps their vectors. False
/// where the model failed; an error where the vectors cannot be kept.
async fn read_rows(
    state: &dyn Host,
    reader: &Reader,
    kind: Kind,
    rows: Vec<(i64, String)>,
) -> Result<bool, ()> {
    let Some(read) = rows_read(state, reader, rows).await else {
        return Ok(false);
    };
    let stamp = reader.stamp();
    let kept = work(state, move |db| match kind {
        Kind::Texts => {
            let kept: Vec<(i64, Vec<u8>)> = read
                .into_iter()
                .map(|row| {
                    let vectors = row.pieces.into_iter().flat_map(|(_, vector)| vector);
                    (row.id, vectors.collect())
                })
                .collect();
            db.keep_text_vectors(&stamp, &kept)
        }
        Kind::Messages => db.keep_message_vectors(&stamp, &read),
    })
    .await;
    if let Err(failure) = kept {
        let what = match kind {
            Kind::Texts => "the search's texts'",
            Kind::Messages => "the messages'",
        };
        tracing::error!("{what} vectors cannot be kept: {failure:#}");
        return Err(());
    }
    Ok(true)
}

/// Each of `rows` (its ID and its text) as `reader` reads it, with its pieces'
/// beginnings and vectors; one it answers but cannot read has none, asked one
/// at a time where several were. None where the model failed.
async fn rows_read(
    state: &dyn Host,
    reader: &Reader,
    rows: Vec<(i64, String)>,
) -> Option<Vec<ReadRow>> {
    let search = state.search();
    let unread = |(id, text)| ReadRow {
        id,
        text,
        pieces: Vec::new(),
    };
    let mut done: Vec<ReadRow> = Vec::new();
    let mut asked = vec![rows];
    while let Some(rows) = asked.pop() {
        let texts: Vec<Vec<String>> = rows.iter().map(|(_, text)| vec![text.clone()]).collect();
        match vectors_of(search, reader, &texts).await {
            Ok(vectors) => {
                let mut read: Vec<ReadRow> = rows.into_iter().map(unread).collect();
                for (at, piece, vector) in vectors {
                    let line = piece.chars().take(LINE).collect();
                    read[at].pieces.push((line, embedder::to_bytes(&vector)));
                }
                done.extend(read);
            }
            Err(failure) if reader.answers(&search.http, &failure).await => {
                if rows.len() > 1 {
                    asked.extend(rows.into_iter().map(|row| vec![row]));
                } else {
                    tracing::warn!("a text cannot be read by the search model: {failure:#}");
                    done.extend(rows.into_iter().map(unread));
                }
            }
            Err(failure) => {
                search.failed(&reader.stamp(), &failure).await;
                return None;
            }
        }
    }
    Some(done)
}

/// The vectors of a card's `texts` (by field), each with its field and piece: every
/// text in pieces, asked for `BATCH` pieces at a time.
async fn vectors_of(
    search: &Search,
    reader: &Reader,
    texts: &[Vec<String>],
) -> anyhow::Result<Vec<(usize, String, Vec<f32>)>> {
    let mut pieces = Vec::new();
    for (field, texts) in texts.iter().enumerate() {
        for text in texts {
            for piece in reader.chunks(&search.http, text).await? {
                pieces.push((field, piece));
            }
        }
    }
    let mut vectors = Vec::new();
    for batch in pieces.chunks(BATCH) {
        let only: Vec<String> = batch.iter().map(|(_, piece)| piece.clone()).collect();
        let read = reader.embed(&search.http, &only).await?;
        vectors.extend(
            batch
                .iter()
                .zip(read)
                .map(|((field, piece), vector)| (*field, piece.clone(), vector)),
        );
    }
    Ok(vectors)
}
