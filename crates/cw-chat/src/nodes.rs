//! NODES in a chat (docs/nodes-spec.md, sections 11 and 14): the state in force
//! ([`start_of`]: the nearest earlier reply of the branch carrying one, else a
//! setup turn), the run of a turn through `cw-nodes` ([`play`]), keeping it
//! ([`keep`]), Start over ([`start_over`]) and the chat's dial and rhythm
//! ([`dial_of`], [`set_dial`]). A reply's turn and block ([`reply_turn`], with
//! the director's call of `nodes/director.rs`) and Continue's kept block
//! ([`continued`]), both where [`runs_as`] holds; for the side panel's part
//! (spec 13), whether NODES can run ([`can_run`]) and the testing view ([`shown`]).
//!
//! Traps: a state is found by the message the reply follows, that message
//! included, so versions, deletes, Undo and "Try another way from here" need
//! nothing of their own; a stored state that no longer reads counts as none,
//! as a reset (spec 14). A character is its chat number. Where the part is
//! hidden, the routes refuse the dial and Start over (`server/src/api/nodes.rs`).
use anyhow::Context;
use cw_core::NotFound;
use cw_library::settings::Experimental;
use cw_nodes::director::{Numbers, numbers};
use cw_nodes::{
    Answer, Dial, Dice, Due, Kept, KeptAnswer, Pool, Rhythm, Run, State, block, play_turn,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

mod director;

pub use director::{Ask, Asked, Turn, call, prepare};
use director::{Director, again, finish};

use crate::chats::characters::participants;
use crate::chats::get;

/// What NODES keeps of a chat in the database, which `cw_store::nodes` gives.
pub trait Storage {
    /// The kept reply nearest `message_id` of the chat up its branch, itself
    /// included, deleted messages left out.
    fn nodes_in_force(&self, chat_id: i64, message_id: i64) -> anyhow::Result<Option<InForce>>;
    /// The kept reply (`Kept` as JSON) on `message_id` itself, none elsewhere.
    fn nodes_kept(&self, message_id: i64) -> anyhow::Result<Option<String>>;
    /// The record's turn of each of `message_ids` that kept a reply readable
    /// as JSON, by message.
    fn nodes_turns(&self, message_ids: &[i64]) -> anyhow::Result<Vec<(i64, i64)>>;
    /// The answer (`KeptAnswer` as JSON) kept on `message_id`, or on the chat
    /// where none.
    fn nodes_answer(&self, chat_id: i64, message_id: Option<i64>)
    -> anyhow::Result<Option<String>>;
    /// In one transaction: `kept` on the reply `reply_id` of the chat, replacing
    /// one there, and `answer` on `follows` (the chat where none) in place of
    /// the one there; none given clears it. Only where the reply in force for
    /// `follows` is still `from`, the one the turn began from (none: none in
    /// force); whether it was kept.
    fn keep_nodes(
        &self,
        chat_id: i64,
        reply_id: i64,
        kept: (&str, Option<i64>),
        answer: (Option<i64>, Option<&str>),
    ) -> anyhow::Result<bool>;
    /// The chat's dial and rhythm as stored; none where never set.
    fn nodes_dial(&self, chat_id: i64) -> anyhow::Result<Option<(String, String)>>;
    fn set_nodes_dial(&self, chat_id: i64, dial: &str, rhythm: &str) -> anyhow::Result<()>;
    /// Removes the chat's kept states and answers on every branch.
    fn clear_nodes(&self, chat_id: i64) -> anyhow::Result<()>;
}

/// The kept reply in force: its message, the message it follows and what it
/// kept (`Kept` as JSON).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InForce {
    pub reply: i64,
    pub follows: Option<i64>,
    pub kept: String,
}

/// A chat's dial: Off runs no turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatDial {
    Off,
    On(Dial),
}

/// Where a turn starts: the state and pool in force, and which run of the
/// director it takes (`Run::Setup` where none was in force), and the reply
/// whose state it is (none where none was in force).
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    pub state: State,
    pub pool: Pool,
    pub run: Run,
    pub from: Option<i64>,
}

/// A turn played: what the reply keeps (its `block` empty, for the caller to
/// set), the answer as it came where one was given, the director's line and
/// the reply its start was in force on ([`Start::from`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    pub kept: Kept,
    pub answer: Option<KeptAnswer>,
    line: Option<String>,
    pub from: Option<i64>,
}

/// The state in force for a reply following `follows` (none: the chat's
/// start) in a chat already found, the chat's characters joined or left since.
pub fn start_of(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat_id: i64,
    follows: Option<i64>,
) -> anyhow::Result<Start> {
    let kept = match follows {
        Some(message) => db.nodes_in_force(chat_id, message)?,
        None => None,
    };
    let from = kept.as_ref().map(|kept| kept.reply);
    let read = kept.map(|kept| Kept::from_json(&kept.kept)).transpose();
    let setup = Start {
        state: State::default(),
        pool: Pool::default(),
        run: Run::Setup,
        from,
    };
    let mut start = match read {
        Ok(Some(kept)) => Start {
            state: kept.state,
            pool: kept.pool,
            run: Run::Director,
            from,
        },
        Ok(None) => setup,
        Err(why) => {
            // A state of an older form, as after a reset: the chat is set up anew.
            tracing::warn!("chat {chat_id}: a kept NODES state does not read ({why}); set up anew");
            setup
        }
    };
    let present: Vec<String> = participants(db, user, chat_id)?
        .iter()
        .map(|participant| participant.id.to_string())
        .collect();
    let gone: Vec<String> = start
        .state
        .characters()
        .map(|(id, _)| id.to_string())
        .filter(|id| !present.contains(id))
        .collect();
    for id in gone {
        start.state.leave(&id);
        start.pool.character_left(&id);
    }
    for id in &present {
        start.state.join(id);
    }
    Ok(start)
}

/// Plays a turn from `start`: `answer`, the director's text where it ran, read
/// and applied, then steps 3 to 6 with the caller's dice.
pub fn play(
    start: Start,
    answer: Option<&str>,
    (dial, rhythm): (Dial, Rhythm),
    dice: &mut Dice,
) -> Played {
    let answer = answer.map(|text| (text, numbers(dial, rhythm, &start.state, &start.pool)));
    play_read(start, answer, false, dial, dice)
}

/// [`play`] with the director's two numbers its answer is read by, worked
/// out once where its prompt was built; `failed`: a run that gave no answer
/// to read (failed, timed out, cut), marked as one not read.
fn play_read(
    start: Start,
    answer: Option<(&str, Numbers)>,
    failed: bool,
    dial: Dial,
    dice: &mut Dice,
) -> Played {
    let Start {
        mut state,
        mut pool,
        run,
        from,
    } = start;
    let (mut changes, mut line, mut kept_answer) = (Vec::new(), None, None);
    if let Some((text, numbers)) = answer {
        kept_answer = Some(
            match Answer::read(text, run, dial, numbers, &state, &pool) {
                Ok(read) => {
                    let applied = read.apply(&mut state, &mut pool);
                    changes = applied.changes;
                    line = applied.line;
                    KeptAnswer {
                        run,
                        text: text.to_string(),
                        verdicts: applied.verdicts,
                        unread: None,
                    }
                }
                Err(why) => KeptAnswer {
                    run,
                    text: text.to_string(),
                    verdicts: Vec::new(),
                    unread: Some(why),
                },
            },
        );
    }
    // Whether the director's answer was read; none where it did not run.
    let read = match failed {
        true => Some(false),
        false => read(kept_answer.as_ref()),
    };
    // An answer read (or a kept one played again): scene nodes are ready.
    let record = play_turn(
        &mut state,
        &mut pool,
        dial,
        dice,
        &changes,
        read == Some(true),
    );
    ran(&mut state, read);
    Played {
        kept: Kept {
            state,
            pool,
            record,
            block: String::new(),
        },
        answer: kept_answer,
        line,
        from,
    }
}

/// Whether the director's answer was read; none where it gave none.
fn read(answer: Option<&KeptAnswer>) -> Option<bool> {
    answer.map(|answer| answer.unread.is_none())
}

/// Notes the director's run in the turn just played (after `play_turn`, which
/// sets why it is due): an answer read (`Some(true)`) makes the turn its last
/// run; a run that failed, timed out, was cut or did not read (`Some(false)`)
/// leaves the last run as it was and makes it due on the next turn (spec 10),
/// over a node fired; no run (`None`) changes nothing.
fn ran(state: &mut State, read: Option<bool>) {
    match read {
        Some(true) => state.director_ran(),
        Some(false) => state.set_due(Some(Due::RunFailed)),
        None => {}
    }
}

/// Keeps a played turn: its state on the reply, its answer on the message
/// the reply follows (the chat where none), in one transaction. A turn without
/// a new answer (not due, failed, timed out) clears the one kept there, so the
/// view and Write again show and replay none. Nothing is kept where the state
/// in force changed since the turn began (Start over meanwhile); whether it was.
pub fn keep(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat_id: i64,
    reply_id: i64,
    follows: Option<i64>,
    played: &Played,
) -> anyhow::Result<bool> {
    get(db, user, chat_id)?.ok_or(NotFound("chat"))?;
    let answer = played.answer.as_ref().map(KeptAnswer::to_json);
    db.keep_nodes(
        chat_id,
        reply_id,
        (&played.kept.to_json(), played.from),
        (follows, answer.as_deref()),
    )
}

/// The answer kept for a reply following `follows`; one that no longer reads
/// is taken as none, as a state (spec 14).
fn kept_answer(
    db: &dyn crate::chats::Storage,
    chat_id: i64,
    follows: Option<i64>,
) -> anyhow::Result<Option<KeptAnswer>> {
    let Some(json) = db.nodes_answer(chat_id, follows)? else {
        return Ok(None);
    };
    match KeptAnswer::from_json(&json) {
        Ok(answer) => Ok(Some(answer)),
        Err(why) => {
            tracing::warn!("chat {chat_id}: a kept NODES answer does not read ({why})");
            Ok(None)
        }
    }
}

/// The reply a turn is played for: the message it follows, whether it is
/// Write again and who replies (`speaker` its chat number), built once per
/// reply.
#[derive(Clone, Debug)]
pub struct ForReply {
    pub follows: Option<i64>,
    pub again: bool,
    pub speaker: String,
    pub name: String,
}

/// The turn of a character's reply (spec 3, steps 1 and 3 to 8) as [`prepare`]
/// began it, played on that same start: the answer kept (Write again), else
/// what the director's call gave ([`finish`]), else none for a setup run, else
/// without the director. Its block is set to at most a tenth of the model's
/// `window`, for the caller to send and then [`keep`]; none where the call
/// was stopped or never made, or a setup run had no answer it could use.
pub fn reply_turn(turn: Turn, window: usize, dice: &mut Dice) -> Option<Played> {
    let Turn {
        dial,
        rhythm,
        start,
        director,
    } = turn;
    let mut played = match director {
        Director::Again(answer) => again(start, &answer, (dial, rhythm), dice),
        Director::Asked(asked) => finish(start, &asked, dial, dice)?,
        // A call due but never made counts as one stopped.
        Director::Due(_) => return None,
        Director::NotDue if start.run == Run::Setup => return None,
        Director::NotDue => play_read(start, None, false, dial, dice),
    };
    // The scene line stands where the director's answer was read now or
    // played again (spec 8); an unread one stated no scene.
    let directed = read(played.answer.as_ref()) == Some(true);
    let line = played.line.clone();
    played.kept.block = block(
        &mut played.kept.state,
        &played.kept.pool,
        line.as_deref(),
        directed,
        window,
        &cw_prompt::tokens::estimate,
    );
    Some(played)
}

/// The block kept with the reply `reply_id` of `chat`, which Continue sends
/// again where a reply's turn could run now ([`runs_as`] of the reply's
/// `inputs`, the account's switch on and the chat's dial not Off); none where
/// it cannot, or the reply kept no turn or an empty block.
pub fn continued(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat: &crate::chats::Chat,
    reply_id: i64,
    inputs: &crate::chats::PromptInputs,
) -> anyhow::Result<Option<String>> {
    if !runs_as(chat, inputs.card_id, inputs.mode.as_deref())
        || !cw_library::settings::get(db, user)?.experimental.nodes
        || dial_of(db, chat)?.0 == ChatDial::Off
    {
        return Ok(None);
    }
    let Some(json) = db.nodes_kept(reply_id)? else {
        return Ok(None);
    };
    match Kept::from_json(&json) {
        Ok(kept) => Ok(Some(kept.block).filter(|block| !block.is_empty())),
        Err(why) => {
            // As a state that no longer reads: taken as none (spec 14).
            tracing::warn!("chat {}: a kept NODES state does not read ({why})", chat.id);
            Ok(None)
        }
    }
}

/// Start over: the chat's states and answers go on every branch; its next
/// reply is a setup turn. Dial and rhythm stay. Continue and editing run
/// nothing here; a turn is kept only where its start still stands (not after
/// Start over).
pub fn start_over(db: &dyn crate::chats::Storage, user: i64, chat_id: i64) -> anyhow::Result<()> {
    get(db, user, chat_id)?.ok_or(NotFound("chat"))?;
    db.clear_nodes(chat_id)
}

/// Whether a reply in `chat` by a character of the card `card` in `mode`
/// (`assistant::mode_of`, as `PromptInputs::mode`) can take a turn: a
/// character's reply outside a personal mode and Code mode, FairCopy's rule
/// without its switch (`after::edited`). A reply's turn, Continue's block and
/// the side panel's part all decide by it; the account's switch is apart.
pub fn runs_as(chat: &crate::chats::Chat, card: Option<i64>, mode: Option<&str>) -> bool {
    crate::after::edited(true, card, mode, chat.code_mode)
}

/// Whether NODES can run in the chat (spec 13): the account's switch on and
/// [`runs_as`] for any of its characters, each in its mode by
/// `assistant::mode_of`, as a reply decides per speaker; so in a chat of
/// several the part stays whoever the turn order picks next.
/// Where it can, the account's experimental settings, read once; else none.
pub fn can_run(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat: &crate::chats::Chat,
) -> anyhow::Result<Option<Experimental>> {
    let experimental = cw_library::settings::get(db, user)?.experimental;
    if !experimental.nodes {
        return Ok(None);
    }
    for character in participants(db, user, chat.id)? {
        let document = cw_library::cards::document_of(db, character.version_id)?;
        let mode = crate::assistant::mode_of(&document, chat);
        if runs_as(chat, Some(character.card_id), mode.as_deref()) {
            return Ok(Some(experimental));
        }
    }
    Ok(None)
}

/// The testing view of a kept reply, and its director's answer as it came.
#[derive(Clone, Debug, PartialEq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Shown {
    pub message_id: i64,
    pub view: cw_nodes::View,
    pub answer: Option<KeptAnswer>,
}

/// The testing view of the reply of `chat`, a chat of the user's, nearest
/// `message` up its branch (none: the chat's newest) that kept a state; none
/// where no reply did.
pub fn shown(
    db: &dyn crate::chats::Storage,
    chat: &crate::chats::Chat,
    message: Option<i64>,
) -> anyhow::Result<Option<Shown>> {
    let Some(last) = message.or(chat.head_id) else {
        return Ok(None);
    };
    let Some(in_force) = db.nodes_in_force(chat.id, last)? else {
        return Ok(None);
    };
    let Ok(kept) = Kept::from_json(&in_force.kept) else {
        return Ok(None); // a stored state that no longer reads counts as none (spec 14)
    };
    let answer = kept_answer(db, chat.id, in_force.follows)?;
    Ok(Some(Shown {
        message_id: in_force.reply,
        view: cw_nodes::view(&kept),
        answer,
    }))
}

/// The dial and rhythm of a chat of the user's already read; a chat never set
/// is Balanced, every reply.
pub fn dial_of(
    db: &dyn crate::chats::Storage,
    chat: &crate::chats::Chat,
) -> anyhow::Result<(ChatDial, Rhythm)> {
    let Some((dial, rhythm)) = db.nodes_dial(chat.id)? else {
        return Ok((ChatDial::On(Dial::default()), Rhythm::default()));
    };
    let dial = match dial.as_str() {
        "off" => ChatDial::Off,
        on => ChatDial::On(from_word(on)?),
    };
    Ok((dial, from_word(&rhythm)?))
}

pub fn set_dial(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat_id: i64,
    dial: ChatDial,
    rhythm: Rhythm,
) -> anyhow::Result<()> {
    get(db, user, chat_id)?.ok_or(NotFound("chat"))?;
    let dial = match dial {
        ChatDial::Off => "off".to_string(),
        ChatDial::On(dial) => word(&dial)?,
    };
    db.set_nodes_dial(chat_id, &dial, &word(&rhythm)?)
}

/// A unit enum's serde name (`total_chaos`, `every2`), as the store keeps it.
fn word<T: Serialize>(value: &T) -> anyhow::Result<String> {
    match serde_json::to_value(value)? {
        serde_json::Value::String(word) => Ok(word),
        other => anyhow::bail!("{other} is no word"),
    }
}

fn from_word<T: DeserializeOwned>(word: &str) -> anyhow::Result<T> {
    serde_json::from_value(serde_json::Value::String(word.to_string()))
        .with_context(|| format!("NODES keeps no {word}"))
}
