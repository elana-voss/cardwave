//! The lorebooks of a chat: which lore it has (from its characters' cards, the
//! library, what it took along), what it leaves out, and setting that.
//! `cw_store::lorebooks::HAD` says which lore a chat has.

use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};

use anyhow::ensure;
use cw_ccv4::{Document, mapping};
use cw_core::{Code, Fail, NotFound};
use cw_library::cards;
use cw_library::{lorebooks, settings};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Storage, ensure_kept, get, participants};

/// Where a chat has lore from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LoreSource {
    /// A card of the chat's characters.
    CardId(i64),
    /// A lorebook of the library that the chat took along.
    LorebookId(i64),
}

/// One lorebook entry, as a chat shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Lore {
    #[serde(flatten)]
    #[ts(flatten)]
    pub source: LoreSource,
    /// The entry in its card or its lorebook, `lore.ID`.
    pub reference: String,
    pub name: String,
}

/// One lorebook of a chat: one its characters bring along, or one of the
/// library, which is attached to a card of its characters or which the chat
/// took along.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ChatLorebook {
    #[serde(flatten)]
    #[ts(flatten)]
    pub source: LoreSource,
    /// The lorebook in its card or its document, `lorebook.ID`.
    pub reference: String,
    pub name: String,
    /// False while the chat leaves it out of its prompts.
    pub on: bool,
    /// Its entries, as its card or its document names them, `lore.ID`: what
    /// the chat can leave out of it.
    pub entries: Vec<String>,
    /// Its entries that the chat leaves out by themselves.
    pub removed: Vec<Lore>,
    /// A lorebook of the library that is in the Trash: the chat has it until
    /// it is deleted for good.
    pub trashed: bool,
    /// The chat took it along itself, and can let it go. One it has through
    /// its characters or their cards alone comes and goes with them.
    pub taken: bool,
    /// A lorebook of the library for every chat: it is taken off in its own
    /// settings, not in the chat.
    pub everywhere: bool,
    /// One of the chat's persona: it is taken off in the persona.
    pub persona: bool,
}

/// The chat's characters, each as the card it is from, that card's document
/// in the version the chat is pinned to, and the character's ID in it.
fn sources(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
) -> anyhow::Result<Vec<(i64, Document, String)>> {
    get(db, user, chat_id)?.ok_or(NotFound("chat"))?;
    let language = settings::get(db, user)?.language;
    let mut sources = Vec::new();
    for participant in participants(db, user, chat_id)? {
        let card_id =
            cards::card_of(db, user, participant.version_id)?.ok_or(NotFound("card version"))?;
        let document = cards::document_of(db, participant.version_id)?;
        let character = document
            .in_language(&participant.character, &language)
            .to_string();
        sources.push((card_id, document, character));
    }
    Ok(sources)
}

/// A lorebook with all its entries.
struct Book {
    lorebook: Lore,
    entries: Vec<Lore>,
    /// See [`ChatLorebook::trashed`], [`ChatLorebook::taken`],
    /// [`ChatLorebook::everywhere`] and [`ChatLorebook::persona`].
    trashed: bool,
    taken: bool,
    everywhere: bool,
    persona: bool,
}

/// What a chat leaves out of its lore, as references by where the lore is from.
type Off = HashMap<LoreSource, HashSet<String>>;

/// The lorebooks that reach the prompts of `characters`, each once, in the
/// characters' order. A character is given as the card it is from, that card's
/// document and its ID in it, owned (as [`sources`] reads them) or borrowed.
fn books(characters: &[(i64, impl Borrow<Document>, impl AsRef<str>)]) -> Vec<Book> {
    let mut books: Vec<Book> = Vec::new();
    // Per lorebook, the entries it has so far. Characters of one card may be pinned
    // to different versions of it: what either version lists is an entry, once.
    let mut seen: Vec<HashSet<&str>> = Vec::new();
    for (card_id, document, character) in characters {
        let (card_id, document): (i64, &Document) = (*card_id, document.borrow());
        let source = LoreSource::CardId(card_id);
        let lore = |reference: &str| Lore {
            source,
            reference: reference.to_string(),
            name: mapping::lore_name(document, reference),
        };
        for reference in mapping::lorebooks(document, character.as_ref()) {
            let known = books.iter().position(|book| {
                book.lorebook.source == source && book.lorebook.reference == reference
            });
            let at = match known {
                Some(at) => at,
                None => {
                    books.push(Book {
                        lorebook: lore(reference),
                        entries: Vec::new(),
                        trashed: false,
                        taken: false,
                        everywhere: false,
                        persona: false,
                    });
                    seen.push(HashSet::new());
                    books.len() - 1
                }
            };
            for entry in mapping::entries(document, reference) {
                if seen[at].insert(entry) {
                    books[at].entries.push(lore(entry));
                }
            }
        }
    }
    books
}

/// The lorebooks of a chat with `characters`: those the characters bring (see
/// [`books`]), then those of the library that the chat has (see
/// [`lorebooks::of_chat`]).
fn books_of(
    db: &dyn Storage,
    chat_id: i64,
    characters: &[(i64, impl Borrow<Document>, impl AsRef<str>)],
) -> anyhow::Result<Vec<Book>> {
    let mut books = books(characters);
    for taken in lorebooks::of_chat(db, chat_id)? {
        let source = LoreSource::LorebookId(taken.id);
        let entries = mapping::entries(&taken.document, &taken.reference)
            .into_iter()
            .map(|entry| Lore {
                source,
                reference: entry.to_string(),
                name: mapping::lore_name(&taken.document, entry),
            })
            .collect();
        let lorebook = Lore {
            source,
            reference: taken.reference,
            name: taken.name,
        };
        books.push(Book {
            lorebook,
            entries,
            trashed: taken.trashed,
            taken: taken.by_chat,
            everywhere: taken.everywhere,
            persona: taken.persona,
        });
    }
    Ok(books)
}

/// What the chat leaves out of its lore: of its cards' and of the lorebooks it
/// took from the library.
pub(super) fn lore_off(db: &dyn Storage, chat_id: i64) -> anyhow::Result<Off> {
    let rows = db.lore_off(chat_id)?;
    let mut off = Off::new();
    for (of_library, id, reference) in rows {
        let source = if of_library {
            LoreSource::LorebookId(id)
        } else {
            LoreSource::CardId(id)
        };
        off.entry(source).or_default().insert(reference);
    }
    Ok(off)
}

/// The lorebooks of a chat, with what the chat leaves out: those its
/// characters bring, then those of the library that are attached to their
/// cards, then those it took from the library itself.
pub fn lorebooks(db: &dyn Storage, user: i64, chat_id: i64) -> anyhow::Result<Vec<ChatLorebook>> {
    lorebooks_of(db, chat_id, &sources(db, user, chat_id)?)
}

/// [`lorebooks`] for a caller that has read the chat's characters already:
/// each as its card, that card's document and the character's ID in it.
pub fn lorebooks_of(
    db: &dyn Storage,
    chat_id: i64,
    characters: &[(i64, impl Borrow<Document>, impl AsRef<str>)],
) -> anyhow::Result<Vec<ChatLorebook>> {
    Ok(shown(
        books_of(db, chat_id, characters)?,
        &lore_off(db, chat_id)?,
    ))
}

/// `books` as a chat shows them, which leaves `off` out.
fn shown(books: Vec<Book>, off: &Off) -> Vec<ChatLorebook> {
    let is_off = |lore: &Lore| {
        off.get(&lore.source)
            .is_some_and(|off| off.contains(&lore.reference))
    };
    books
        .into_iter()
        .map(
            |Book {
                 lorebook,
                 entries,
                 trashed,
                 taken,
                 everywhere,
                 persona,
             }| ChatLorebook {
                on: !is_off(&lorebook),
                entries: entries
                    .iter()
                    .map(|entry| entry.reference.clone())
                    .collect(),
                removed: entries.into_iter().filter(is_off).collect(),
                source: lorebook.source,
                reference: lorebook.reference,
                name: lorebook.name,
                trashed,
                taken,
                everywhere,
                persona,
            },
        )
        .collect()
}

/// Leaves a lorebook or one of its entries out of the chat's prompts, or
/// takes it back in, from the next reply on. `reference` names it in the card
/// or the library's lorebook `source`; it has to be a lorebook of the chat or
/// an entry of one. Not in a chat that is in the Trash. Answers with the
/// chat's lorebooks as they then are.
pub fn set_lore(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    source: LoreSource,
    reference: &str,
    on: bool,
) -> anyhow::Result<Vec<ChatLorebook>> {
    ensure_kept(db, user, chat_id)?;
    let books = books_of(db, chat_id, &sources(db, user, chat_id)?)?;
    let known = books.iter().any(|book| {
        std::iter::once(&book.lorebook)
            .chain(&book.entries)
            .any(|lore| lore.source == source && lore.reference == reference)
    });
    ensure!(
        known,
        Fail::said(
            Code::NotPossible,
            "the chat has no such lorebook or lorebook entry"
        )
        .with("what", "chat_lore")
    );
    db.set_lore_off(chat_id, source, reference, on)?;
    Ok(shown(books, &lore_off(db, chat_id)?))
}

/// Takes a lorebook of the library along in the chat: its entries reach the
/// chat's prompts from the next reply on. Not in a chat that is in the Trash,
/// and not a lorebook that is there. One the chat has already stays as it is.
/// Answers with the chat's lorebooks as they then are.
pub fn add_lorebook(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    lorebook_id: i64,
) -> anyhow::Result<Vec<ChatLorebook>> {
    ensure_kept(db, user, chat_id)?;
    lorebooks::ensure_usable(db, user, lorebook_id)?;
    db.take_lorebook(chat_id, lorebook_id)?;
    lorebooks(db, user, chat_id)
}

/// Lets a lorebook of the library that the chat took along go from the chat,
/// from the next reply on, and forgets what the chat had left out of it. One
/// that is attached to a card of the chat's characters as well stays in the
/// chat as it is. The lorebook stays in the library. Not in a chat that is in
/// the Trash.
pub fn remove_lorebook(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    lorebook_id: i64,
) -> anyhow::Result<Vec<ChatLorebook>> {
    ensure_kept(db, user, chat_id)?;
    let gone = lorebooks::Storage::drop_chat_lorebook(db, chat_id, lorebook_id)?;
    ensure!(
        gone,
        Fail::said(Code::NotPossible, "the chat has no such lorebook")
            .with("what", "chat_lorebook")
    );
    lorebooks(db, user, chat_id)
}
