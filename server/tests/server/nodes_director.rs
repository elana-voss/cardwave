//! The story director's call in a reply (243h, 243k2a, docs/nodes-spec.md sections 3,
//! 7 and 10) against the fake provider: the instructions and what the call
//! is told, its usage in the turn's record, the rhythm, the setup run, the
//! failures (failed, over the time limit, unreadable, cut by its limit) and
//! the director due again after one, Stop and Start over
//! during the call, and Write again playing the answer kept (its record
//! says played again) or running the
//! setup where none was kept.
//! Traps: POST /generate waits on the director's call before its 202, so a
//! test answers the director while the request waits (`replied`). A state is
//! kept on a message directly by `nodes_reply`'s `plant`; the chat's default
//! rhythm runs the director every turn.

use std::time::Duration;

use crate::common::director::{GOAL, director_asked};
use crate::common::memory::{fill, say};
use crate::common::server::{Server, Socket, start_directing};
use crate::common::streamed::*;
use crate::nodes_reply::{
    WRITTEN, block_of, character, directing, director_on, ended, ids, kept, newest_id, of_two,
    plant, set_dial,
};
use cw_chat::nodes::{ChatDial, Storage as _};
use cw_nodes::director::{Numbers, PROMPT_ONLY, instructions, numbers};
use cw_nodes::{Dial, Due, Outcome, Pool, Rhythm, Run, State};
use reqwest::Method;
use serde_json::{Value, json};

/// A short time limit for the director, so a test waits little.
const LIMIT: Duration = Duration::from_millis(300);
const LINE: &str = "The bell rings twice.";

/// A reply written to its end, the director's calls answered as `answer`
/// says (it hands back a request it holds unanswered).
struct Reply {
    message: i64,
    prompt: Value,
    /// The bodies of the director's requests, in order.
    directors: Vec<Value>,
    ended: Value,
}

/// Asks for a reply as `how` asks, answers every director's request with
/// `answer` and the reply's with `WRITTEN`, and waits for its end.
async fn replied(
    (server, provider, socket): (&Server, &mut Provider, &mut Socket),
    chat: &str,
    how: Value,
    answer: impl Fn(Asked) -> Option<Asked>,
) -> Reply {
    let answering = async {
        let (mut directors, mut held) = (Vec::new(), Vec::new());
        let mut asked = provider.next_reply().await;
        while director_asked(&asked.body).is_some() {
            directors.push(asked.body.clone());
            held.extend(answer(asked));
            asked = provider.next_reply().await;
        }
        (directors, asked)
    };
    let ((status, message), (directors, asked)) =
        tokio::join!(generate(server, chat, how), answering);
    assert_eq!(status, 202, "{message}");
    let prompt = asked.body["messages"].clone();
    answers(asked, WRITTEN);
    Reply {
        message: message["id"].as_i64().unwrap(),
        prompt,
        directors,
        ended: ended(socket).await,
    }
}

/// Answers a director's request with `text`, then the usage the provider
/// reports when `usage` holds its input and output tokens.
fn director_says(asked: Asked, text: &str, usage: Option<(u64, u64)>) -> Option<Asked> {
    let mut body = says(text);
    if let Some((input, output)) = usage {
        let usage = json!({ "prompt_tokens": input, "completion_tokens": output });
        let chunk = json!({ "choices": [], "usage": usage });
        body.extend(format!("data: {chunk}\n\n").into_bytes());
    }
    body.extend_from_slice(DONE);
    asked.answer.send(body).unwrap();
    None
}

/// An answer that changes nothing, of the request's run.
fn nothing(asked: Asked) -> Option<Asked> {
    let text = director_asked(&asked.body).unwrap();
    director_says(asked, text, None)
}

/// A director's answer in spec 7's form with `line` and `nodes`, the goal
/// `GOAL` and the phase stated, nothing else; the scene changed on a turn's
/// run only when `run` is the setup run's (where it is not read).
fn answer_of(run: Run, line: Option<&str>, nodes: Vec<Value>) -> String {
    let mut answer = json!({
        "scene": null, "goal": GOAL, "phase": "action", "values": [], "flags": [],
        "knows": [], "event": null, "line": line, "drop": [], "nodes": nodes,
    });
    if run == Run::Director {
        answer["scene_changed"] = json!(false);
    }
    answer.to_string()
}

/// A node named `name` that waits before it can fire.
fn node(name: &str) -> Value {
    json!({
        "name": name, "kind": "event", "chance": 0.5, "wait": 3, "rest": 0,
        "lasting": 1, "lifetime": 12, "scope": "scene", "condition": "",
        "text": "A boat is seen on the water.", "effects": null, "follow_ups": [],
    })
}

/// The director's prompt in a request: its system message and what it is told.
fn director_prompt(body: &Value) -> (&str, &str) {
    let text = |at: usize| body["messages"][at]["content"].as_str().unwrap();
    (text(0), text(1))
}

/// What the director was told was said, each message on its own.
fn said(told: &str) -> Vec<&str> {
    let (_, said) = told.split_once("What was said:\n").expect(told);
    said.split("\n\n").collect()
}

/// A chat with Mira in which the user asked something, a state in force on
/// the user's message whose scene awaits its description when `awaits`.
async fn with_state(server: &Server, awaits: bool) -> String {
    let chat = chat(server).await;
    planted(server, &chat, awaits).await;
    chat
}

/// The director's two numbers over an empty pool, as these tests' chats have.
fn empty(dial: Dial, rhythm: Rhythm) -> Numbers {
    numbers(dial, rhythm, &State::default(), &Pool::default())
}

/// Plants a state on the newest message, its scene awaiting when `awaits`.
async fn planted(server: &Server, chat: &str, awaits: bool) {
    let message = newest_id(server, chat).await;
    plant(server, chat, message, |state, _| {
        let mut stored = serde_json::to_value(&*state).unwrap();
        stored["scene_awaits"] = json!(awaits);
        *state = serde_json::from_value::<State>(stored).unwrap();
    });
}

#[tokio::test]
async fn the_director_is_told_its_instructions_with_the_dials_part() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = with_state(&server, false).await;
    set_dial(&server, &chat, ChatDial::On(Dial::Bold), Rhythm::Every1);
    let reply = replied(
        (&server, &mut provider, &mut socket),
        &chat,
        json!({}),
        nothing,
    )
    .await;
    let (system, _) = director_prompt(&reply.directors[0]);
    assert_eq!(
        system,
        instructions(Run::Director, Dial::Bold, empty(Dial::Bold, Rhythm::Every1))
    );
    for rule in PROMPT_ONLY {
        assert!(system.contains(rule), "{rule}");
    }
}

#[tokio::test]
async fn the_director_is_told_the_chat_and_its_usage_is_kept() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = chat(&server).await;
    fill(&server, &chat, 12).await;
    planted(&server, &chat, false).await;
    let fixture = (&server, &mut provider, &mut socket);
    let reply = replied(fixture, &chat, json!({}), |asked| {
        let text = director_asked(&asked.body).unwrap();
        director_says(asked, text, Some((900, 30)))
    })
    .await;
    let body = &reply.directors[0];
    let (_, told) = director_prompt(body);
    let (mira, name) = character(&server, &chat, 0).await;
    for part in [
        "Keeper of the north light. Mira counts ships.",
        &format!("{mira}: {name}"),
        "The goal: ",
        GOAL,
        "The pool:",
    ] {
        assert!(told.contains(part), "{part} in {told}");
    }
    assert_eq!(said(told).len(), 10, "{told}");
    assert_eq!(body["max_tokens"], 3000, "{body}");
    assert_eq!(body["response_format"]["type"], "json_schema", "{body}");
    let directed = kept(&server, reply.message)
        .unwrap()
        .record
        .director
        .unwrap();
    assert_eq!(
        (directed.input, directed.output, directed.estimated),
        (900, 30, false)
    );

    // The next run is told only what was said since the last.
    say(&server, &chat, "Then go.").await;
    let fixture = (&server, &mut provider, &mut socket);
    let next = replied(fixture, &chat, json!({}), nothing).await;
    let (_, told) = director_prompt(&next.directors[0]);
    let since = said(told);
    assert_eq!(since.len(), 2, "{told}");
    assert_eq!(since[0], format!("{name}: {WRITTEN}"));
    let directed = kept(&server, next.message)
        .unwrap()
        .record
        .director
        .unwrap();
    assert!(directed.estimated && directed.input > 0, "{directed:?}");
}

#[tokio::test]
async fn the_director_runs_by_the_rhythm_and_on_a_change_of_scene() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = with_state(&server, false).await;
    let mut ran = Vec::new();
    for at in 1..=7 {
        if at > 1 {
            say(&server, &chat, &format!("Turn {at}.")).await;
        }
        let fixture = (&server, &mut provider, &mut socket);
        let reply = replied(fixture, &chat, json!({}), nothing).await;
        ran.push(!reply.directors.is_empty());
        // The rhythm changed after the first turn holds from the next.
        if at == 1 {
            set_dial(&server, &chat, ChatDial::On(Dial::Balanced), Rhythm::Every3);
        }
    }
    let every = |turns: &[usize]| (1..=7).map(|at| turns.contains(&at)).collect::<Vec<_>>();
    assert_eq!(ran, every(&[1, 4, 7]));

    // A node fired on the turn before brings the director on the next turn.
    say(&server, &chat, "Turn 8.").await;
    let message = newest_id(&server, &chat).await;
    plant(&server, &chat, message, |state, _| {
        state.set_due(Some(Due::NodeFired))
    });
    let fixture = (&server, &mut provider, &mut socket);
    let reply = replied(fixture, &chat, json!({}), nothing).await;
    assert_eq!(reply.directors.len(), 1);
}

#[tokio::test]
async fn the_setup_run_gives_the_starting_state_and_at_most_twice_the_dials_nodes() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = chat(&server).await;
    fill(&server, &chat, 12).await;
    set_dial(&server, &chat, ChatDial::On(Dial::Balanced), Rhythm::Every1);
    let most = empty(Dial::Balanced, Rhythm::Every1).changed;
    let nodes: Vec<Value> = (0..=most).map(|at| node(&format!("boat_{at}"))).collect();
    let answer = answer_of(Run::Setup, None, nodes);
    let fixture = (&server, &mut provider, &mut socket);
    let reply = replied(fixture, &chat, json!({}), |asked| {
        director_says(asked, &answer, None)
    })
    .await;
    let (system, told) = director_prompt(&reply.directors[0]);
    assert_eq!(
        system,
        instructions(
            Run::Setup,
            Dial::Balanced,
            empty(Dial::Balanced, Rhythm::Every1)
        )
    );
    assert!(
        told.contains("Mira counts ships.") && !told.contains("The goal: "),
        "{told}"
    );
    assert_eq!(said(told).len(), 10, "{told}");
    let kept = kept(&server, reply.message).unwrap();
    assert_eq!(kept.state.goal(), GOAL);
    assert_eq!(kept.pool.nodes().count(), most);
    assert_eq!(kept.record.director.unwrap().outcome, Outcome::Ran);
}

/// A model of a small window: the director is told the newest messages that
/// fit its window, the oldest leaving first, as a reply's prompt is fitted.
#[tokio::test]
async fn a_small_window_leaves_the_oldest_messages_out_of_the_directors_prompt() {
    let (server, mut provider, mut socket) = directing().await;
    let small = json!({ "base_url": provider.url, "model": "test-model", "api_key": "sk-test",
                        "sampling": { "context_size": 8192 } });
    assert_eq!(server.put("/api/provider", small).await.0, 200);
    let chat = chat(&server).await;
    let long = "The tide rolls in over the rocks. ".repeat(80);
    for n in 1..=10 {
        say(&server, &chat, &format!("Long {n}. {long}")).await;
    }
    let fixture = (&server, &mut provider, &mut socket);
    let reply = replied(fixture, &chat, json!({}), nothing).await;
    let (_, told) = director_prompt(&reply.directors[0]);
    let said = said(told);
    assert!(
        !said.is_empty() && said.len() < 10,
        "{} messages told",
        said.len()
    );
    assert!(said.last().unwrap().contains("Long 10."), "{told}");
}

/// A window too small for the director's instructions, the card and the
/// state, the messages all left out: the director is not called, the run
/// counts as failed and the reply goes on.
#[tokio::test]
async fn a_director_prompt_that_cannot_fit_is_not_sent_and_counts_as_failed() {
    let (server, mut provider, mut socket) = directing().await;
    let small = json!({ "base_url": provider.url, "model": "test-model", "api_key": "sk-test",
                        "sampling": { "context_size": 2048 } });
    assert_eq!(server.put("/api/provider", small).await.0, 200);
    let chat = with_state(&server, true).await;
    let fixture = (&server, &mut provider, &mut socket);
    let reply = replied(fixture, &chat, json!({}), nothing).await;
    assert!(reply.directors.is_empty(), "{:?}", reply.directors);
    assert_eq!(reply.ended["message"]["content"], WRITTEN);
    let after = kept(&server, reply.message).unwrap();
    assert_eq!(after.record.director.unwrap().outcome, Outcome::Failed);
    assert_eq!(after.state.due(), Some(Due::RunFailed));
}

#[tokio::test]
async fn a_failed_setup_run_keeps_nothing_and_the_next_reply_tries_again() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = chat(&server).await;
    let fixture = (&server, &mut provider, &mut socket);
    let reply = replied(fixture, &chat, json!({}), |asked| {
        director_says(asked, "No JSON today.", None)
    })
    .await;
    assert_eq!(reply.ended["error"], Value::Null, "{}", reply.ended);
    assert_eq!(block_of(&reply.prompt), None);
    assert!(kept(&server, reply.message).is_none());

    say(&server, &chat, "And now?").await;
    let fixture = (&server, &mut provider, &mut socket);
    let next = replied(fixture, &chat, json!({}), nothing).await;
    let (system, _) = director_prompt(&next.directors[0]);
    assert!(
        system.contains("There is no state yet: this is the first run."),
        "{system}"
    );
    assert!(kept(&server, next.message).is_some());
}

/// Write again where no setup run was kept asks for the setup run.
#[tokio::test]
async fn write_again_after_a_failed_setup_run_runs_the_setup() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = chat(&server).await;
    let fixture = (&server, &mut provider, &mut socket);
    let failed = replied(fixture, &chat, json!({}), |asked| {
        director_says(asked, "No JSON today.", None)
    })
    .await;
    assert!(kept(&server, failed.message).is_none());

    let fixture = (&server, &mut provider, &mut socket);
    let again = replied(fixture, &chat, json!({ "regenerate": true }), nothing).await;
    let system = again.directors.first().map(|body| director_prompt(body).0);
    assert!(
        system
            .is_some_and(|system| system.contains("There is no state yet: this is the first run.")),
        "{system:?}"
    );
    // Spec 8: the goal is the state's, never the block's.
    let kept = kept(&server, again.message).expect("the setup's turn kept");
    assert_eq!(kept.state.goal(), GOAL);
}

/// A reply whose director's call `answer` fails as `outcome` says, in a chat
/// whose scene awaits its description: the reply is written, the record says
/// which, the run does
/// not count as the last one that answered and the director is due again on
/// the next turn (spec 10), the scene still awaits. Gives the server, the
/// chat, the message the reply follows and the reply.
async fn fails_as(
    outcome: Outcome,
    answer: impl Fn(Asked) -> Option<Asked>,
) -> (Server, String, i64, Reply) {
    let server = start_directing(LIMIT).await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    director_on(&server).await;
    let mut socket = server.listen().await;
    let chat = with_state(&server, true).await;
    let asked = newest_id(&server, &chat).await;
    let before = kept(&server, asked).unwrap();
    let fixture = (&server, &mut provider, &mut socket);
    let reply = replied(fixture, &chat, json!({}), answer).await;
    assert_eq!(reply.ended["error"], Value::Null, "{}", reply.ended);
    assert_eq!(reply.ended["message"]["content"], WRITTEN);
    let after = kept(&server, reply.message).unwrap();
    assert_eq!(after.record.director.unwrap().outcome, outcome);
    assert_eq!(after.state.director_turn(), before.state.director_turn());
    assert_eq!(after.state.due(), Some(Due::RunFailed));
    assert!(after.state.scene_awaits());
    (server, chat, asked, reply)
}

#[tokio::test]
async fn a_turn_the_director_ran_without_a_block_sends_no_story_part() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = chat(&server).await;
    let fixture = (&server, &mut provider, &mut socket);
    let reply = replied(fixture, &chat, json!({}), nothing).await;
    assert_eq!(reply.directors.len(), 1);
    assert!(kept(&server, reply.message).is_some());
    assert_eq!(block_of(&reply.prompt), None);
    assert_eq!(server.newest(&chat).await["sent"]["story"], 0);
}

/// A director's call answered with the provider's error.
fn fails(asked: Asked) -> Option<Asked> {
    let error = json!({ "error": { "message": "The model is overloaded." } });
    asked
        .answer
        .send(format!("data: {error}\n\n").into_bytes())
        .unwrap();
    None
}

#[tokio::test]
async fn a_failed_director_call_lets_the_reply_go_on() {
    fails_as(Outcome::Failed, fails).await;
}

#[tokio::test]
async fn a_director_answer_cut_by_its_limit_lets_the_reply_go_on() {
    const SAIL: &str = "Sail before the tide.";
    let (server, chat, asked, reply) = fails_as(Outcome::Cut, |asked| {
        let mut answer: Value =
            serde_json::from_str(&answer_of(Run::Director, Some(LINE), Vec::new())).unwrap();
        answer["goal"] = json!(SAIL);
        let mut body = says(&answer.to_string());
        let chunk = json!({ "choices": [{ "delta": {}, "finish_reason": "length" }] });
        body.extend(format!("data: {chunk}\n\n").into_bytes());
        body.extend_from_slice(DONE);
        asked.answer.send(body).unwrap();
        None
    })
    .await;
    // The cut answer is neither read (its goal and line) nor kept.
    let after = kept(&server, reply.message).unwrap();
    assert_ne!(after.state.goal(), SAIL);
    assert!(!block_of(&reply.prompt).is_some_and(|block| block.contains(LINE)));
    let (_, chat_id) = ids(&server, &chat);
    assert_eq!(
        server.db().nodes_answer(chat_id, Some(asked)).unwrap(),
        None
    );
}

#[tokio::test]
async fn a_failed_run_makes_the_director_due_on_the_next_turn_whatever_the_rhythm() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = with_state(&server, false).await;
    set_dial(&server, &chat, ChatDial::On(Dial::Balanced), Rhythm::Every3);
    // The director ran on the turn before and a node fired then: due now.
    let message = newest_id(&server, &chat).await;
    plant(&server, &chat, message, |state, _| {
        state.director_ran();
        state.set_due(Some(Due::NodeFired));
    });
    let fixture = (&server, &mut provider, &mut socket);
    let failed = replied(fixture, &chat, json!({}), fails).await;
    assert_eq!(failed.directors.len(), 1);

    say(&server, &chat, "Turn 2.").await;
    let fixture = (&server, &mut provider, &mut socket);
    let again = replied(fixture, &chat, json!({}), nothing).await;
    assert_eq!(again.directors.len(), 1);
}

#[tokio::test]
async fn a_director_over_the_time_limit_lets_the_reply_go_on() {
    fails_as(Outcome::TimedOut, Some).await;
}

#[tokio::test]
async fn an_unreadable_director_answer_lets_the_reply_go_on() {
    let (server, chat, asked, _) = fails_as(Outcome::Unreadable, |asked| {
        director_says(asked, "No JSON today.", None)
    })
    .await;
    // Its record holds why as a code, which the testing view words.
    let (_, chat_id) = ids(&server, &chat);
    let stored = server.db().nodes_answer(chat_id, Some(asked)).unwrap();
    let stored: Value = serde_json::from_str(&stored.unwrap()).unwrap();
    assert_eq!(stored["unread"], "no_object");
}

#[tokio::test]
async fn stop_during_the_directors_call_ends_the_reply_before_a_word() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = with_state(&server, false).await;
    let asked = newest_id(&server, &chat).await;
    let stopping = async {
        let held = provider.next_reply().await;
        assert!(director_asked(&held.body).is_some(), "{}", held.body);
        let stop = server.post(&format!("{chat}/stop"), json!({})).await;
        assert_eq!(stop.0, 204);
        held
    };
    let ((status, message), _held) = tokio::join!(generate(&server, &chat, json!({})), stopping);
    assert_eq!(status, 202, "{message}");
    let ended = ended(&mut socket).await;
    assert_eq!(
        (&ended["message"], &ended["error"]),
        (&Value::Null, &Value::Null)
    );
    assert!(kept(&server, message["id"].as_i64().unwrap()).is_none());
    let (_, chat_id) = ids(&server, &chat);
    assert_eq!(
        server.db().nodes_answer(chat_id, Some(asked)).unwrap(),
        None
    );

    let fixture = (&server, &mut provider, &mut socket);
    let again = replied(fixture, &chat, json!({}), nothing).await;
    assert_eq!(again.ended["message"]["content"], WRITTEN);
    assert!(kept(&server, again.message).is_some());
}

#[tokio::test]
async fn write_again_plays_the_answer_kept() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = with_state(&server, false).await;
    let asked = newest_id(&server, &chat).await;
    let answer = answer_of(Run::Director, Some(LINE), Vec::new());
    let fixture = (&server, &mut provider, &mut socket);
    let first = replied(fixture, &chat, json!({}), |asked| {
        director_says(asked, &answer, None)
    })
    .await;
    assert!(block_of(&first.prompt).unwrap().contains(LINE));
    let (_, chat_id) = ids(&server, &chat);
    let stored = server
        .db()
        .nodes_answer(chat_id, Some(asked))
        .unwrap()
        .unwrap();
    let stored: Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(stored["text"], answer);

    let fixture = (&server, &mut provider, &mut socket);
    let again = replied(fixture, &chat, json!({ "regenerate": true }), nothing).await;
    assert!(again.directors.is_empty());
    assert!(block_of(&again.prompt).unwrap().contains(LINE));
    // Spec 11: the turn counts as one on which the director ran; its record
    // says the answer was played again, uncalled (spec 13).
    let replayed = kept(&server, again.message).unwrap();
    let state = replayed.state;
    assert_eq!(state.director_turn(), Some(state.turn()));
    let directed = replayed.record.director.expect("the director's run");
    assert_eq!(
        (
            directed.run,
            directed.outcome,
            directed.input,
            directed.output
        ),
        (Run::Director, Outcome::PlayedAgain, 0, 0)
    );
}

#[tokio::test]
async fn in_a_chat_of_several_the_director_reads_every_characters_lines_with_its_name() {
    let (server, mut provider, mut socket) = directing().await;
    let (chat, [(mira, name), _]) = of_two(&server).await;
    planted(&server, &chat, false).await;
    // Mira answers twice: the second run is told her first answer.
    let mut told = String::new();
    for _ in 0..2 {
        let fixture = (&server, &mut provider, &mut socket);
        let reply = replied(fixture, &chat, json!({ "speaker_id": mira }), nothing).await;
        told = director_prompt(&reply.directors[0]).1.to_string();
    }
    assert!(
        said(&told).contains(&format!("{name}: {WRITTEN}").as_str()),
        "{told}"
    );
}

#[tokio::test]
async fn a_turn_without_a_new_answer_clears_the_one_kept_before() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = with_state(&server, false).await;
    let asked = newest_id(&server, &chat).await;
    let answer = answer_of(Run::Director, Some(LINE), Vec::new());
    let fixture = (&server, &mut provider, &mut socket);
    let first = replied(fixture, &chat, json!({}), |asked| {
        director_says(asked, &answer, None)
    })
    .await;
    let (_, chat_id) = ids(&server, &chat);
    assert!(
        server
            .db()
            .nodes_answer(chat_id, Some(asked))
            .unwrap()
            .is_some()
    );
    let place = format!("/api/messages/{}", first.message);
    assert_eq!(server.call(Method::DELETE, &place, None).await.0, 200);

    // The next reply after the same message: the director's call fails.
    let fixture = (&server, &mut provider, &mut socket);
    let next = replied(fixture, &chat, json!({}), fails).await;
    assert!(kept(&server, next.message).is_some());
    assert_eq!(
        server.db().nodes_answer(chat_id, Some(asked)).unwrap(),
        None
    );
}

#[tokio::test]
async fn start_over_during_the_directors_call_keeps_no_turn() {
    let (server, mut provider, mut socket) = directing().await;
    let chat = with_state(&server, false).await;
    let asked = newest_id(&server, &chat).await;
    let starting_over = async {
        let held = provider.next_reply().await;
        assert!(director_asked(&held.body).is_some(), "{}", held.body);
        let cleared = server
            .post(&format!("{chat}/nodes/start-over"), json!({}))
            .await;
        assert_eq!(cleared.0, 204, "{}", cleared.1);
        nothing(held);
        provider.next_reply().await
    };
    let ((status, message), reply) =
        tokio::join!(generate(&server, &chat, json!({})), starting_over);
    assert_eq!(status, 202, "{message}");
    answers(reply, WRITTEN);
    assert_eq!(ended(&mut socket).await["message"]["content"], WRITTEN);
    assert!(kept(&server, message["id"].as_i64().unwrap()).is_none());
    let (_, chat_id) = ids(&server, &chat);
    assert_eq!(
        server.db().nodes_answer(chat_id, Some(asked)).unwrap(),
        None
    );
}
