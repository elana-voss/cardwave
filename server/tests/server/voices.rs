//! The account's own voices and its characters' (`api/voices.rs`,
//! `voice::own`): a voice is made of a recording, brought to the shipped ones'
//! form, renamed and deleted, and reads as any voice; a card's character
//! reads in its voice, else in one it gets by itself, narration in the
//! account's. The stand-in voice of
//! `voice::Setup::stand_in` speaks, never Pocket TTS.

use crate::common;

use std::collections::BTreeSet;

use crate::common::embedder::Embedder;
use crate::common::server::{Server, start_voicing};
use cw_voice::own::{Character, voice_of};
use cw_voice::{self as voice, Gender, Setup};
use reqwest::Method;
use serde_json::{Value, json};

/// A WAV file of `seconds` of a tone, 16-bit stereo at 48,000 a second.
fn recording(seconds: f32) -> Vec<u8> {
    let count = (seconds * 48_000.0) as usize;
    let sound: Vec<f32> = (0..count)
        .map(|n| (n as f32 * 300.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.3)
        .collect();
    let data: Vec<u8> = sound
        .iter()
        .flat_map(|s| {
            let sample = ((s * 32767.0) as i16).to_le_bytes();
            [sample, sample].concat()
        })
        .collect();
    let mut file = b"RIFF".to_vec();
    file.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&2u16.to_le_bytes());
    file.extend_from_slice(&48_000u32.to_le_bytes());
    file.extend_from_slice(&(48_000u32 * 4).to_le_bytes());
    file.extend_from_slice(&4u16.to_le_bytes());
    file.extend_from_slice(&16u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&(data.len() as u32).to_le_bytes());
    file.extend_from_slice(&data);
    file
}

async fn voicing() -> (Embedder, Server) {
    let stand_in = Embedder::start().await;
    let server = start_voicing(Setup::stand_in(stand_in.file())).await;
    server.post("/api/voice/download", json!({})).await;
    loop {
        let (_, state) = server.get("/api/voice").await;
        if state["state"] == "ready" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    (stand_in, server)
}

/// What a text is read as: the stand-in's tone differs by voice.
async fn heard(server: &Server, body: Value) -> Vec<u8> {
    let answer = common::server::client()
        .post(format!("http://{}/api/voice/speak", server.addr))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status(), 200);
    answer.bytes().await.unwrap().to_vec()
}

/// Describes the card `card_id` as of characters of `genders`.
fn described(server: &Server, card_id: i64, genders: &[&str]) {
    let people: Vec<Value> = genders.iter().map(|g| json!({ "gender": g })).collect();
    let facets = json!({ "characters": people }).to_string();
    let db = server.db();
    db.with(|conn| {
        conn.execute(
            "insert or replace into card_descriptions (card_id, state, facets, updated_at) values (?1, 'described', ?2, 0)",
            (card_id, &facets),
        )
    })
    .unwrap();
}

#[tokio::test]
async fn a_card_without_a_voice_is_read_in_one_of_its_gender_and_narration_in_the_accounts() {
    let (_stand_in, server) = voicing().await;
    let mira = card(&server, "Mira", "North Light").await;
    let of = |body: Value| heard(&server, body);
    let by_itself = of(json!({ "text": "one", "card": mira })).await;
    let narration = of(json!({ "text": "one" })).await;
    assert_eq!(
        narration,
        of(json!({ "text": "one", "voice": "alba" })).await
    );
    assert_ne!(by_itself, narration);
    // Another account's card, or none: the default.
    assert_eq!(narration, of(json!({ "text": "one", "card": 9999 })).await);

    for (genders, gender) in [
        (&["female", "female"][..], Some(Gender::Female)),
        (&["male"][..], Some(Gender::Male)),
        (&["female", "male"][..], None),
        (&["trans-female"][..], None),
        (&[][..], None),
    ] {
        described(&server, mira, genders);
        let db = server.db();
        let found = cw_library::describe::one_gender(&db, mira).unwrap();
        assert_eq!(found, gender, "{genders:?}");
        let character = Some(Character { card: mira, gender });
        let voice = voice_of(&db, 0, None, character, None, "en").unwrap();
        let asked = json!({ "text": "one", "voice": voice.id() });
        let read = of(json!({ "text": "one", "card": mira })).await;
        assert_eq!(read, of(asked).await, "{genders:?}");
    }
}

#[test]
fn a_card_without_a_voice_gets_one_by_itself_of_its_gender_then_of_the_language() {
    let scratch = common::Scratch::new();
    let got = |gender, account: &str, code: &str| -> BTreeSet<String> {
        let voice = |card| {
            let character = Some(Character { card, gender });
            let chosen = voice_of(
                &scratch.db,
                scratch.user,
                None,
                character,
                Some(account),
                code,
            );
            chosen.unwrap().id().to_string()
        };
        assert!((1..60).all(|card| voice(card) == voice(card)));
        (1..60).map(voice).collect()
    };
    let set = |ids: &[&str]| -> BTreeSet<String> { ids.iter().map(|id| id.to_string()).collect() };
    // The default is never one of them, nor one whose gender is not known.
    assert_eq!(
        got(Some(Gender::Male), "paul", "en"),
        set(&["charles", "michael"])
    );
    let any = got(None, "vera", "en");
    assert!(any.contains("alba") && any.contains("paul") && any.contains("george"));
    assert!(!any.contains("vera") && !any.contains("lena"), "{any:?}");
    // In German: the German ones, and where the default is the only fit, any of the gender.
    assert_eq!(got(None, "alba", "de"), set(&["jonas", "lena"]));
    assert_eq!(got(Some(Gender::Female), "alba", "de"), set(&["lena"]));
    let women = got(Some(Gender::Female), "lena", "de");
    assert!(
        women.contains("vera") && women.contains("elise"),
        "{women:?}"
    );
    assert!(!women.contains("lena") && !women.contains("jonas"));
}

async fn speak(server: &Server, body: Value) -> u16 {
    common::server::client()
        .post(format!("http://{}/api/voice/speak", server.addr))
        .json(&body)
        .send()
        .await
        .unwrap()
        .status()
        .as_u16()
}

/// The account's own voices in the voice's state.
async fn own(server: &Server) -> Vec<Value> {
    let (_, state) = server.get("/api/voice").await;
    state["voices"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|voice| voice["own"] == true)
        .cloned()
        .collect()
}

#[test]
fn a_recording_is_made_one_channel_at_the_models_rate_and_at_most_thirty_seconds() {
    let made = voice::prepare(&recording(40.0)).unwrap();
    let (rate, sound) = voice::read_wav(&made).unwrap();
    assert_eq!((rate, sound.len()), (24_000, 30 * 24_000));
    let made = voice::prepare(&recording(4.0)).unwrap();
    assert_eq!(voice::read_wav(&made).unwrap().1.len(), 4 * 24_000);
    let short = voice::prepare(&recording(2.0)).unwrap_err().to_string();
    assert!(short.contains("too short"), "{short}");
}

#[tokio::test]
async fn a_voice_is_made_from_a_recording_renamed_and_deleted() {
    let (_stand_in, server) = voicing().await;
    let (status, made) = server
        .upload("/api/voice/own?name=%20My%20voice%20", recording(4.0))
        .await;
    assert_eq!(status, 200, "{made}");
    assert_eq!(made["name"], "My voice");
    assert_eq!(made["own"], true);
    let id = made["id"].as_str().unwrap().to_string();
    assert!(id.starts_with("own-"), "{id}");
    assert_eq!(own(&server).await, vec![made.clone()]);
    // It reads, chosen for a text or as the account's voice.
    assert_eq!(
        speak(&server, json!({ "text": "one", "voice": id })).await,
        200
    );
    let (status, _) = server.patch("/api/settings", json!({ "voice": id })).await;
    assert_eq!(status, 200);

    // Refused: no name, a recording too short, one that is no WAV.
    let (status, _) = server.upload("/api/voice/own?name=", recording(4.0)).await;
    assert_eq!(status, 400);
    let (status, why) = server
        .upload("/api/voice/own?name=Short", recording(1.0))
        .await;
    assert_eq!(status, 400, "{why}");
    let (status, _) = server
        .upload("/api/voice/own?name=Noise", b"not a wav".to_vec())
        .await;
    assert_eq!(status, 400);

    let (status, _) = server
        .patch(
            &format!("/api/voice/own/{id}"),
            json!({ "name": "Evening" }),
        )
        .await;
    assert_eq!(status, 200);
    assert_eq!(own(&server).await[0]["name"], "Evening");
    let (status, _) = server
        .patch("/api/voice/own/alba", json!({ "name": "Mine" }))
        .await;
    assert_eq!(status, 404);

    let (status, _) = server
        .call(Method::DELETE, &format!("/api/voice/own/{id}"), None)
        .await;
    assert_eq!(status, 200);
    assert!(own(&server).await.is_empty());
    // The account's voice gone, a text is read in the first.
    assert_eq!(speak(&server, json!({ "text": "one" })).await, 200);
    assert_eq!(
        speak(&server, json!({ "text": "one", "voice": id })).await,
        400
    );
}

/// A new card of `name`, its number.
async fn card(server: &Server, name: &str, title: &str) -> i64 {
    let card = json!({ "title": title, "tags": [], "creator": "", "name": name, "greetings": ["Hello."], "description": "", "personality": "", "scenario": "", "example_dialogue": "", "creator_notes": "" });
    let (status, made) = server.post("/api/cards/new", card).await;
    assert_eq!(status, 201, "{made}");
    made["card_id"].as_i64().unwrap()
}

#[tokio::test]
async fn a_characters_voice_reads_its_messages_until_it_is_taken_away() {
    let (_stand_in, server) = voicing().await;
    let mira = card(&server, "Mira", "North Light").await;
    let (_, list) = server.get("/api/voice/characters").await;
    assert_eq!(list, json!([]));
    let (status, list) = server
        .put(
            &format!("/api/voice/characters/{mira}"),
            json!({ "voice": "marius" }),
        )
        .await;
    assert_eq!(status, 200, "{list}");
    assert_eq!(
        list,
        json!([{ "card_id": mira, "name": "Mira", "title": "North Light", "voice": "marius" }])
    );
    assert_eq!(
        speak(&server, json!({ "text": "one", "card": mira })).await,
        200
    );
    let (status, _) = server
        .put(
            &format!("/api/voice/characters/{mira}"),
            json!({ "voice": "nobody" }),
        )
        .await;
    assert_eq!(status, 400);
    let (status, _) = server
        .put("/api/voice/characters/9999", json!({ "voice": "marius" }))
        .await;
    assert_eq!(status, 404);

    // A voice made and given to the card, then deleted: the card has none.
    let (_, made) = server
        .upload("/api/voice/own?name=Mine", recording(4.0))
        .await;
    let id = made["id"].as_str().unwrap().to_string();
    server
        .put(
            &format!("/api/voice/characters/{mira}"),
            json!({ "voice": id }),
        )
        .await;
    let (_, list) = server.get("/api/voice/characters").await;
    assert_eq!(list[0]["voice"], id.as_str());
    server
        .call(Method::DELETE, &format!("/api/voice/own/{id}"), None)
        .await;
    let (_, list) = server.get("/api/voice/characters").await;
    assert_eq!(list, json!([]));

    server
        .put(
            &format!("/api/voice/characters/{mira}"),
            json!({ "voice": "marius" }),
        )
        .await;
    let (status, list) = server
        .call(
            Method::DELETE,
            &format!("/api/voice/characters/{mira}"),
            None,
        )
        .await;
    assert_eq!((status, list), (200, json!([])));
}

#[test]
fn a_text_reads_in_the_voice_asked_else_the_cards_else_for_no_card_the_accounts_else_the_first() {
    use cw_voice::own::Storage as _;
    let scratch = common::Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let card = common::import_whole(db, me, &common::card_file())
        .unwrap()
        .card_id;
    let id = |asked: Option<&str>, card: Option<i64>, account: Option<&str>| {
        let character = card.map(|card| Character { card, gender: None });
        voice_of(db, me, asked, character, account, "en")
            .unwrap()
            .id()
            .to_string()
    };
    assert_eq!(id(None, None, None), "alba");
    let by_itself = id(None, Some(card), Some("vera"));
    assert_ne!(by_itself, "vera");
    assert!(db.set_character_voice(me, card, Some("marius")).unwrap());
    assert_eq!(id(None, Some(card), Some("vera")), "marius");
    assert_eq!(id(Some("anna"), Some(card), Some("vera")), "anna");
    assert_eq!(id(None, None, Some("vera")), "vera");
    // A voice that is gone counts as none.
    assert!(db.set_character_voice(me, card, Some("own-77")).unwrap());
    assert_eq!(id(None, Some(card), Some("vera")), by_itself);
    assert!(db.set_character_voice(me, card, Some("at:nova")).unwrap());
    assert_eq!(id(None, Some(card), Some("vera")), by_itself);
    assert_eq!(id(None, None, Some("own-78")), "alba");
    assert!(voice_of(db, me, Some("own-77"), None, None, "en").is_err());
}
