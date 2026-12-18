//! The server's tests in one program, `cargo test --test server <filter>`:
//! each file of this folder a module, a test's name its path in it
//! (`languages::…`); what they share is `../common`. The program's threads
//! share its one process, so a test that sets what is the process's own has a
//! program of its own in `server/tests`: `logs.rs` and
//! `describing_pictures.rs` (the log subscriber and panic hook),
//! `coding_stop.rs` and `provider_proxy.rs` (the proxy variables),
//! `anthropic/`, `provider_check.rs`, `presets.rs` and `provider_list.rs` (a
//! provider's host answered by the test's stand-in, `cw_provider::stand_in`),
//! `app_name.rs` (`cw_provider::app_name::stand_in`) and `local_models.rs`
//! (the local runner's setup, `cw_provider::local::set_up`, which every server
//! start sets).
// The SillyTavern sample card is one large `json!`.
#![recursion_limit = "256"]

#[path = "../common/mod.rs"]
mod common;

mod accounts;
mod api;
mod app_language;
mod app_tools;
mod assistant;
mod attachments;
mod backup;
mod by_need;
mod card_folder;
mod card_pictures;
mod ccv4;
mod chat_activity;
mod chat_characters;
mod chat_export;
mod chat_list;
mod chat_reply;
mod chat_tools;
mod chat_turn;
mod chat_turn_order;
mod coding;
mod coding_roles;
mod comfy;
mod companion;
mod describe;
mod describe_again;
mod dictation;
mod edit;
mod edit_more;
mod export;
mod expressions;
mod faces;
mod fair_copy;
mod figures;
mod find;
mod fit_models;
mod generate;
mod generate_ending;
mod generate_lore;
mod generator;
mod history;
mod html_import;
mod images;
mod interview;
mod languages;
mod library;
mod lorebook_edit;
mod lorebook_edit_more;
mod lorebook_own;
mod lorebooks;
mod lorebooks_cards;
mod lorebooks_reach;
mod mcp;
mod memory;
mod memory_kept;
mod memory_read;
mod memory_shared;
mod messages;
mod new_card;
mod nodes_director;
mod nodes_part;
mod nodes_reply;
mod password;
mod personas;
mod picks;
mod pictures_sent;
mod plain_chat;
mod posters;
mod pretend;
mod prompt_entries;
mod prompt_preset_reads;
mod prompt_presets;
mod provider_models;
mod providers;
mod quote;
mod rewrite;
mod role_order;
mod roles;
#[cfg(target_os = "linux")]
mod sandbox_linux;
mod search;
mod sillytavern;
mod sillytavern_export;
mod sillytavern_sample;
mod storage;
mod storage_lore;
mod storage_replies;
mod thumbnails;
mod tools;
mod trash;
mod unsaved;
mod voice;
mod voices;
mod written_tools;
