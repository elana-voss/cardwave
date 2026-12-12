//! Accounts (`api/accounts.rs`): other devices reach the server once its owner
//! lets them, and every address, the socket and the pictures ask them to sign
//! in; each account holds its own; wrong passwords are held back; on this
//! computer an account is switched to and back.
//!
//! `Device` (`common::server`) is a browser of its own, at the address of the
//! home network's listener or at the server's own.

use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::common::api::{Api, JSON, held, says};
use crate::common::model::{Model, SLOW_TITLE, next_event, stream, text_piece};
use crate::common::server::{Device, Server, WAIT, event, phone, start, start_behind};
use cw_platform::firewall::{Door, Firewall};
use reqwest::Method;
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;

/// Adds the account `name` with `password`: its number.
async fn add(server: &Server, name: &str, password: &str) -> i64 {
    let account = json!({ "name": name, "password": password });
    let (status, added) = server.post("/api/accounts", account).await;
    assert_eq!(status, 201, "{added}");
    added["id"].as_i64().unwrap()
}

async fn persona(device: &mut Device, name: &str) {
    let made = json!({ "name": name, "description": "" });
    assert_eq!(device.post("/api/personas", made).await.0, 201);
}

#[tokio::test]
async fn another_device_signs_in_to_an_account_which_holds_its_own() {
    let server = start().await;
    let mut here = Device::at(&format!("http://{}", server.addr));
    persona(&mut here, "Wanderer").await;
    let mut phone = phone(&server).await;
    // Every address, the socket and a picture ask for a session; the page itself and the status do not.
    assert_eq!(phone.get("/api/personas").await, (401, json!("sign in")));
    assert_eq!(
        phone.get("/api/card-versions/1/image").await,
        (401, json!("sign in"))
    );
    assert!(phone.listen().await.unwrap_err().contains("401"));
    assert_eq!(phone.get("/api/status").await.0, 200);
    // This computer's account has no password, so no account can sign in from there.
    let (_, signing) = phone.get("/api/sign-in").await;
    assert_eq!(
        signing,
        json!({ "needed": true, "remote": true, "accounts": [] })
    );

    let ada = add(&server, "Ada", "tide pool").await;
    let (_, signing) = phone.get("/api/sign-in").await;
    let line =
        json!({ "id": ada, "name": "Ada", "local": false, "current": false, "password": true });
    assert_eq!(signing["accounts"], json!([line]));
    assert_eq!(phone.sign_in(ada, Some("tide")).await, 401);
    assert_eq!(phone.sign_in(ada, None).await, 401);
    assert_eq!(phone.sign_in(ada, Some("tide pool")).await, 204);
    assert_eq!(phone.get("/api/sign-in").await.1["needed"], false);
    assert_eq!(phone.get("/api/account").await.1["name"], "Ada");
    assert!(phone.listen().await.is_ok());
    // Each account holds its own.
    assert_eq!(phone.personas().await, Vec::<String>::new());
    persona(&mut phone, "Sailor").await;
    assert_eq!(phone.personas().await, ["Sailor"]);
    assert_eq!(here.personas().await, ["Wanderer"]);
    // What serves every account is this computer's account's to change.
    let another = json!({ "name": "Bo", "password": "x" });
    assert_eq!(phone.post("/api/accounts", another).await.0, 403);
    assert_eq!(phone.post("/api/backup/save", json!({})).await.0, 403);
    assert_eq!(phone.get("/api/network").await.0, 403);
    assert_eq!(phone.post("/api/search/download", json!({})).await.0, 403);
    let folder = json!({ "folder": "C:/" });
    assert_eq!(phone.post("/api/card-folder/import", folder).await.0, 403);
    let cards = json!({ "card_folder": { "watch": false } });
    let changed = phone
        .call(Method::PATCH, "/api/settings", Some(cards))
        .await;
    assert_eq!(changed.0, 403);

    // Deleted, the account is gone with what it held, and its session with it.
    let (status, _) = server
        .call(Method::DELETE, &format!("/api/accounts/{ada}"), None)
        .await;
    assert_eq!(status, 204);
    assert_eq!(phone.get("/api/personas").await, (401, json!("sign in")));
    let (_, accounts) = server.get("/api/accounts").await;
    assert_eq!(accounts.as_array().unwrap().len(), 1);
    // This computer's account is not deleted.
    let (_, me) = server.get("/api/accounts").await;
    let me = me[0]["id"].as_i64().unwrap();
    let (status, _) = server
        .call(Method::DELETE, &format!("/api/accounts/{me}"), None)
        .await;
    assert_eq!(status, 404);
}

#[tokio::test]
async fn wrong_passwords_from_one_place_are_held_back() {
    let server = start().await;
    let ada = add(&server, "Ada", "tide pool").await;
    let bo = add(&server, "Bo", "harbour").await;
    let mut phone = phone(&server).await;
    // Tries sent at once are held back as tries one after the other are: five are checked.
    let base = phone.base.clone();
    let tries = (0..12).map(|_| {
        let base = base.clone();
        async move {
            let mut device = Device::at(&base);
            device.sign_in(ada, Some("guess")).await
        }
    });
    let mut answered = futures_util::future::join_all(tries).await;
    answered.sort();
    assert_eq!(answered, [[401; 5].as_slice(), &[429; 7]].concat());
    // The right one waits too, for a while.
    let (status, why) = phone
        .post(
            "/api/sign-in",
            json!({ "account": ada, "password": "tide pool" }),
        )
        .await;
    assert_eq!(status, 429, "{why}");
    assert!(
        why["error"]
            .as_str()
            .unwrap()
            .starts_with("Too many wrong passwords.")
    );
    // Another account is not held back by them.
    assert_eq!(phone.sign_in(bo, Some("harbour")).await, 204);
}

#[tokio::test]
async fn this_computers_account_signs_in_elsewhere_by_the_password_of_the_app() {
    let server = start().await;
    let (_, accounts) = server.get("/api/accounts").await;
    let me = accounts[0]["id"].as_i64().unwrap();
    let mut phone = phone(&server).await;
    // Without a password it signs in on this computer alone.
    assert_eq!(phone.sign_in(me, None).await, 400);
    let on = server
        .put("/api/password", json!({ "password": "harbour lights" }))
        .await;
    assert_eq!(on.0, 200, "{}", on.1);
    assert_eq!(
        phone.get("/api/sign-in").await.1["accounts"][0]["password"],
        true
    );
    assert_eq!(phone.sign_in(me, Some("harbour lights")).await, 204);
    assert_eq!(phone.get("/api/account").await.1["local"], true);
    // The password changed on this computer signs the other device out.
    let change = json!({ "current": "harbour lights", "password": "lantern" });
    assert_eq!(server.put("/api/password", change).await.0, 200);
    assert_eq!(phone.get("/api/account").await, (401, json!("sign in")));
}

#[tokio::test]
async fn a_password_reset_signs_the_account_out_and_an_account_changes_its_own() {
    let server = start().await;
    let ada = add(&server, "Ada", "tide pool").await;
    let mut phone = phone(&server).await;
    assert_eq!(phone.sign_in(ada, Some("tide pool")).await, 204);
    let mut socket = phone.listen().await.unwrap();
    let reset = json!({ "password": "new moon" });
    let path = format!("/api/accounts/{ada}/password");
    assert_eq!(server.put(&path, reset).await.0, 204);
    assert_eq!(phone.get("/api/account").await, (401, json!("sign in")));
    // Its socket hears nothing more of the account: it ends at the account's next event.
    assert_eq!(phone.sign_in(ada, Some("new moon")).await, 204);
    let renamed = json!({ "name": "Ada Vale" });
    assert_eq!(
        phone
            .call(Method::PUT, "/api/account", Some(renamed))
            .await
            .0,
        200
    );
    let ended = tokio::time::timeout(WAIT, futures_util::StreamExt::next(&mut socket)).await;
    assert!(
        matches!(ended, Ok(None | Some(Err(_)) | Some(Ok(Message::Close(_))))),
        "{ended:?}"
    );

    let own = json!({ "current": "new moon", "password": "low tide" });
    assert_eq!(
        phone.call(Method::PUT, "/api/password", Some(own)).await.0,
        200
    );
    // It keeps a password: one cannot be switched off.
    let off = json!({ "current": "low tide" });
    let (status, body) = phone.call(Method::PUT, "/api/password", Some(off)).await;
    assert_eq!((status, &body["code"]), (400, &json!("password_kept")));
    let wrong = json!({ "current": "new moon", "password": "x" });
    assert_eq!(
        phone
            .call(Method::PUT, "/api/password", Some(wrong))
            .await
            .0,
        401
    );
    assert_eq!(phone.get("/api/account").await.1["name"], "Ada Vale");
}

#[tokio::test]
async fn on_this_computer_an_account_is_switched_to_and_back() {
    let server = start().await;
    let mut here = Device::at(&format!("http://{}", server.addr));
    persona(&mut here, "Wanderer").await;
    let ada = add(&server, "Ada", "tide pool").await;
    let (_, accounts) = here.get("/api/accounts").await;
    let me = accounts[0]["id"].as_i64().unwrap();
    // This computer's account asks for no password here, while none is on.
    let lines: Vec<(bool, bool)> = accounts
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            (
                a["current"].as_bool().unwrap(),
                a["password"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(lines, [(true, false), (false, true)]);
    assert_eq!(here.sign_in(ada, Some("tide pool")).await, 204);
    assert_eq!(here.personas().await, Vec::<String>::new());
    assert_eq!(here.sign_in(me, None).await, 204);
    assert_eq!(here.personas().await, ["Wanderer"]);
    // Signed out, a page here is this computer's account's again.
    assert_eq!(here.sign_in(ada, Some("tide pool")).await, 204);
    let cookie = here.cookie.clone().unwrap();
    let (name, _) = cookie.split_once('=').unwrap();
    assert_eq!(here.post("/api/sign-out", json!({})).await.0, 204);
    assert_eq!(here.cookie, None);
    assert_eq!(here.personas().await, ["Wanderer"]);
    // Another server's cookie, which the browser sends to every port of the host, is none of this one's.
    here.cookie = Some("cardwave_0123456789abcdef=00".into());
    assert_eq!(here.personas().await, ["Wanderer"]);
    // A session of this server that ended is not this computer's account's: the page is to sign in.
    here.cookie = Some(format!("{name}=00"));
    assert_eq!(here.get("/api/personas").await, (401, json!("sign in")));
    assert_eq!(here.get("/api/sign-in").await.1["needed"], true);
}

#[tokio::test]
async fn only_this_computers_account_locks_cardwave() {
    let server = start().await;
    let ada = add(&server, "Ada", "tide pool").await;
    let on = json!({ "password": "harbour lights" });
    assert_eq!(server.put("/api/password", on).await.0, 200);
    let mut here = Device::at(&format!("http://{}", server.addr));
    assert_eq!(here.sign_in(ada, Some("tide pool")).await, 204);
    assert_eq!(here.post("/api/password/lock", json!({})).await.0, 403);
    assert_eq!(server.get("/api/lock").await.1["locked"], false);
}

#[tokio::test]
async fn a_restored_backup_signs_every_page_out() {
    let server = start().await;
    let ada = add(&server, "Ada", "tide pool").await;
    let mut phone = phone(&server).await;
    assert_eq!(phone.sign_in(ada, Some("tide pool")).await, 204);
    let mut socket = phone.listen().await.unwrap();
    let file = server.save_backup(Some("x")).await.bytes().await.unwrap();
    assert_eq!(server.restore(file, Some("x")).await.0, 204);
    // The page hears it, though its session ended, and starts anew.
    assert_eq!(event(&mut socket).await["type"], "restored");
    assert_eq!(phone.get("/api/account").await, (401, json!("sign in")));
    // The backup said the home network reaches the server, so it still does.
    assert_eq!(phone.sign_in(ada, Some("tide pool")).await, 204);
}

/// A step after the copy fails (here the password's file cannot be read): the
/// data is the backup's all the same, so every page is still signed out and told.
#[tokio::test]
async fn a_restore_failing_after_the_copy_signs_every_page_out_still() {
    let server = start().await;
    let ada = add(&server, "Ada", "tide pool").await;
    let mut phone = phone(&server).await;
    assert_eq!(phone.sign_in(ada, Some("tide pool")).await, 204);
    let mut socket = phone.listen().await.unwrap();
    let file = server.save_backup(Some("x")).await.bytes().await.unwrap();
    std::fs::create_dir(server.options().data_dir.join("password.json")).unwrap();
    assert_eq!(server.restore(file, Some("x")).await.0, 204);
    assert_eq!(event(&mut socket).await["type"], "restored");
    assert_eq!(phone.get("/api/account").await, (401, json!("sign in")));
}

#[tokio::test]
async fn the_home_network_reaches_the_server_until_it_is_switched_off() {
    let server = start().await;
    let ada = add(&server, "Ada", "tide pool").await;
    let mut phone = phone(&server).await;
    assert_eq!(phone.sign_in(ada, Some("tide pool")).await, 204);
    let mut socket = phone.listen().await.unwrap();
    // A server started again listens again, at an address of its own.
    let server = server.restart().await;
    let (_, network) = server.get("/api/network").await;
    assert_eq!(network["on"], true);
    // No Tailscale on the test machine: no address from anywhere.
    assert_eq!(network["anywhere"], Value::Null);
    let mut phone = Device {
        base: network["address"]
            .as_str()
            .unwrap()
            .trim_end_matches('/')
            .into(),
        cookie: phone.cookie,
    };
    assert_eq!(phone.get("/api/account").await.1["name"], "Ada");
    drop(socket);
    socket = phone.listen().await.unwrap();

    let (status, off) = server.put("/api/network", json!({ "on": false })).await;
    assert_eq!(
        (status, off),
        (
            200,
            json!({ "on": false, "address": null, "anywhere": null, "blocked": false })
        )
    );
    // The socket of the other device ends, and nothing answers there.
    let ended = tokio::time::timeout(WAIT, futures_util::StreamExt::next(&mut socket)).await;
    assert!(
        matches!(ended, Ok(None | Some(Err(_)) | Some(Ok(Message::Close(_))))),
        "{ended:?}"
    );
    let refused = common::server::client()
        .get(format!("{}/api/status", phone.base))
        .send()
        .await;
    assert!(refused.is_err());
}

/// A firewall that blocks until it is allowed, which its user may decline.
#[derive(Default)]
struct Wall {
    open: AtomicBool,
    declined: AtomicBool,
    asked: AtomicUsize,
}

impl Firewall for Wall {
    fn blocks(&self, doors: &[Door], _port: u16) -> bool {
        !doors.is_empty() && !self.open.load(Ordering::SeqCst)
    }

    fn allow(&self) -> anyhow::Result<bool> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        let allowed = !self.declined.load(Ordering::SeqCst);
        self.open.store(allowed, Ordering::SeqCst);
        Ok(allowed)
    }
}

#[tokio::test]
async fn a_firewall_that_blocks_is_told_and_opened_with_the_users_permission() {
    let wall = Arc::new(Wall::default());
    let server = start_behind(wall.clone()).await;
    let (_, off) = server.get("/api/network").await;
    assert_eq!(off["blocked"], false);
    let (_, on) = server.put("/api/network", json!({ "on": true })).await;
    assert_eq!(on["blocked"], true);

    wall.declined.store(true, Ordering::SeqCst);
    let (status, declined) = server.post("/api/network/firewall", Value::Null).await;
    assert_eq!(status, 400);
    assert_eq!(declined["code"], "firewall_declined");
    assert_eq!(server.get("/api/network").await.1["blocked"], true);

    wall.declined.store(false, Ordering::SeqCst);
    let (status, allowed) = server.post("/api/network/firewall", Value::Null).await;
    assert_eq!((status, &allowed["blocked"]), (200, &json!(false)));
    assert_eq!(allowed["address"], on["address"]);
    // Nothing is asked where nothing is blocked.
    let (status, _) = server.post("/api/network/firewall", Value::Null).await;
    assert_eq!((status, wall.asked.load(Ordering::SeqCst)), (200, 2));
}

#[tokio::test]
async fn another_device_or_account_is_not_told_of_the_firewall_nor_opens_it() {
    let wall = Arc::new(Wall::default());
    let server = start_behind(wall.clone()).await;
    let ada = add(&server, "Ada", "tide pool").await;
    let mut phone = phone(&server).await;
    assert_eq!(phone.sign_in(ada, Some("tide pool")).await, 204);
    assert_eq!(phone.get("/api/network").await.0, 403);
    assert_eq!(
        phone.post("/api/network/firewall", Value::Null).await.0,
        403
    );
    let mut here = Device::at(&format!("http://{}", server.addr));
    assert_eq!(here.sign_in(ada, Some("tide pool")).await, 204);
    assert_eq!(here.post("/api/network/firewall", Value::Null).await.0, 403);

    // This computer's own account, signed in to on the phone.
    let password = json!({ "password": "sand dune" });
    assert_eq!(server.put("/api/password", password).await.0, 200);
    let local = server.get("/api/sign-in").await.1["accounts"][0]["id"].clone();
    let id = local.as_i64().unwrap();
    assert_eq!(phone.sign_in(id, Some("sand dune")).await, 204);
    let (status, told) = phone.get("/api/network").await;
    assert_eq!((status, &told["blocked"]), (200, &json!(false)));
    let (status, refused) = phone.post("/api/network/firewall", Value::Null).await;
    assert_eq!((status, &refused["code"]), (403, &json!("owner_only")));
    assert_eq!(wall.asked.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn an_account_has_a_picture_of_its_own() {
    let server = start().await;
    let mut socket = server.listen().await;
    let sent = common::server::client()
        .put(format!("http://{}/api/account/picture", server.addr))
        .body(common::picture())
        .send()
        .await
        .unwrap();
    assert_eq!(sent.status(), 200);
    let account: Value = sent.json().await.unwrap();
    let address = account["picture"].as_str().unwrap();
    assert!(address.starts_with("/api/account/picture?at="), "{address}");
    assert_eq!(event(&mut socket).await["picture"], address);
    let (headers, picture) = server.download(address).await;
    assert_eq!(headers["content-type"], "image/png");
    let made = image::load_from_memory(&picture).unwrap();
    assert_eq!((made.width(), made.height()), (128, 128));
    // A file that is no picture is refused.
    let refused = common::server::client()
        .put(format!("http://{}/api/account/picture", server.addr))
        .body("no picture")
        .send()
        .await
        .unwrap();
    assert_eq!(refused.status(), 400);
    // Nor is one wider than the decoder is let read.
    let mut wide = std::io::Cursor::new(Vec::new());
    image::RgbaImage::new(5000, 1)
        .write_to(&mut wide, image::ImageFormat::Png)
        .unwrap();
    let refused = common::server::client()
        .put(format!("http://{}/api/account/picture", server.addr))
        .body(wide.into_inner())
        .send()
        .await
        .unwrap();
    assert_eq!(refused.status(), 400);

    let (status, removed) = server
        .call(Method::DELETE, "/api/account/picture", None)
        .await;
    assert_eq!((status, &removed["picture"]), (200, &Value::Null));
    assert_eq!(server.get("/api/account/picture").await.0, 404);
}

/// An account is not deleted while a piece of its work is under way: the character generator's card would
/// go into an account that is gone. Its chat model answers once the test lets it.
#[tokio::test]
async fn an_account_is_not_deleted_while_its_work_is_under_way() {
    let card =
        r#"{"greeting": "*{{char}} smirks.*", "examples": [{"user": "Hi.", "char": "Hm."}]}"#;
    let words = json!({ "choices": [{ "message": { "content": card } }] });
    let api = Api::start(held(says(200, JSON, &words.to_string()))).await;
    let server = start().await;
    let ada = add(&server, "Ada", "tide pool").await;
    let mut phone = phone(&server).await;
    assert_eq!(phone.sign_in(ada, Some("tide pool")).await, 204);
    let provider = json!({ "base_url": api.url, "model": "big-1", "worker_model": "small-1" });
    let set = phone
        .call(Method::PUT, "/api/provider", Some(provider))
        .await;
    assert_eq!(set.0, 200, "{}", set.1);
    let picks = common::generator_picks("Mara");
    let making = tokio::spawn(async move { phone.post("/api/generator", picks).await.0 });
    api.until_asked(1).await;

    let (status, said) = server
        .call(Method::DELETE, &format!("/api/accounts/{ada}"), None)
        .await;
    assert_eq!(
        (status, said["code"].as_str()),
        (400, Some("account_busy")),
        "{said}"
    );
    api.release();
    assert_eq!(making.await.unwrap(), 201);
}

/// An account is not deleted while one of its chats is being titled: the title would go into a chat that
/// is gone. The chat says `SLOW_TITLE`, so its title takes seconds.
#[tokio::test]
async fn an_account_is_not_deleted_while_its_chat_is_titled() {
    let model = Model::start(vec![(200, stream(&[text_piece("Hello.")]))]).await;
    let server = start().await;
    let ada = add(&server, "Ada", "tide pool").await;
    let mut phone = phone(&server).await;
    assert_eq!(phone.sign_in(ada, Some("tide pool")).await, 204);
    let provider = json!({ "base_url": model.url, "model": "test-model", "api_key": "sk-test" });
    let set = phone
        .call(Method::PUT, "/api/provider", Some(provider))
        .await;
    assert_eq!(set.0, 200, "{}", set.1);
    let (_, view) = phone.post("/api/chats", json!({ "characters": [] })).await;
    let chat = format!("/api/chats/{}", view["chat"]["id"]);
    let mut socket = phone.listen().await.unwrap();
    let asked = json!({ "content": format!("Plan a trip. {SLOW_TITLE}") });
    assert_eq!(phone.post(&format!("{chat}/messages"), asked).await.0, 201);
    assert_eq!(
        phone.post(&format!("{chat}/generate"), json!({})).await.0,
        202
    );
    while next_event(&mut socket).await["type"] != "reply_ended" {}

    let (status, said) = server
        .call(Method::DELETE, &format!("/api/accounts/{ada}"), None)
        .await;
    assert_eq!(
        (status, said["code"].as_str()),
        (400, Some("account_busy")),
        "{said}"
    );
}
