//! What the user types for a provider, as it is kept and sent: a name
//! ([`name_of`]), an address ([`address`]; This computer's by `address_at`),
//! a key, a model's ID, and whom a form asks before anything is stored
//! ([`whom`]). Traps: a stored key goes only to the address it was stored
//! with (`whom`); a host is read only by `host`/`host_and_port`.

use anyhow::ensure;
use cw_core::{Code, Fail};
use cw_platform::http::Url;

use crate::{get, kinds, local};

/// The most characters a name the user gives may have: a provider's, and a
/// preset's.
pub const NAME_LIMIT: usize = 60;

/// A name the user gives as it is kept: `typed` without the space around it.
/// `whose` begins the refusal of one that is too long ("a provider's").
pub fn name_of(typed: &str, whose: &str) -> anyhow::Result<String> {
    let name = typed.trim();
    ensure!(
        name.chars().count() <= NAME_LIMIT,
        Fail::said(
            Code::TooLong,
            format!("{whose} name has at most {NAME_LIMIT} characters")
        )
        .with("what", "provider_name")
        .with("name_limit", NAME_LIMIT)
    );
    ensure!(
        !name.chars().any(char::is_control),
        Fail::said(
            Code::NotReadable,
            "the name holds characters a name cannot have"
        )
        .with("what", "name_characters")
    );
    Ok(name.to_string())
}

/// A provider's name as it is kept, where one is given.
pub(crate) fn called(typed: Option<String>) -> anyhow::Result<Option<String>> {
    typed
        .map(|typed| name_of(&typed, "a provider's"))
        .transpose()
}

/// The address of an API as it is kept and asked: `typed` without the space
/// around it and the slash at its end.
pub fn address(typed: &str) -> anyhow::Result<String> {
    let base_url = typed.trim().trim_end_matches('/').to_string();
    // The path of the API is added to the address as it is, and the address is
    // shown again, so it holds neither a query nor a name and password.
    let plain = Url::parse(&base_url).is_ok_and(|url| {
        let web = matches!(url.scheme(), "http" | "https") && url.has_host();
        web && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
    });
    ensure!(
        plain,
        Fail::said(
            Code::NotReadable,
            "the address must be a plain web address such as https://api.openai.com/v1"
        )
        .with("what", "provider_address")
    );
    ensure!(
        !local::at(&base_url),
        Fail::said(
            Code::NotPossible,
            "This computer's models are found by their folder, in Settings › Providers"
        )
        .with("what", "local_address")
    );
    Ok(base_url)
}

/// The host of the address `base_url` in lower case, with its port where it
/// names one; none where it is no address. Every reading of an address's host
/// in this crate goes through it.
pub(crate) fn host(base_url: &str) -> Option<(String, Option<u16>)> {
    let url = Url::parse(base_url.trim()).ok()?;
    Some((url.host_str()?.to_lowercase(), url.port()))
}

/// [`host`] in words: `host:port` where it names a port.
pub(crate) fn host_and_port(base_url: &str) -> Option<String> {
    host(base_url).map(|(host, port)| match port {
        Some(port) => format!("{host}:{port}"),
        None => host,
    })
}

/// [`address`], or This computer's where the account has it, its folder set
/// (Settings › Providers, first run's "Use a server on this computer"): first
/// run lists, tests, picks and stores its models as any provider's.
pub(crate) fn address_at(
    db: &dyn kinds::Storage,
    user: i64,
    typed: &str,
) -> anyhow::Result<String> {
    let base_url = typed.trim().trim_end_matches('/');
    let entries = || kinds::Storage::entries(db, user);
    if local::at(base_url) && entries()?.iter().any(|entry| entry.base_url == base_url) {
        return Ok(base_url.to_string());
    }
    address(typed)
}

/// A key as it is kept and sent: `typed` without the space around it.
pub fn key(typed: Option<String>) -> anyhow::Result<Option<String>> {
    // A pasted key often comes with spaces or a line end around it.
    let key = typed.map(|key| key.trim().to_string());
    ensure!(
        key.iter()
            .flat_map(|key| key.chars())
            .all(|c| c.is_ascii_graphic()),
        Fail::said(
            Code::NotReadable,
            "the key holds characters a key cannot have"
        )
        .with("what", "key_characters")
    );
    Ok(key)
}

/// A model's ID as it is kept and sent: `typed` without the space around it.
pub(crate) fn model(typed: &str) -> anyhow::Result<String> {
    let model = typed.trim().to_string();
    ensure!(
        !model.is_empty(),
        Fail::said(Code::Needed, "the model must be named").with("what", "model_name")
    );
    Ok(model)
}

/// Whom a form asks before anything is stored: the address in it as it would
/// be stored, and the key that goes there, empty for none. That is the key
/// `typed`; left out, the stored key if the address is the one it was stored
/// with, and none otherwise.
pub fn whom(
    db: &dyn kinds::Storage,
    user: i64,
    base_url: &str,
    typed: Option<String>,
) -> anyhow::Result<(String, String)> {
    let base_url = address_at(db, user, base_url)?;
    let key = match key(typed)? {
        Some(typed) => typed,
        // A stored key goes only to the address it was stored with: the chat
        // model's provider's, else the first of the account's there.
        None => match get(db, user)?.filter(|stored| stored.base_url == base_url) {
            Some(stored) => stored.api_key,
            None => kinds::Storage::entries(db, user)?
                .into_iter()
                .find(|entry| entry.base_url == base_url)
                .map(|entry| entry.api_key)
                .unwrap_or_default(),
        },
    };
    Ok((base_url, key))
}

#[cfg(test)]
mod tests {
    use super::{host, host_and_port};

    /// An address's host is read one way: lower case, its port kept apart.
    #[test]
    fn an_address_is_read_as_its_host_and_port() {
        let typed = " HTTP://LocalHost:11434/v1 ";
        assert_eq!(host(typed), Some(("localhost".into(), Some(11434))));
        assert_eq!(host_and_port(typed).as_deref(), Some("localhost:11434"));
        assert_eq!(
            host_and_port("https://api.openai.com/v1").as_deref(),
            Some("api.openai.com")
        );
        assert_eq!(host("not an address"), None);
    }
}
