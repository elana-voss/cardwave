//! The story director's part of the side panel over HTTP (243i, docs/nodes-spec.md
//! section 13): the part shown only with the switch on in a character's chat
//! (in a chat of several, where any character's replies run turns; with the account's "Show what it does"), nothing else where not shown,
//! its testing view of the newest kept reply, a chosen one or one gone, a
//! turn's roll, block and director (spec 13's lines), the dial and rhythm set, Start over, and each route refused for another
//! account's chat, the dial and Start over also where the part is hidden.
//! Traps: a state is planted directly (`nodes_reply::plant`, `plant_played`); the provider is
//! called only for the reply that fails (`nodes_reply::started`).

use crate::common::director::GOAL;
use crate::common::memory::{card_in_modes, chat_of, say};
use crate::common::server::{Server, device, start};
use crate::common::streamed::chat;
use crate::nodes_reply::{
    directed, director_on, ended, ids, newest_id, plant, plant_played, started,
};
use cw_nodes::{Directed, Draw, KeptAnswer, Outcome, Run, Verdict, Why};
use reqwest::Method;
use serde_json::{Value, json};

async fn part(server: &Server, chat: &str) -> Value {
    let (status, part) = server.get(&format!("{chat}/nodes")).await;
    assert_eq!(status, 200, "{part}");
    part
}

/// Switch off, or a chat with no character: the part is not shown.
#[tokio::test]
async fn the_part_shows_only_with_the_switch_on_in_a_characters_chat() {
    let server = start().await;
    let mira = chat(&server).await;
    // Not shown carries nothing else.
    assert_eq!(part(&server, &mira).await, json!({ "part": "hidden" }));
    director_on(&server).await;
    let shown = part(&server, &mira).await;
    assert_eq!(
        shown,
        json!({ "part": "shown", "dial": "balanced", "rhythm": "every1", "view": null, "show_nodes": false })
    );
    // The account's "Show what it does" comes with the part.
    let show = json!({ "experimental": { "appeared": true, "nodes": true, "show_nodes": true } });
    assert_eq!(server.patch("/api/settings", show).await.0, 200);
    assert_eq!(part(&server, &mira).await["show_nodes"], true);
    let (_, plain) = server.post("/api/chats", json!({ "characters": [] })).await;
    let plain = format!("/api/chats/{}", plain["chat"]["id"]);
    assert_eq!(part(&server, &plain).await["part"], "hidden");
}

/// The part decides by the mode a reply goes by (the card's, else its first),
/// as a reply's turn does.
#[tokio::test]
async fn the_part_shows_by_the_mode_a_reply_goes_by() {
    let server = start().await;
    director_on(&server).await;
    let card = card_in_modes(&server, &["Companion", "Roleplay"]).await;
    let companion = chat_of(&server, &[(&card, "mira")]).await;
    assert_eq!(part(&server, &companion).await["part"], "hidden");

    // A mode left on a chat whose card has none is not the reply's.
    let mira = chat(&server).await;
    let (_, chat_id) = ids(&server, &mira);
    (server.db())
        .with(|conn| {
            conn.execute(
                "update chats set mode = 'companion' where id = ?1",
                [chat_id],
            )
        })
        .unwrap();
    assert_eq!(part(&server, &mira).await["part"], "shown");
}

/// In a chat of several the part shows where any character's replies can
/// take a turn, whoever the turn order picks first.
#[tokio::test]
async fn in_a_chat_of_several_the_part_shows_where_any_character_runs_turns() {
    let server = start().await;
    director_on(&server).await;
    let companion = card_in_modes(&server, &["Companion"]).await;
    let roleplay = card_in_modes(&server, &["Roleplay"]).await;
    for cast in [[&companion, &roleplay], [&roleplay, &companion]] {
        let both = chat_of(&server, &[(cast[0], "mira"), (cast[1], "mira")]).await;
        assert_eq!(part(&server, &both).await["part"], "shown");
    }
    let personal = chat_of(&server, &[(&companion, "mira")]).await;
    assert_eq!(part(&server, &personal).await["part"], "hidden");
}

/// The view is the newest kept reply's, and a chosen message's where asked.
#[tokio::test]
async fn the_view_shows_the_newest_kept_turn() {
    let server = start().await;
    director_on(&server).await;
    let mira = chat(&server).await;
    let asked = newest_id(&server, &mira).await;
    plant(&server, &mira, asked, |_, _| {});
    let view = &part(&server, &mira).await["view"];
    assert_eq!(view["message_id"], asked);
    assert_eq!(view["view"]["goal"], GOAL);
    assert_eq!(
        view["view"]["characters"][0]["values"]
            .as_array()
            .unwrap()
            .len(),
        19
    );
    // A newer kept turn is the newest view; the older one is shown when asked.
    say(&server, &mira, "And the lamp?").await;
    let newer = newest_id(&server, &mira).await;
    plant(&server, &mira, newer, |_, _| {});
    assert_eq!(part(&server, &mira).await["view"]["message_id"], newer);
    let (status, chosen) = server.get(&format!("{mira}/nodes?message={asked}")).await;
    assert_eq!(
        (status, &chosen["view"]["message_id"]),
        (200, &json!(asked))
    );
}

/// Spec 13's lines of a turn: the roll's likelihood, rate and pressure and
/// whether it won, the nodes ready and the one drawn, the block as sent or
/// none, the director's answer with what was mended, refused or dropped, and
/// that it was not due (a record's director of none).
#[tokio::test]
async fn the_view_tells_the_turns_roll_block_and_director() {
    let server = start().await;
    director_on(&server).await;
    let mira = chat(&server).await;
    let won = newest_id(&server, &mira).await;
    plant_played(&server, &mira, won, |played| {
        let record = &mut played.kept.record;
        record.roll = Draw::new(
            (0.35, 0.1),
            true,
            vec!["knock".into(), "rain".into()],
            Some("knock".into()),
        );
        record.director = Some(Directed {
            run: Run::Director,
            outcome: Outcome::Ran,
            input: 800,
            output: 120,
            estimated: false,
        });
        played.kept.block = "[Story direction] A knock.".into();
    });
    // The director's answer, kept on the message the reply follows.
    let answer = KeptAnswer {
        run: Run::Director,
        text: "{\"goal\": \"Leave.\"}".into(),
        verdicts: vec![Verdict::Mended {
            part: "nodes.knock.chance".into(),
            why: Why::Limited,
        }],
        unread: None,
    };
    (server.db())
        .with(|conn| {
            conn.execute(
                "insert into nodes_answers (chat_id, message_id, answer)
                 select chat_id, parent_id, ?2 from messages where id = ?1",
                rusqlite::params![won, answer.to_json()],
            )
        })
        .unwrap();
    let shown = &part(&server, &mira).await["view"];
    let (view, record) = (&shown["view"], &shown["view"]["record"]);
    assert_eq!(
        record["roll"],
        json!({ "likelihood": 0.35 + 0.1, "rate": 0.35, "pressure": 0.1, "won": true, "ready": ["knock", "rain"], "drawn": "knock" })
    );
    assert_eq!(view["block"], "[Story direction] A knock.");
    assert_eq!(record["director"]["outcome"], "ran");
    assert_eq!(
        shown["answer"]["verdicts"],
        json!([{ "verdict": "mended", "part": "nodes.knock.chance", "why": "limited" }])
    );

    // A lost roll, no block, the director not due.
    say(&server, &mira, "And the lamp?").await;
    let lost = newest_id(&server, &mira).await;
    plant_played(&server, &mira, lost, |played| {
        played.kept.record.roll = Draw::new((0.15, 0.1), false, vec!["knock".into()], None);
        played.kept.record.director = None;
        played.kept.block = String::new();
        played.answer = None;
    });
    let shown = &part(&server, &mira).await["view"];
    let (view, record) = (&shown["view"], &shown["view"]["record"]);
    assert_eq!(shown["message_id"], lost);
    assert_eq!(
        (&record["roll"]["won"], &record["roll"]["drawn"]),
        (&json!(false), &Value::Null)
    );
    assert_eq!(view["block"], Value::Null);
    assert_eq!(record["director"], Value::Null, "not due");
    assert_eq!(shown["answer"], Value::Null);
}

/// The view of a message that is gone (a reply failing before its first word
/// is removed after its turn was told to the page) is none, not an error.
#[tokio::test]
async fn the_view_of_a_message_gone_is_none() {
    let (server, mut provider, mut socket, mira) = directed().await;
    let (gone, reply, _) = started(&server, &mut provider, &mira, json!({})).await;
    let failure = b"data: {\"error\":{\"message\":\"The model is overloaded\"}}\n\n";
    reply.answer.send(failure.to_vec()).unwrap();
    assert_ne!(ended(&mut socket).await["error"], Value::Null);
    let gone = gone["id"].as_i64().unwrap();
    assert_ne!(newest_id(&server, &mira).await, gone, "the reply stayed");
    let (status, part) = server.get(&format!("{mira}/nodes?message={gone}")).await;
    assert_eq!((status, &part["view"]), (200, &Value::Null), "{part}");
}

/// The dial and rhythm are set together; a dial of none is Off.
#[tokio::test]
async fn the_dial_and_rhythm_are_set() {
    let server = start().await;
    director_on(&server).await;
    let mira = chat(&server).await;
    let path = format!("{mira}/nodes");
    let bold = json!({ "dial": "bold", "rhythm": "every3" });
    assert_eq!(server.call(Method::PUT, &path, Some(bold)).await.0, 204);
    let shown = part(&server, &mira).await;
    assert_eq!(
        (&shown["dial"], &shown["rhythm"]),
        (&json!("bold"), &json!("every3"))
    );
    let off = json!({ "dial": null, "rhythm": "every5" });
    assert_eq!(server.call(Method::PUT, &path, Some(off)).await.0, 204);
    assert_eq!(part(&server, &mira).await["dial"], Value::Null);
}

/// Start over removes every kept state; the view says none.
#[tokio::test]
async fn start_over_clears_the_chat() {
    let server = start().await;
    director_on(&server).await;
    let mira = chat(&server).await;
    let asked = newest_id(&server, &mira).await;
    plant(&server, &mira, asked, |_, _| {});
    let over = format!("{mira}/nodes/start-over");
    assert_eq!(server.call(Method::POST, &over, None).await.0, 204);
    assert_eq!(part(&server, &mira).await["view"], Value::Null);
}

/// Another account's chat: every route is a 404.
#[tokio::test]
async fn another_accounts_chat_is_refused() {
    let server = start().await;
    let mira = chat(&server).await;
    let mut ada = device(&server, false).await;
    assert_eq!(ada.get(&format!("{mira}/nodes")).await.0, 404);
    let set = json!({ "dial": "bold", "rhythm": "every1" });
    let path = format!("{mira}/nodes");
    assert_eq!(ada.call(Method::PUT, &path, Some(set)).await.0, 404);
    let over = format!("{mira}/nodes/start-over");
    assert_eq!(ada.call(Method::POST, &over, None).await.0, 404);
}

/// Where the part is hidden (the switch off), the dial and Start over are a 404.
#[tokio::test]
async fn with_the_switch_off_the_dial_and_start_over_are_refused() {
    let server = start().await;
    let mira = chat(&server).await;
    let set = json!({ "dial": "bold", "rhythm": "every1" });
    let path = format!("{mira}/nodes");
    assert_eq!(server.call(Method::PUT, &path, Some(set)).await.0, 404);
    let over = format!("{mira}/nodes/start-over");
    assert_eq!(server.call(Method::POST, &over, None).await.0, 404);
}

/// Each of the account's three experimental settings is changed alone; the
/// ones not sent stay as stored.
#[tokio::test]
async fn each_experimental_setting_changes_alone() {
    let server = start().await;
    let on = json!({ "experimental": { "appeared": true, "nodes": true, "show_nodes": true } });
    assert_eq!(server.patch("/api/settings", on).await.0, 200);
    let hide = json!({ "experimental": { "show_nodes": false } });
    let (status, settings) = server.patch("/api/settings", hide).await;
    assert_eq!(status, 200, "{settings}");
    assert_eq!(
        settings["experimental"],
        json!({ "appeared": true, "nodes": true, "show_nodes": false })
    );
}

/// Settings' Experimental section gone takes the story director off with it
/// and keeps it off, so no switch is on with no place to turn it off.
#[tokio::test]
async fn the_experimental_section_gone_turns_the_director_off() {
    let server = start().await;
    director_on(&server).await;
    let gone = json!({ "experimental": { "appeared": false } });
    let (status, settings) = server.patch("/api/settings", gone).await;
    assert_eq!(status, 200, "{settings}");
    assert_eq!(
        settings["experimental"],
        json!({ "appeared": false, "nodes": false, "show_nodes": false })
    );
    // Nor is it turned on while the section is gone.
    let on = json!({ "experimental": { "nodes": true } });
    let (status, settings) = server.patch("/api/settings", on).await;
    assert_eq!(status, 200, "{settings}");
    assert_eq!(settings["experimental"]["nodes"], json!(false));
}
