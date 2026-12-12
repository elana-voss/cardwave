//! A reply's tools (`api::generate`): what the user's settings, the chat's Code mode and
//! the speaker's personality offer (`toolbox`), counted into the prompt for the first round
//! (`chat_tools`), and whether the chat's side panel tells of them (`offers_tools`).
//! Cardwave's own tools are offered only in a chat without a character or in a personal mode.

use cw_chat::assistant;
use cw_chat::images;
use cw_coding::tools::Toolbox;
use cw_library::settings;
use cw_provider as provider;
use cw_provider::kinds::{self, Kind};
use cw_store::Db;

use crate::api::{Api, Caller};

/// The toolbox of a reply in the chat `(user, chat_id)`, its notes and its definitions
/// as the first round offers them (`rounds`), counted in the prompt; none where the
/// toolbox offers no tool.
pub(super) fn chat_tools(
    db: &Db,
    (user, chat_id): (i64, i64),
    owner_code: (bool, bool),
    (card_id, character_id, mode): (Option<i64>, &str, Option<&str>),
    (api, caller, toolless): (Api, Caller, bool),
) -> anyhow::Result<(Option<Toolbox>, String, Option<String>)> {
    let (personal, app) = speaker_tools(db, card_id, character_id, mode)?;
    let api = app.then_some((api, caller));
    let toolbox = toolbox(db, user, owner_code, personal.as_deref(), api)?
        .map(|toolbox| toolbox.in_chat(chat_id));
    let (notes, definitions) = match &toolbox {
        Some(toolbox) if !toolless => {
            let tools = toolbox.definitions();
            let counted = (!tools.is_empty()).then(|| provider::Tool::counted(&tools));
            (toolbox.notes().join("\n\n"), counted)
        }
        _ => (String::new(), None),
    };
    Ok((toolbox, notes, definitions))
}

/// How the tools go by who replies, the character `character` of the card
/// `card_id` (none in a chat without a character) in `mode`: in a personal
/// mode the tools its personality keeps from it, and whether Cardwave's own
/// are offered (in a chat without a character, and in a personal mode).
fn speaker_tools(
    db: &Db,
    card_id: Option<i64>,
    character: &str,
    mode: Option<&str>,
) -> anyhow::Result<(Option<Vec<assistant::Tool>>, bool)> {
    let personal = match card_id.filter(|_| assistant::is_personal(mode)) {
        Some(card_id) => Some(assistant::kept(db, card_id, character)?.0),
        None => None,
    };
    let app = card_id.is_none() || personal.is_some();
    Ok((personal, app))
}

/// Whether a reply of that speaker (`speaker_tools`) is offered any tool
/// besides Code mode's `make_tool` and the chat tools, by the rule of `toolbox`: what the chat's
/// side panel tells of Reply length (`ChatView::tools`).
pub(crate) fn offers_tools(
    db: &Db,
    user: i64,
    owner: bool,
    card_id: Option<i64>,
    character: &str,
    mode: Option<&str>,
) -> anyhow::Result<bool> {
    let (personal, app) = speaker_tools(db, card_id, character, mode)?;
    let toolbox = tools_of(db, user, (owner, false), personal.as_deref(), app)?;
    Ok(toolbox.cuts(&toolbox.definitions()))
}

/// The tools the user's settings offer a reply, with `make_tool` where the
/// chat's Code mode is on (`code`); of a character in a personal mode
/// (`personal`, the tools it may not use), only those its personality lets it
/// use, with coding tasks; Cardwave's own (`tools::app`) only with `api`, the
/// API they ask and as whom.
pub(crate) fn toolbox(
    db: &Db,
    user: i64,
    (owner, code): (bool, bool),
    personal: Option<&[assistant::Tool]>,
    api: Option<(Api, Caller)>,
) -> anyhow::Result<Option<Toolbox>> {
    let toolbox = tools_of(db, user, (owner, code), personal, api.is_some())?
        .with_app(api.map(|(api, caller)| crate::api::app_tools::ask_app(api, caller)));
    Ok(toolbox.offers().then_some(toolbox))
}

/// The toolbox of `toolbox` before its API, Cardwave's own tools with `app`.
fn tools_of(
    db: &Db,
    user: i64,
    (owner, code): (bool, bool),
    personal: Option<&[assistant::Tool]>,
    app: bool,
) -> anyhow::Result<Toolbox> {
    let mut tools = settings::get(db, user)?.tools;
    tools.app &= app;
    let coding = personal.is_some_and(|off| assistant::restrict(&mut tools, off));
    let image = match tools.pictures && kinds::picked(db, user, Kind::Images)?.is_some() {
        true => Some(images::whom(db, user)?),
        false => None,
    };
    Ok(Toolbox::of(
        tools,
        (owner, code),
        image,
        user,
        (coding, crate::api::app_tools::tool_routes()),
    )
    .with_written(cw_coding::tools::written::list(db, user)?))
}
