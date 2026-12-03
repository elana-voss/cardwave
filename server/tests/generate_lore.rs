//! A reply's prompt and what it tells of it: the context each part took (the
//! provider's count where it told one near the estimate, and the older
//! messages that fit by its ratio to the estimate), the
//! lorebook entries it was given, where its prompt began (`history_start`), a
//! reply continued, the user's message written
//! and bettered by the model, and the time told to a character writing first.
//! The stand-in model server is `common::streamed`.

mod common;

use common::server::{event, start};
use common::streamed::*;
use serde_json::{Value, json};

#[tokio::test]
async fn a_reply_says_how_much_of_the_context_its_prompt_took_part_by_part_and_each_message_its_tokens()
 {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let mut socket = server.listen().await;
    let (_, view) = server.get(&chat).await;
    // A message no model wrote has no context of its own, and its tokens all the same.
    assert_eq!(view["messages"][1]["context"], Value::Null);
    assert!(view["messages"][1]["tokens"].as_u64().unwrap() > 0);
    written(&server, &mut provider, &mut socket, &chat, json!({})).await;
    let (_, view) = server.get(&chat).await;
    let context = &view["messages"][2]["context"];
    let (used, size) = (
        context["used"].as_u64().unwrap(),
        context["size"].as_u64().unwrap(),
    );
    assert!(used > 0 && used < size, "{context}");
    // "Sent to the AI": its parts add up to what the prompt took; the card and the chat are in it.
    let sent = &view["messages"][2]["sent"];
    let part = |name: &str| sent[name].as_u64().unwrap();
    assert_eq!(common::sent_sum(sent), used, "{sent}");
    assert!(part("card") > 0 && part("history") > 0, "{sent}");
    assert_eq!(view["messages"][1]["sent"], Value::Null);
}

/// The last piece of a stream where the provider tells its usage: `input` tokens of the prompt.
fn usage(input: u64) -> Vec<u8> {
    format!(
        "data: {}

",
        json!({ "choices": [], "usage": { "prompt_tokens": input, "completion_tokens": 4 } })
    )
    .into_bytes()
}

#[tokio::test]
async fn a_reply_s_context_is_the_provider_s_count_where_it_told_one_near_the_estimate() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let mut socket = server.listen().await;
    // How each reply's stream ends, by the count told as a share of the estimate; whether it is kept.
    enum End {
        Done,
        Cut,
        Stopped,
    }
    let cases = [
        (Some(0.9), End::Done, true),
        (Some(2.0), End::Done, false),
        (Some(0.0), End::Done, false),
        (None, End::Done, false),
        (Some(0.9), End::Cut, false),
        (Some(0.9), End::Stopped, false),
    ];
    for (at, (share, end, kept)) in cases.into_iter().enumerate() {
        if at > 0 {
            let ask = json!({ "content": "And then?" });
            assert_eq!(server.post(&format!("{chat}/messages"), ask).await.0, 201);
        }
        let (status, message) = generate(&server, &chat, json!({})).await;
        assert_eq!(status, 202, "{message}");
        let estimate = message["context"]["used"].as_u64().unwrap();
        let told = share.map(|share| (estimate as f64 * share) as u64);
        // The chat asks its title after its first reply (`chats::title`), which is answered aside.
        let asked = provider.next_reply().await;
        let mut answer = says("The causeway floods.");
        if let Some(told) = told {
            answer.extend(usage(told));
        }
        if matches!(end, End::Done) {
            answer.extend(DONE);
        }
        asked.answer.send(answer).unwrap();
        match end {
            End::Done => {}
            End::Cut => drop(asked),
            End::Stopped => {
                // The words are written before the stop, which the usage after them has not ended.
                while event(&mut socket).await["type"] != "reply_text" {}
                assert_eq!(server.post(&format!("{chat}/stop"), json!({})).await.0, 204);
            }
        }
        let so_far = if matches!(end, End::Stopped) {
            "The causeway floods."
        } else {
            ""
        };
        follow(&mut socket, so_far).await;
        let (_, view) = server.get(&chat).await;
        let reply = view["messages"].as_array().unwrap().last().unwrap().clone();
        let used = reply["context"]["used"].as_u64().unwrap();
        let want = if kept { told.unwrap() } else { estimate };
        assert_eq!(used, want, "case {at}: told {told:?} of {estimate}");
        // "Sent to the AI" adds up to the count shown.
        let sum = common::sent_sum(&reply["sent"]);
        assert_eq!(sum, used, "case {at}: {}", reply["sent"]);
    }
}

/// Answers the chat's next reply, its title asked aside, telling `share` of
/// the reply's estimate as the prompt's tokens. Returns the messages it was sent.
async fn told(provider: &mut Provider, estimate: u64, share: f64) -> Value {
    let asked = provider.next_reply().await;
    let told = (estimate as f64 * share) as u64;
    let answer = [says("The causeway floods.").as_slice(), &usage(told), DONE].concat();
    asked.answer.send(answer).unwrap();
    asked.body["messages"].clone()
}

#[tokio::test]
async fn a_chat_near_the_model_s_limit_sends_as_many_older_messages_as_the_provider_s_count_lets_fit()
 {
    let server = start().await;
    let mut provider = Provider::start().await;
    let url = provider.url.clone();
    let at = |model: &str| {
        json!({ "base_url": url, "model": model, "api_key": "sk-test",
                "sampling": { "context_size": 2000 } })
    };
    assert_eq!(server.put("/api/provider", at("test-model")).await.0, 200);
    let chat = chat(&server).await;
    let mut socket = server.listen().await;
    let line = "The tide comes in over the old stones of the causeway. ".repeat(27);
    // Fewer than a memory's block of 20 messages in all, so no memory is read.
    for _ in 0..10 {
        let ask = json!({ "content": line });
        assert_eq!(server.post(&format!("{chat}/messages"), ask).await.0, 201);
    }
    // Each reply's provider counts half its estimate. The view shows a prompt
    // fitted by a ratio as estimated by it: of the second, the count itself.
    let mut sent = Vec::new();
    for (model, share) in [
        ("test-model", 0.5),
        ("test-model", 1.0),
        ("other-model", 0.5),
    ] {
        if model == "other-model" {
            assert_eq!(server.put("/api/provider", at(model)).await.0, 200);
        }
        let (status, message) = generate(&server, &chat, json!({})).await;
        assert_eq!(status, 202, "{message}");
        let estimate = message["context"]["used"].as_u64().unwrap();
        let messages = told(&mut provider, estimate, share).await;
        follow(&mut socket, "").await;
        sent.push((messages.as_array().unwrap().len(), estimate));
        let ask = json!({ "content": line });
        assert_eq!(server.post(&format!("{chat}/messages"), ask).await.0, 201);
    }
    let [(first, _), (second, estimate), (other, _)] = sent[..] else {
        unreachable!()
    };
    // Without a count, a tenth of what the reply leaves (1,800) is kept for the
    // estimate's error; with one, a twentieth and the rest at its ratio.
    assert!(first < 12, "the history is cut: {first}");
    assert!(second >= first + 3, "{first} then {second}");
    assert!(estimate <= 1_710 && estimate > 810, "{estimate}");
    // Another model's prompt counts as estimated.
    assert!(other.abs_diff(first) <= 3, "{first} then {other}");
}

/// A reply names the oldest message its prompt held where older ones were left
/// out (the chat's line "Earlier messages are no longer sent to the AI"), none
/// where the whole chat was sent; a continue keeps its own prompt's.
#[tokio::test]
async fn a_reply_names_where_its_prompt_began_and_a_continue_moves_it() {
    let server = start().await;
    let mut provider = Provider::start().await;
    let at = json!({ "base_url": provider.url, "model": "test-model", "api_key": "sk-test",
                     "sampling": { "context_size": 2000 } });
    assert_eq!(server.put("/api/provider", at).await.0, 200);
    let chat = chat(&server).await;
    let mut socket = server.listen().await;
    let line = "The tide comes in over the old stones of the causeway. ".repeat(27);
    let start = |view: &Value| {
        view["messages"].as_array().unwrap().last().unwrap()["history_start"].clone()
    };
    async fn answer(provider: &mut Provider, text: String) {
        let asked = provider.next_reply().await;
        asked
            .answer
            .send([says(&text).as_slice(), DONE].concat())
            .unwrap()
    }

    // The whole chat fits: no start.
    generate(&server, &chat, json!({})).await;
    answer(&mut provider, line.repeat(2)).await;
    follow(&mut socket, "").await;
    assert_eq!(start(&server.get(&chat).await.1), Value::Null);

    // Longer than the context: the start is a message of the chat after its first.
    for _ in 0..8 {
        let ask = json!({ "content": line });
        assert_eq!(server.post(&format!("{chat}/messages"), ask).await.0, 201);
    }
    generate(&server, &chat, json!({})).await;
    answer(&mut provider, line.repeat(2)).await;
    follow(&mut socket, "").await;
    let (_, view) = server.get(&chat).await;
    let ids: Vec<&Value> = view["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| &m["id"])
        .collect();
    let first = start(&view);
    let at = ids
        .iter()
        .position(|id| **id == first)
        .expect("a message of the chat");
    assert!(at > 0, "{first}");

    // Continued, the reply's own words push its prompt's start later.
    generate(&server, &chat, json!({ "continue": true })).await;
    answer(&mut provider, " The gulls cry.".into()).await;
    follow(&mut socket, &line.repeat(2)).await;
    let (_, view) = server.get(&chat).await;
    let later = ids
        .iter()
        .position(|id| **id == start(&view))
        .expect("a message of the chat");
    assert!(later > at, "{at} then {later}");
}

#[tokio::test]
async fn a_reply_says_which_lorebook_entries_it_was_given_and_a_chat_can_leave_them_out() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let mut socket = server.listen().await;
    let (_, view) = server.get(&chat).await;
    let card = view["characters"][0]["card_id"].as_i64().unwrap();
    let coast = |on: bool, removed: Value| json!([{ "card_id": card, "reference": "lorebook.coast", "name": "coast", "on": on, "entries": ["lore.wreck", "lore.lamp", "lore.off"], "removed": removed, "trashed": false, "taken": false, "everywhere": false, "persona": false }]);
    let lamp = json!({ "card_id": card, "reference": "lore.lamp", "name": "lamp" });
    assert_eq!(view["lorebooks"], coast(true, json!([])));
    // A greeting and the user's message were given nothing.
    assert_eq!(
        (&view["messages"][0]["lore"], &view["messages"][1]["lore"]),
        (&json!([]), &json!([]))
    );

    // Asked for a reply, the answer says at once what the prompt holds; so do the reply's end and the chat.
    let (lore, prompt) = written(&server, &mut provider, &mut socket, &chat, json!({})).await;
    assert_eq!(lore, json!([lamp]));
    assert!(has(&prompt, "The lamp must never go out."));
    assert_eq!(
        server.get(&chat).await.1["messages"][2]["lore"],
        json!([lamp])
    );

    // The entry left out: the next reply is written without it, and the first one's record stays.
    let set = |reference: &'static str, on: bool| {
        let (server, chat) = (&server, &chat);
        async move {
            server
                .put(
                    &format!("{chat}/lore"),
                    json!({ "card_id": card, "reference": reference, "on": on }),
                )
                .await
        }
    };
    assert_eq!(
        set("lore.lamp", false).await,
        (200, coast(true, json!([lamp])))
    );
    let again = || json!({ "regenerate": true });
    let (lore, prompt) = written(&server, &mut provider, &mut socket, &chat, again()).await;
    assert_eq!(lore, json!([]));
    assert!(!has(&prompt, "The lamp must never go out."));
    let (_, view) = server.get(&chat).await;
    assert_eq!(view["lorebooks"], coast(true, json!([lamp])));
    let first = view["messages"][2]["swipes"][0].as_i64().unwrap();
    let (_, view) = server
        .put(&format!("{chat}/head"), json!({ "message_id": first }))
        .await;
    assert_eq!(view["messages"][2]["lore"], json!([lamp]));

    // Taken back in, with the whole lorebook switched off: still nothing of it.
    assert_eq!(set("lore.lamp", true).await, (200, coast(true, json!([]))));
    assert_eq!(
        set("lorebook.coast", false).await,
        (200, coast(false, json!([])))
    );
    let (lore, prompt) = written(&server, &mut provider, &mut socket, &chat, again()).await;
    assert_eq!(lore, json!([]));
    assert!(!has(&prompt, "The lamp must never go out."));
    // Switched on again, it is back.
    assert_eq!(set("lorebook.coast", true).await.0, 200);
    let (lore, prompt) = written(&server, &mut provider, &mut socket, &chat, again()).await;
    assert_eq!(lore, json!([lamp]));
    assert!(has(&prompt, "The lamp must never go out."));

    // What the chat does not have is refused, and so is a chat that is not there.
    assert_eq!(set("lore.nothing", false).await.0, 400);
    let other = json!({ "card_id": card, "reference": "lorebook.coast", "on": false });
    assert_eq!(server.put("/api/chats/999/lore", other).await.0, 404);
}

#[tokio::test]
async fn a_chat_takes_a_lorebook_of_the_library_along_and_its_replies_say_what_it_gave_them() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let mut socket = server.listen().await;
    let file = json!({ "name": "Harbour", "entries": [
        { "keys": ["tonight"], "comment": "Pier", "content": "The pier is rotten.", "insertion_order": 200 },
        { "keys": [], "comment": "Bell", "content": "The bell rings in fog.", "constant": true, "insertion_order": 150 },
    ]});
    let (_, imported) = server
        .upload("/api/lorebooks", file.to_string().into_bytes())
        .await;
    let harbour = imported["lorebook"]["id"].as_i64().unwrap();
    let card = server.get(&chat).await.1["characters"][0]["card_id"]
        .as_i64()
        .unwrap();
    let lamp = json!({ "card_id": card, "reference": "lore.lamp", "name": "lamp" });
    let bell = json!({ "lorebook_id": harbour, "reference": "lore.harbour-bell", "name": "Bell" });
    let pier = json!({ "lorebook_id": harbour, "reference": "lore.harbour-pier", "name": "Pier" });
    let book = |removed: Value| json!({ "lorebook_id": harbour, "reference": "lorebook.harbour", "name": "Harbour", "on": true, "entries": ["lore.harbour-pier", "lore.harbour-bell"], "removed": removed, "trashed": false, "taken": true, "everywhere": false, "persona": false });
    let delete = async |path: &str| server.call(reqwest::Method::DELETE, path, None).await;

    // Taken along, it stands after the characters' own.
    let take = format!("{chat}/lorebooks");
    let (status, listed) = server.post(&take, json!({ "lorebook_id": harbour })).await;
    assert_eq!(
        (status, listed.as_array().unwrap().len(), &listed[1]),
        (200, 2, &book(json!([])))
    );
    assert_eq!(server.get(&chat).await.1["lorebooks"], listed);

    // A reply is given its entries among the card's, each noted with where it is from.
    let (lore, prompt) = written(&server, &mut provider, &mut socket, &chat, json!({})).await;
    assert_eq!(lore, json!([lamp, bell, pier]));
    assert!(has(&prompt, "The bell rings in fog.") && has(&prompt, "The pier is rotten."));

    // An entry is left out of the chat by the lorebook it is from.
    let lore_path = format!("{chat}/lore");
    let out = json!({ "lorebook_id": harbour, "reference": "lore.harbour-bell", "on": false });
    let (status, listed) = server.put(&lore_path, out).await;
    assert_eq!((status, &listed[1]), (200, &book(json!([bell]))));
    let again = || json!({ "regenerate": true });
    let (lore, prompt) = written(&server, &mut provider, &mut socket, &chat, again()).await;
    assert_eq!(lore, json!([lamp, pier]));
    assert!(!has(&prompt, "The bell rings in fog.") && has(&prompt, "The pier is rotten."));
    // A change has to say where the lore is from.
    assert_eq!(
        server
            .put(
                &lore_path,
                json!({ "reference": "lore.harbour-bell", "on": true })
            )
            .await
            .0,
        422
    );

    // Let go, the next reply has nothing of it, and the earlier ones keep what they noted.
    let (status, listed) = delete(&format!("{take}/{harbour}")).await;
    assert_eq!(
        (status, listed.as_array().unwrap().len(), &listed[0]["name"]),
        (200, 1, &json!("coast"))
    );
    let (lore, prompt) = written(&server, &mut provider, &mut socket, &chat, again()).await;
    assert_eq!(lore, json!([lamp]));
    assert!(!has(&prompt, "The pier is rotten."));
    let (_, view) = server.get(&chat).await;
    let first = view["messages"][2]["swipes"][0].as_i64().unwrap();
    let (_, view) = server
        .put(&format!("{chat}/head"), json!({ "message_id": first }))
        .await;
    assert_eq!(view["messages"][2]["lore"], json!([lamp, bell, pier]));

    // What is not there is neither taken nor let go, and one in the Trash is not taken.
    assert_eq!(delete(&format!("{take}/{harbour}")).await.0, 400);
    assert_eq!(
        server.post(&take, json!({ "lorebook_id": 999 })).await.0,
        404
    );
    assert_eq!(
        server
            .post(
                "/api/chats/999/lorebooks",
                json!({ "lorebook_id": harbour })
            )
            .await
            .0,
        404
    );
    assert_eq!(
        delete(&format!("/api/chats/999/lorebooks/{harbour}"))
            .await
            .0,
        404
    );
    server
        .patch(
            &format!("/api/lorebooks/{harbour}"),
            json!({ "trashed": true }),
        )
        .await;
    let (status, error) = server.post(&take, json!({ "lorebook_id": harbour })).await;
    assert_eq!(
        (status, error["error"].as_str().unwrap()),
        (
            400,
            "the lorebook “Harbour” is in the Trash; restore it to use it"
        )
    );
}

#[tokio::test]
async fn a_reply_is_continued_in_its_own_message() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let mut socket = server.listen().await;
    generate(&server, &chat, json!({})).await;
    provider
        .next()
        .await
        .answer
        .send([&says("The tide.")[..], DONE].concat())
        .unwrap();
    let first = follow(&mut socket, "").await.1["message"].clone();

    // The model is given the reply as it stands and asked to go on; its words
    // follow the reply's in a paragraph of their own, without the space it began with.
    let (status, going) = generate(&server, &chat, json!({ "continue": true })).await;
    assert_eq!(status, 202, "{going}");
    assert_eq!(
        (&going["id"], &going["content"], &going["complete"]),
        (&first["id"], &json!("The tide."), &json!(false))
    );
    let asked = provider.next().await;
    let prompt = &asked.body["messages"];
    assert!(has(prompt, "The tide."));
    assert!(
        prompt
            .as_array()
            .unwrap()
            .contains(&json!({ "role": "user", "content": "[Continue your last message without repeating its original content.]" }))
    );
    asked
        .answer
        .send([&says(" It turns at")[..], &says(" midnight.")[..], DONE].concat())
        .unwrap();
    // The end tells the reply as it is, which may be more than was pushed.
    let ended = follow(&mut socket, "The tide.").await.1;
    let text = "The tide.\n\nIt turns at midnight.";
    assert_eq!(
        (&ended["message"]["content"], &ended["message"]["complete"]),
        (&json!(text), &json!(true))
    );
    let (_, view) = server.get(&chat).await;
    let messages = view["messages"].as_array().unwrap();
    assert_eq!(
        (
            messages.len(),
            &messages[2]["content"],
            &messages[2]["swipes"]
        ),
        (3, &json!(text), &json!([first["id"]]))
    );

    // Cut off inside a sentence, a reply goes on in it.
    let id = first["id"].as_i64().unwrap();
    server
        .patch(
            &format!("/api/messages/{id}"),
            json!({ "content": "She walked to the" }),
        )
        .await;
    generate(&server, &chat, json!({ "continue": true })).await;
    provider
        .next()
        .await
        .answer
        .send([&says("door.")[..], DONE].concat())
        .unwrap();
    assert_eq!(
        follow(&mut socket, "She walked to the").await.1["message"]["content"],
        "She walked to the door."
    );

    // Stopped before its first word, or failing, the reply keeps what it had.
    generate(&server, &chat, json!({ "continue": true })).await;
    let _asked = provider.next().await;
    server.post(&format!("{chat}/stop"), json!({})).await;
    let ended = follow(&mut socket, "She walked to the door.").await.1;
    assert_eq!(
        (&ended["message"]["content"], &ended["error"]),
        (&json!("She walked to the door."), &Value::Null)
    );
    generate(&server, &chat, json!({ "continue": true })).await;
    provider.next().await.answer.send(DONE.to_vec()).unwrap();
    let ended = follow(&mut socket, "She walked to the door.").await.1;
    assert_eq!(ended["message"]["content"], "She walked to the door.");
    assert_eq!(ended["error"]["code"], "no_text");

    // After a blank the words follow as they come; a reply without words has nothing to go on from.
    server
        .patch(
            &format!("/api/messages/{id}"),
            json!({ "content": "She waited.\n" }),
        )
        .await;
    generate(&server, &chat, json!({ "continue": true })).await;
    provider
        .next()
        .await
        .answer
        .send([&says("Then she left.")[..], DONE].concat())
        .unwrap();
    assert_eq!(
        follow(&mut socket, "She waited.\n").await.1["message"]["content"],
        "She waited.\nThen she left."
    );
    server
        .patch(&format!("/api/messages/{id}"), json!({ "content": " " }))
        .await;
    let (status, refused) = generate(&server, &chat, json!({ "continue": true })).await;
    assert_eq!(
        (status, &refused["error"]),
        (400, &json!("the reply has no text to continue"))
    );

    // Only a character's reply is continued, and not as it is written again.
    assert_eq!(
        generate(
            &server,
            &chat,
            json!({ "continue": true, "regenerate": true })
        )
        .await
        .0,
        400
    );
    server
        .put(
            &format!("{chat}/head"),
            json!({ "message_id": first["parent_id"] }),
        )
        .await;
    let (status, refused) = generate(&server, &chat, json!({ "continue": true })).await;
    assert_eq!(
        (status, &refused["error"]),
        (400, &json!("only a character's reply can be continued"))
    );
    assert_eq!(
        generate(&server, "/api/chats/999", json!({ "continue": true }))
            .await
            .0,
        404
    );
}

#[tokio::test]
async fn the_model_writes_the_users_message_and_betters_it() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let draft = format!("{chat}/draft");

    // Written for the user: the chat's prompt, and what to write as long as the
    // user's own messages are; the user's name before it is taken off.
    let (answer, ()) = tokio::join!(server.post(&draft, json!({})), async {
        let asked = provider.next().await;
        let prompt = &asked.body["messages"];
        assert!(has(prompt, "Keeper of the north light") && has(prompt, "Why tonight?"));
        let ask = json!({ "role": "user", "content": "[Write your next reply from the point of view of Guest, using the user persona and the chat history so far as a guideline for the writing style of Guest. Don't write as Mira or system. Don't describe actions of Mira. Limit your response to approximately 1 sentence.]" });
        assert!(prompt.as_array().unwrap().contains(&ask), "{prompt}");
        asked
            .answer
            .send(
                [
                    &says("Guest: I came")[..],
                    &says(" for the tide.")[..],
                    DONE,
                ]
                .concat(),
            )
            .unwrap();
    });
    assert_eq!(answer, (200, json!({ "content": "I came for the tide." })));

    // Bettered: the chat's last messages and the text, and what the model says
    // around its answer is taken off.
    let (answer, ()) = tokio::join!(
        server.post(&draft, json!({ "improve": " i want see lamp " })),
        async {
            let asked = provider.next().await;
            let prompt = &asked.body["messages"];
            assert_eq!(prompt[0]["role"], "system");
            assert!(
                prompt[0]["content"]
                    .as_str()
                    .unwrap()
                    .contains("input improver")
            );
            // The chat's messages, the characters' too.
            assert!(has(prompt, "Why tonight?") && has(prompt, "You picked a night for it"));
            let ask = last(prompt);
            assert!(
                ask.contains("easier for Mira to respond")
                    && ask.ends_with("# Current message from Guest:\ni want see lamp]"),
                "{ask}"
            );
            asked
                .answer
                .send(
                    [
                        &says("\"Improved message: I want to see the lamp.\"")[..],
                        DONE,
                    ]
                    .concat(),
                )
                .unwrap();
        }
    );
    assert_eq!(
        answer,
        (200, json!({ "content": "I want to see the lamp." }))
    );

    // Quotes that are the user's own, and words that only begin like what a model says before its answer, stay.
    for (mine, answer) in [
        ("\"Come here,\" I whisper.", "\"Come here,\" I whisper."),
        ("\"I'm here.\"", "\"I am here.\""),
        ("better security", "Improved security is all I ask."),
        (
            "come here i whisper now",
            "\"Come here,\" I whisper, \"now.\"",
        ),
    ] {
        let (got, ()) = tokio::join!(server.post(&draft, json!({ "improve": mine })), async {
            provider
                .next()
                .await
                .answer
                .send([&says(answer)[..], DONE].concat())
                .unwrap();
        });
        assert_eq!(got, (200, json!({ "content": answer })));
    }

    // The chat is as it was, and nothing is asked of a model for nothing.
    let (_, view) = server.get(&chat).await;
    assert_eq!(view["messages"].as_array().unwrap().len(), 2);
    assert_eq!(server.post(&draft, json!({ "improve": "  " })).await.0, 400);
    assert_eq!(server.post("/api/chats/999/draft", json!({})).await.0, 404);
    let (answer, ()) = tokio::join!(server.post(&draft, json!({})), async {
        provider.next().await.answer.send(DONE.to_vec()).unwrap();
    });
    assert_eq!(
        answer,
        (
            400,
            json!({ "code": "no_text", "error": "the model sent no text", "details": {} })
        )
    );
}

/// A character writing first, the newest message its own greeting, is told the
/// time after the chat's log; a reply to the user's message just sent is not.
#[tokio::test]
async fn a_character_writing_first_is_told_the_time() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let (_, card) = server.upload("/api/cards", common::card_file()).await;
    let new = json!({ "characters": [{ "version_id": card["version_id"], "character": "mira" }] });
    let (_, view) = server.post("/api/chats", new).await;
    let first = format!("/api/chats/{}", view["chat"]["id"]);
    assert_eq!(generate(&server, &first, json!({})).await.0, 202);
    let prompt = provider.next().await.body["messages"].clone();
    // After the log, before the card's post-history instructions.
    let note = &prompt.as_array().unwrap().iter().rev().nth(1).unwrap();
    assert_eq!(note["role"], "system");
    let said = note["content"].as_str().unwrap();
    assert!(
        said.starts_with("[It is ")
            && said.ends_with("The last message was written less than a minute ago.]"),
        "{said}"
    );
    server.post(&format!("{first}/stop"), json!({})).await;

    let (_, view) = server
        .post(
            "/api/chats",
            json!({ "characters": [{ "version_id": card["version_id"], "character": "mira" }] }),
        )
        .await;
    let answered = format!("/api/chats/{}", view["chat"]["id"]);
    server
        .post(
            &format!("{answered}/messages"),
            json!({ "content": "Why tonight?" }),
        )
        .await;
    assert_eq!(generate(&server, &answered, json!({})).await.0, 202);
    let prompt = provider.next().await.body["messages"].clone();
    assert!(!has(&prompt, "[It is "));
}

#[tokio::test]
async fn the_words_in_the_field_steer_write_for_me_and_a_continued_reply() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let draft = format!("{chat}/draft");

    // Write for me is told the direction inside its instruction; it is sent as no message.
    let (answer, ()) = tokio::join!(
        server.post(&draft, json!({ "direction": "  she asks about the lamp " })),
        async {
            let asked = provider.next().await;
            let prompt = &asked.body["messages"];
            assert!(
                has(
                    prompt,
                    "Limit your response to approximately 1 sentence. Follow this direction from Guest: she asks about the lamp]"
                ) && !has(prompt, "  she asks"),
                "{prompt}"
            );
            asked
                .answer
                .send([&says("Is the lamp lit?")[..], DONE].concat())
                .unwrap();
        }
    );
    assert_eq!(answer, (200, json!({ "content": "Is the lamp lit?" })));
    // An improvement has the field's words as its message, so no direction besides.
    let both = json!({ "improve": "hello", "direction": "kinder" });
    assert_eq!(server.post(&draft, both).await.0, 400);

    // A continued reply is told it too; a direction without continuing is refused.
    let mut socket = server.listen().await;
    generate(&server, &chat, json!({})).await;
    provider
        .next()
        .await
        .answer
        .send([&says("The tide.")[..], DONE].concat())
        .unwrap();
    follow(&mut socket, "").await;
    let (status, _) = generate(&server, &chat, json!({ "direction": "darker" })).await;
    assert_eq!(status, 400);
    let (status, going) = generate(
        &server,
        &chat,
        json!({ "continue": true, "direction": "it grows darker" }),
    )
    .await;
    assert_eq!(status, 202, "{going}");
    let asked = provider.next().await;
    assert!(has(
        &asked.body["messages"],
        "[Continue your last message without repeating its original content. Follow this direction from Guest: it grows darker]"
    ));
    asked
        .answer
        .send([&says(" Night came.")[..], DONE].concat())
        .unwrap();
    follow(&mut socket, "The tide.").await;
    let (_, view) = server.get(&chat).await;
    assert_eq!(view["messages"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn a_draft_cut_off_mid_sentence_ends_with_its_last_whole_sentence() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let whole = "I came all this way for the tide tonight. Tell me what it brings.";
    let draft = format!("{chat}/draft");
    let (answer, ()) = tokio::join!(server.post(&draft, json!({})), async {
        let cut = json!({ "choices": [{ "delta": {}, "finish_reason": "length" }] });
        let cut = format!("data: {cut}\n\n");
        let words = says(&format!("{whole} And then I"));
        let asked = provider.next().await;
        asked
            .answer
            .send([&words[..], cut.as_bytes(), DONE].concat())
            .unwrap();
    });
    assert_eq!(answer, (200, json!({ "content": whole })));
}

#[tokio::test]
async fn a_draft_whose_end_the_provider_did_not_name_is_kept_as_it_came() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let whole = "I nod and follow her down the hall. Where are we going";
    let draft = format!("{chat}/draft");
    let improve = json!({ "improve": "I nod, follow her down the hall. Where are we going" });
    let (answer, ()) = tokio::join!(server.post(&draft, improve), async {
        let asked = provider.next().await;
        asked
            .answer
            .send([&says(whole)[..], DONE].concat())
            .unwrap();
    });
    assert_eq!(answer, (200, json!({ "content": whole })));
}
