//! The director's call in a reply (docs/nodes-spec.md, sections 3, 7 and 10),
//! in three stages: [`prepare`] in the reply's database run (the reply's
//! [`Turn`], its inputs read once: whether a run is due and its prompt), [`call`] outside it (the chat's provider, the time
//! limit, failures logged), [`finish`] in the prompt's build (the turn played
//! with the answer, or without it).
//!
//! Traps: Stop is the caller's, who races [`call`] against it and then gives
//! [`Ask::stopped`]. A director run that failed, timed out, was cut by its
//! 3,000 tokens or did not read is not its last run: the turn goes on without
//! step 2 and the director is due on the next (spec 10, `nodes::ran`); a setup
//! run that fails keeps nothing, and the next reply tries again. Write again calls no director where an answer
//! was kept (243f), its record says played again ([`again`]). "Since its last run": the messages from the reply whose
//! record's turn is the state's `director_turn` on, at most 10 either way, and
//! the oldest of them left out until the prompt fits the model's window; one
//! that cannot fit with all left out is not sent and counts as failed.

use std::time::Duration;

use cw_nodes::consts::{DIRECTOR_MESSAGES, DIRECTOR_TOKENS};
use cw_nodes::director::{Given, Numbers, due, instructions, numbers, schema};
use cw_nodes::{Dial, Dice, Directed, KeptAnswer, Outcome, Rhythm, Run};
use cw_prompt::builder::prompt_room;
use cw_prompt::macros::{MacroContext, render};
use cw_prompt::tokens::estimate;
use cw_prompt::{ChatMessage, Role};
use cw_provider::{Finish, Http, Message, Provider, Shape, Usage, form};

use super::{
    ChatDial, ForReply, Played, Start, dial_of, kept_answer, play, play_read, read, start_of,
};
use crate::chats::{Chat, PromptInputs, Window};

/// A reply's turn as [`prepare`] began it, its inputs read once: the dial, the state in force and the
/// director's run; [`super::reply_turn`] plays it on that same start.
pub struct Turn {
    pub(super) dial: Dial,
    pub(super) rhythm: Rhythm,
    pub(super) start: Start,
    pub(super) director: Director,
}

/// The director's run of a turn: none due, the answer kept played again
/// (Write again), due with its prompt, or called.
pub(super) enum Director {
    NotDue,
    Again(KeptAnswer),
    Due(Ask),
    Asked(Asked),
}

impl Turn {
    /// The director's run due and not yet called.
    pub fn ask(&self) -> Option<&Ask> {
        match &self.director {
            Director::Due(ask) => Some(ask),
            _ => None,
        }
    }

    /// What the director's call gave.
    pub fn asked(&mut self, asked: Asked) {
        self.director = Director::Asked(asked);
    }
}

/// A director's run due on a reply, with its prompt.
pub struct Ask {
    run: Run,
    /// The two numbers of new nodes the run may invent, told and read by.
    numbers: Numbers,
    prompt: [Message; 2],
    /// The app's estimate of the prompt's tokens.
    estimate: u64,
}

/// What a director's call came to.
pub(super) enum Called {
    Answered {
        text: String,
        usage: Option<Usage>,
    },
    /// Cut by the limit on its length (the provider's finish reason), its
    /// tokens as the server said or the app's estimate of the text in `output`.
    Cut {
        usage: Option<Usage>,
        output: u64,
    },
    Failed,
    TimedOut,
    Stopped,
}

/// A call made, for [`finish`].
pub struct Asked {
    run: Run,
    numbers: Numbers,
    called: Called,
    estimate: u64,
}

impl Ask {
    /// The call ended by the user's Stop.
    pub fn stopped(&self) -> Asked {
        self.asked(Called::Stopped)
    }

    fn asked(&self, called: Called) -> Asked {
        Asked {
            run: self.run,
            numbers: self.numbers,
            called,
            estimate: self.estimate,
        }
    }
}

/// The turn of `reply` in `chat`, a chat of the user's, with the director's
/// run due built of `inputs` and fitted to the model's `window`; none where the story director is off or the
/// chat's dial is Off. No run is due where none is by the rhythm, or Write
/// again has an answer kept or a state in force.
pub fn prepare(
    db: &dyn crate::chats::Storage,
    (user, chat): (i64, &Chat),
    (reply, window): (ForReply, Window),
    inputs: &PromptInputs,
) -> anyhow::Result<Option<Turn>> {
    if !cw_library::settings::get(db, user)?.experimental.nodes {
        return Ok(None);
    }
    let (ChatDial::On(dial), rhythm) = dial_of(db, chat)? else {
        return Ok(None);
    };
    let start = start_of(db, user, chat.id, reply.follows)?;
    let kept = match reply.again {
        true => kept_answer(db, chat.id, reply.follows)?,
        false => None,
    };
    let director = match (kept, start.run) {
        // Write again plays the answer kept.
        (Some(answer), _) => Director::Again(answer),
        (None, Run::Director) if reply.again || !due(&start.state, rhythm) => Director::NotDue,
        (None, run) => ask(db, (&reply, run, (dial, rhythm)), (&start, window), inputs)?,
    };
    Ok(Some(Turn {
        dial,
        rhythm,
        start,
        director,
    }))
}

/// The director's `run` on `reply` from `start`, its prompt built of `inputs`
/// and fitted to the model's `window` with the answer's room kept; where it
/// cannot fit with every message left out, not called and counted as failed.
fn ask(
    db: &dyn crate::chats::Storage,
    (reply, run, (dial, rhythm)): (&ForReply, Run, (Dial, Rhythm)),
    (start, window): (&Start, Window),
    inputs: &PromptInputs,
) -> anyhow::Result<Director> {
    let messages = said(db, inputs, start)?;
    let card = card(inputs);
    let mut characters = vec![(reply.speaker.clone(), reply.name.clone())];
    characters.extend(
        inputs
            .cast
            .iter()
            .map(|(id, name)| (id.to_string(), name.clone())),
    );
    let numbers = numbers(dial, rhythm, &start.state, &start.pool);
    let system = instructions(run, dial, numbers);
    let room = prompt_room(window.size, DIRECTOR_TOKENS as usize, window.ratio);
    // The oldest messages leave first until the prompt fits, as a reply's do.
    let mut from = 0;
    let (told, estimate) = loop {
        let given = Given {
            card: &card,
            characters: &characters,
            state: (run == Run::Director).then_some((&start.state, &start.pool)),
            messages: &messages[from..],
        };
        let told = given.told();
        let estimate = estimate(&system) + estimate(&told);
        if estimate <= room || from == messages.len() {
            break (told, estimate);
        }
        from += 1;
    };
    let ask = Ask {
        run,
        numbers,
        prompt: [Message::system(system), Message::user(told)],
        estimate: estimate as u64,
    };
    if estimate > room {
        tracing::warn!(
            "the story director's prompt needs about {estimate} tokens, {room} fit; it is not called"
        );
        return Ok(Director::Asked(ask.asked(Called::Failed)));
    }
    Ok(Director::Due(ask))
}

/// The card's describing texts as the reply gets them, macros rendered.
fn card(inputs: &PromptInputs) -> String {
    let character = &inputs.character;
    let texts = [
        &character.description,
        &character.personality,
        &character.scenario,
    ];
    let rendered: Vec<String> = texts
        .iter()
        .map(|text| {
            let mut context = MacroContext {
                char_name: character.display_name(),
                user_name: &inputs.state.persona_name,
                local: None,
                global: None,
                tracking_id: None,
                language: None,
                seed: None,
            };
            render(text, &mut context).text
        })
        .filter(|text| !text.trim().is_empty())
        .collect();
    rendered.join("\n\n")
}

/// The last messages of the branch, at most 10, from the director's last run
/// on where it is among them, each as "Name: text".
fn said(
    db: &dyn crate::chats::Storage,
    inputs: &PromptInputs,
    start: &Start,
) -> anyhow::Result<Vec<String>> {
    // Each message with its character, the user's and a system note's left out.
    let complete: Vec<(&ChatMessage, Option<i64>)> = (inputs.state.messages.iter())
        .zip(
            inputs
                .speakers
                .iter()
                .copied()
                .chain(std::iter::repeat(None)),
        )
        .filter(|(message, _)| message.complete && message.role != Role::System)
        .collect();
    let mut recent = &complete[complete.len().saturating_sub(DIRECTOR_MESSAGES)..];
    if let (Run::Director, Some(last)) = (start.run, start.state.director_turn()) {
        let ids: Vec<i64> = (recent.iter())
            .filter_map(|(message, _)| message.id.parse().ok())
            .collect();
        // A record that does not read is passed over, as none.
        let turns = db.nodes_turns(&ids)?;
        let ran = |message: &ChatMessage| {
            let id = message.id.parse::<i64>().ok();
            (turns.iter()).any(|(kept, turn)| Some(*kept) == id && u64::try_from(*turn) == Ok(last))
        };
        if let Some(at) = recent.iter().rposition(|(message, _)| ran(message)) {
            recent = &recent[at..];
        }
    }
    let (user, character) = (&inputs.state.persona_name, inputs.character.display_name());
    // The other characters' messages carry their names already (`cast`); the
    // speaker's own are bare in the chat's messages.
    let other = |speaker: Option<i64>| (inputs.cast.iter()).any(|(id, _)| Some(*id) == speaker);
    Ok(recent
        .iter()
        .map(|(message, speaker)| match message.role {
            Role::User => format!("{user}: {}", message.content),
            _ if other(*speaker) => message.content.clone(),
            _ => format!("{character}: {}", message.content),
        })
        .collect())
}

/// Calls the director: the chat's provider, its answer at most 3,000 tokens
/// in the answer's JSON shape, within `limit`. A failure or a cut answer is
/// logged.
pub async fn call(http: &Http, provider: &Provider, ask: &Ask, limit: Duration) -> Asked {
    let provider = provider.clone().limited(DIRECTOR_TOKENS);
    let schema = schema();
    let shape = Shape {
        name: "director",
        schema: &schema,
    };
    let called =
        match tokio::time::timeout(limit, form::once(http, &provider, &ask.prompt, shape)).await {
            Ok(Ok((text, ending))) if ending.finish == Finish::CutOff => {
                tracing::warn!("the story director's answer was cut at {DIRECTOR_TOKENS} tokens");
                Called::Cut {
                    usage: ending.usage,
                    output: estimate(&text) as u64,
                }
            }
            Ok(Ok((text, ending))) => Called::Answered {
                text,
                usage: ending.usage,
            },
            Ok(Err(failure)) => {
                tracing::warn!("the story director's call failed: {failure:#}");
                Called::Failed
            }
            Err(_) => {
                tracing::warn!("the story director took longer than {limit:?}");
                Called::TimedOut
            }
        };
    ask.asked(called)
}

/// The turn played from `start` with what the call gave: none on Stop or a
/// setup run that failed; a director run that failed plays on without it.
pub(super) fn finish(start: Start, asked: &Asked, dial: Dial, dice: &mut Dice) -> Option<Played> {
    let start = Start {
        run: asked.run,
        ..start
    };
    let (mut played, outcome, usage, output) = match &asked.called {
        Called::Stopped => return None,
        Called::Answered { text, usage } => {
            let played = play_read(start, Some((text, asked.numbers)), false, dial, dice);
            let outcome = match read(played.answer.as_ref()) {
                Some(true) => Outcome::Ran,
                _ => Outcome::Unreadable,
            };
            (
                played,
                outcome,
                *usage,
                cw_prompt::tokens::estimate(text) as u64,
            )
        }
        Called::Failed | Called::TimedOut | Called::Cut { .. } => {
            let played = play_read(start, None, true, dial, dice);
            let (outcome, usage, output) = match &asked.called {
                Called::Cut { usage, output } => (Outcome::Cut, *usage, *output),
                Called::Failed => (Outcome::Failed, None, 0),
                _ => (Outcome::TimedOut, None, 0),
            };
            (played, outcome, usage, output)
        }
    };
    if asked.run == Run::Setup && outcome != Outcome::Ran {
        return None;
    }
    played.kept.record.director = Some(Directed {
        run: asked.run,
        outcome,
        input: usage.map_or(asked.estimate, |usage| usage.input),
        output: usage.map_or(output, |usage| usage.output),
        estimated: usage.is_none(),
    });
    Some(played)
}

/// Write again's turn (spec 11): the answer kept played again from `start`,
/// recorded as played again, uncalled; one that does not read again is
/// recorded unreadable, as a run's.
pub(super) fn again(
    start: Start,
    answer: &KeptAnswer,
    (dial, rhythm): (Dial, Rhythm),
    dice: &mut Dice,
) -> Played {
    let start = Start {
        run: answer.run,
        ..start
    };
    let mut played = play(start, Some(&answer.text), (dial, rhythm), dice);
    let outcome = match read(played.answer.as_ref()) {
        Some(true) => Outcome::PlayedAgain,
        _ => Outcome::Unreadable,
    };
    played.kept.record.director = Some(Directed {
        run: answer.run,
        outcome,
        input: 0,
        output: 0,
        estimated: false,
    });
    played
}
