//! The app's updates, by Tauri's updater: `update_check` asks the feed
//! (`plugins.updater.endpoints` in tauri.conf.json, the `latest.json` the
//! installer's build on GitHub attaches to each release) for a newer version
//! and keeps it; `update_install` downloads that one, installs it and starts
//! the app anew. Only an installer signed with the project's key (its public
//! half is `plugins.updater.pubkey`) and by its ML-DSA-87 key (`update_key.txt`, checked by `second_signature`
//! over the same downloaded bytes, made for this version, platform entry and floor) is installed: the updater
//! refuses any other. When and whether to check is the page's (web/src/settings/update.ts).
//! The feed's `floor` (tools/release_feed.py) is the oldest version whose data
//! the newer one reads; a version below it is told `breaks`, which the page
//! warns of before it installs.
//!
//! Trap: on Windows the installer ends the app itself as it starts, so
//! `restart` is reached only where it does not.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_updater::{Update, UpdaterExt};

/// The newer version the last check found, which "Update and restart" installs.
#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

/// What a check found: this version, and the newer one with its notes where
/// there is one, the oldest version whose data it reads (its feed's `floor`),
/// and whether it cannot read this version's (`breaks`).
#[derive(Serialize)]
pub struct Checked {
    current: String,
    latest: Option<String>,
    notes: Option<String>,
    floor: Option<String>,
    breaks: bool,
}

/// A version's numbers, `major.minor.patch`, a pre-release or build tag after them left out (`0.5.0-rc1` is
/// 0.5.0: it reads the data its release reads); None for any other text.
fn numbers(version: &str) -> Option<(u64, u64, u64)> {
    let core = version.trim().trim_start_matches('v');
    let core = core.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let mut next = || parts.next()?.parse::<u64>().ok();
    let found = (next()?, next()?, next()?);
    parts.next().is_none().then_some(found)
}

/// Whether a release whose feed names `floor` cannot read the data `current` wrote: `current` is below the
/// floor. A floor that is not a version is taken as one it cannot read, so the user is warned rather than not.
fn breaks(floor: Option<&str>, current: &str) -> bool {
    let Some(floor) = floor else { return false };
    match (numbers(floor), numbers(current)) {
        (Some(floor), Some(current)) => current < floor,
        _ => true,
    }
}

/// The feed's `floor` from its whole text; one that is there but no text is kept as its JSON, so `breaks` warns.
fn floor_of(feed: &serde_json::Value) -> Option<String> {
    let floor = feed.get("floor")?;
    Some(
        floor
            .as_str()
            .map_or_else(|| floor.to_string(), str::to_owned),
    )
}

/// The feed's floor (`floor_of`) and whether it `breaks` the data `current` wrote.
fn floor_and_breaks(feed: &serde_json::Value, current: &str) -> (Option<String>, bool) {
    let floor = floor_of(feed);
    let breaking = breaks(floor.as_deref(), current);
    (floor, breaking)
}

/// The public half of the release's ML-DSA-87 key (base64, raw), whose private half signs each installer beside
/// minisign (tools/updater_sign.sh); the second signature `update_install` checks.
const PUBLIC_KEY: &str = include_str!("update_key.txt");

/// What `update_install` answers when an installer's ML-DSA-87 signature is missing or not the release key's over
/// the bytes downloaded: nothing installs.
const UNSIGNED: &str = "the update's ML-DSA-87 signature is missing or wrong";

/// Whether `bytes`, the installer the updater downloaded as `version` for the feed's entry whose minisign
/// signature is `minisign`, carry `public`'s ML-DSA-87 signature, the entry's `signature_mldsa87`
/// (tools/release_feed.py), made for this version, the entry's platform and the feed's `floor`
/// (`cw_key::sign::message`). The entry is the one whose minisign signature that is: the one the updater chose.
/// A feed with none or more than one such entry, or an entry without the second signature, installs nothing.
fn second_signature(
    feed: &serde_json::Value,
    version: &str,
    minisign: &str,
    bytes: &[u8],
    public: &str,
) -> Result<(), String> {
    let mut chosen = feed
        .get("platforms")
        .and_then(serde_json::Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(_, entry)| {
            entry.get("signature").and_then(serde_json::Value::as_str) == Some(minisign)
        });
    let signed = match (chosen.next(), chosen.next()) {
        (Some((platform, entry)), None) => entry
            .get("signature_mldsa87")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|signature| {
                let floor = floor_of(feed).unwrap_or_default();
                let message = cw_key::sign::message(version, platform, &floor, bytes);
                cw_key::sign::verify(public, &message, signature)
            }),
        _ => false,
    };
    if signed {
        Ok(())
    } else {
        Err(UNSIGNED.to_owned())
    }
}

/// What `update_install` answers when the version it holds is not the one the page showed, or breaks the
/// user's data unconfirmed: the page tells the user to check again.
const CHANGED: &str = "update_changed";

/// Whether the `pending` version may install: the page showed that very one (`shown`), and one that breaks the
/// user's data (`breaking`) was asked a second time (`confirmed`). Guards a notice or window left from an
/// earlier check, after a later one found another version.
fn may_install(pending: &str, breaking: bool, shown: &str, confirmed: bool) -> Result<(), String> {
    if pending != shown || (breaking && !confirmed) {
        return Err(CHANGED.to_owned());
    }
    Ok(())
}

/// Writes to the log which of the feed's entries this app's updates come from
/// (`<os>-<arch>-<bundle>`: the AppImage and the .deb each have their own), which
/// the Linux installer test looks up in a feed of its own. The bundle is what
/// the bundler wrote into the program, as the updater reads it; a program not
/// bundled (a debug build) has none and asks for `<os>-<arch>` alone.
pub fn log_entry() {
    let target = tauri_plugin_updater::target().unwrap_or_default();
    let entry = match tauri::utils::platform::bundle_type() {
        Some(bundle) => format!("{target}-{bundle}"),
        None => target,
    };
    tracing::info!("updates from the feed's entry {entry}");
}

/// Asks the feed for a newer version than this one.
#[tauri::command]
pub async fn update_check(app: AppHandle, pending: State<'_, Pending>) -> Result<Checked, String> {
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| {
            tracing::warn!("the update check failed: {e}");
            e.to_string()
        })?;
    let current = app.package_info().version.to_string();
    let (floor, breaking) = update.as_ref().map_or((None, false), |update| {
        floor_and_breaks(&update.raw_json, &current)
    });
    let found = Checked {
        breaks: breaking,
        current,
        latest: update.as_ref().map(|update| update.version.clone()),
        notes: update
            .as_ref()
            .and_then(|update| update.body.clone())
            .filter(|notes| !notes.trim().is_empty()),
        floor,
    };
    *pending.0.lock().map_err(|e| e.to_string())? = update;
    Ok(found)
}

/// Downloads the version the last check found, installs it and starts the app anew.
/// The version stays kept, so "Update and restart" can be pressed again after a failure. Only `version`, the one
/// the page showed, installs, and one that breaks the user's data only `confirmed` (`may_install`).
#[tauri::command]
pub async fn update_install(
    app: AppHandle,
    pending: State<'_, Pending>,
    version: String,
    confirmed: bool,
) -> Result<(), String> {
    let update = pending.0.lock().map_err(|e| e.to_string())?.clone();
    let Some(update) = update else {
        return Err("no newer version was found".into());
    };
    let current = app.package_info().version.to_string();
    let (_, breaking) = floor_and_breaks(&update.raw_json, &current);
    may_install(&update.version, breaking, &version, confirmed)?;
    // `download` checks minisign's signature over the bytes before it answers them; ML-DSA-87's is checked over
    // those very bytes, which `install` then runs.
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    second_signature(
        &update.raw_json,
        &update.version,
        &update.signature,
        &bytes,
        PUBLIC_KEY,
    )?;
    update.install(bytes).map_err(|e| e.to_string())?;
    app.restart()
}

#[cfg(test)]
mod tests {
    use super::{
        CHANGED, UNSIGNED, breaks, floor_and_breaks, floor_of, may_install, second_signature,
    };
    use serde_json::json;

    #[test]
    fn the_app_holds_a_whole_public_key() {
        assert_eq!(
            super::PUBLIC_KEY.trim().len(),
            3456,
            "2,592 bytes in base64"
        );
    }

    /// The feed tools/release_feed.py writes (tools/release_feed_test.py holds it to this shape), with `set`'s
    /// fields, each one it must have, made the values given.
    fn feed(set: &[(&str, serde_json::Value)]) -> serde_json::Value {
        let mut feed: serde_json::Value =
            serde_json::from_str(include_str!("../tests/latest.json")).unwrap();
        for (field, value) in set {
            *feed
                .pointer_mut(field)
                .unwrap_or_else(|| panic!("the feed has no {field}")) = value.clone();
        }
        feed
    }

    /// The feed's version and floor, which the release's ML-DSA-87 signatures are made for.
    fn release() -> (String, String) {
        let feed = feed(&[]);
        let field = |name: &str| {
            feed.pointer(name)
                .and_then(|v| v.as_str())
                .unwrap()
                .to_owned()
        };
        (field("/version"), field("/floor"))
    }

    const WINDOWS: &str = "/platforms/windows-x86_64/signature_mldsa87";

    #[test]
    fn only_an_installer_signed_by_the_key_over_its_downloaded_bytes_installs() {
        let (version, floor) = release();
        let (private, public) = cw_key::sign::generate().unwrap();
        let (foreign, _) = cw_key::sign::generate().unwrap();
        let signed = |private: &str| {
            let message = cw_key::sign::message(&version, "windows-x86_64", &floor, b"installer");
            cw_key::sign::sign(private, &message).unwrap()
        };
        let good = signed(&private);
        let with = |second: serde_json::Value| {
            feed(&[
                (WINDOWS, second),
                ("/platforms/linux-x86_64-deb/signature_mldsa87", json!(good)),
            ])
        };
        let check = |feed: &serde_json::Value, minisign: &str, bytes: &[u8]| {
            second_signature(feed, &version, minisign, bytes, &public)
        };
        let refused = Err(UNSIGNED.to_owned());
        assert_eq!(check(&with(json!(good)), "minisign", b"installer"), Ok(()));
        assert_eq!(
            check(&with(json!(null)), "minisign", b"installer"),
            refused,
            "missing"
        );
        assert_eq!(
            check(&with(json!("AAAA")), "minisign", b"installer"),
            refused,
            "bad"
        );
        let other = signed(&foreign);
        assert_eq!(
            check(&with(json!(other)), "minisign", b"installer"),
            refused,
            "foreign"
        );
        assert_eq!(
            check(&with(json!(good)), "minisign", b"installeR"),
            refused,
            "other bytes"
        );
        assert_eq!(
            check(&with(json!(good)), "unknown", b"installer"),
            refused,
            "no entry"
        );
        assert_eq!(
            check(&json!({}), "minisign", b"installer"),
            refused,
            "no platforms"
        );
    }

    #[test]
    fn an_installer_signed_for_another_version_platform_or_floor_installs_nothing() {
        let (version, floor) = release();
        let (private, public) = cw_key::sign::generate().unwrap();
        let signed = |version: &str, platform: &str, floor: &str| {
            let message = cw_key::sign::message(version, platform, floor, b"installer");
            json!(cw_key::sign::sign(&private, &message).unwrap())
        };
        let check = |set: &[(&str, serde_json::Value)]| {
            second_signature(&feed(set), &version, "minisign", b"installer", &public)
        };
        let refused = Err(UNSIGNED.to_owned());
        let right = signed(&version, "windows-x86_64", &floor);
        assert_eq!(
            check(&[(WINDOWS, right.clone())]),
            Ok(()),
            "made for this release"
        );
        let older = signed("0.0.1", "windows-x86_64", &floor);
        assert_eq!(check(&[(WINDOWS, older)]), refused, "another version");
        let linux = signed(&version, "linux-x86_64-deb", &floor);
        assert_eq!(
            check(&[(WINDOWS, linux.clone())]),
            refused,
            "another platform"
        );
        assert_eq!(
            check(&[(WINDOWS, right.clone()), ("/floor", json!("0.0.1"))]),
            refused,
            "another floor"
        );
        let twice = [
            (WINDOWS, right),
            ("/platforms/linux-x86_64-deb/signature", json!("minisign")),
            ("/platforms/linux-x86_64-deb/signature_mldsa87", linux),
        ];
        assert_eq!(
            check(&twice),
            refused,
            "the minisign signature under two entries"
        );
    }

    #[test]
    fn a_floor_that_is_no_text_is_kept_so_it_warns() {
        assert_eq!(floor_of(&json!({ "version": "0.6.0" })), None);
        let (_, floor) = release();
        assert_eq!(floor_and_breaks(&feed(&[]), &floor), (Some(floor), false));
        assert!(floor_and_breaks(&json!({ "floor": 5 }), "0.4.2").1);
        assert!(floor_and_breaks(&json!({ "floor": null }), "0.4.2").1);
    }

    #[test]
    fn only_the_version_shown_installs_and_a_breaking_one_only_when_confirmed() {
        assert_eq!(may_install("0.5.0", false, "0.5.0", false), Ok(()));
        assert_eq!(may_install("0.6.0", true, "0.6.0", true), Ok(()));
        assert_eq!(
            may_install("0.6.0", true, "0.5.0", false),
            Err(CHANGED.to_owned()),
            "a stale button"
        );
        assert_eq!(
            may_install("0.6.0", true, "0.6.0", false),
            Err(CHANGED.to_owned()),
            "unconfirmed"
        );
    }

    #[test]
    fn a_version_below_the_floor_is_told_the_update_breaks_its_data() {
        assert!(!breaks(None, "0.4.2"), "a feed without a floor");
        assert!(!breaks(Some("0.4.2"), "0.4.2"), "the floor itself");
        assert!(
            !breaks(Some("0.4.2"), "0.10.0"),
            "above the floor, by number not text"
        );
        assert!(breaks(Some("0.5.0"), "0.4.2"), "below the floor");
        assert!(
            breaks(Some("not a version"), "0.4.2"),
            "a floor that is no version"
        );
    }

    #[test]
    fn a_pre_release_is_measured_by_its_numbers() {
        assert!(
            !breaks(Some("0.5.0"), "0.5.0-rc1"),
            "a pre-release of the floor"
        );
        assert!(
            !breaks(Some("0.5.0"), "0.6.0-beta.2+build.7"),
            "above the floor"
        );
        assert!(breaks(Some("0.5.0"), "0.4.2-rc1"), "below the floor");
    }
}
