//! The schema's second part of steps: from the chats' memories up to the
//! providers' entries. Released; never changed.

pub(super) const STEPS: &[&str] = &[
    // A chat's memories (see `memory`): each saved from one message, whose
    // branch it holds on; who of the chat's characters were there and who
    // know it, as JSON lists of `chat_characters` IDs; whether the user
    // deleted it (kept for the Undo until the server starts again).
    // `memory_replaced` says which memory took another's place, which holds
    // on the branches of the one that took it. `memory_reads` are the messages
    // a memory pass has read up to. `text_vectors` keeps a text's vectors by
    // the search model, by a hash of the model's name and the text, and when
    // they were last used; they can be made again.
    "create table memories (
        id integer primary key,
        chat_id integer not null references chats (id) on delete cascade,
        message_id integer not null references messages (id) on delete cascade,
        kind text not null check (kind in ('fact', 'event')),
        text text not null,
        scene text not null default '',
        present text not null default '[]',
        knows text not null default '[]',
        deleted integer not null default 0 check (deleted in (0, 1)),
        created_at integer not null
     ) strict;
     create index memories_by_chat on memories (chat_id);
     create index memories_by_message on memories (message_id);
     create table memory_replaced (
        memory_id integer not null references memories (id) on delete cascade,
        by_id integer not null references memories (id) on delete cascade,
        primary key (memory_id, by_id)
     ) strict;
     create table memory_reads (
        message_id integer primary key references messages (id) on delete cascade
     ) strict;
     create table text_vectors (
        hash blob primary key,
        embedding blob not null,
        used_at integer not null
     ) strict;",
    // Documents (see `documents`), each of a chat or of a card, kept as their
    // text; `model` is the search model that read it into `document_pieces`,
    // none until then; `deleted` as a memory's. A piece's `embedding` is the
    // vectors of its parts one after the other, as `text_vectors` keeps them.
    "create table documents (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        chat_id integer references chats (id) on delete cascade,
        card_id integer references cards (id) on delete cascade,
        name text not null,
        text text not null,
        words integer not null,
        model text,
        deleted integer not null default 0 check (deleted in (0, 1)),
        created_at integer not null,
        check ((chat_id is null) <> (card_id is null))
     ) strict;
     create index documents_by_chat on documents (chat_id);
     create index documents_by_card on documents (card_id);
     create table document_pieces (
        id integer primary key,
        document_id integer not null references documents (id) on delete cascade,
        text text not null,
        embedding blob not null
     ) strict;
     create index document_pieces_by_document on document_pieces (document_id);",
    // Prompt presets (see `prompt_presets`): a system prompt and an author's
    // note under a name, as CCV4 `prompt` blocks in TOML. The one in use for
    // the user's chats, none for the card's own prompt; and a chat's own
    // choice, where `prompt_preset_own` says it made one (`prompt_preset_id`
    // none: the card's own prompt), which a deleted preset takes back.
    "create table prompt_presets (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        name text not null,
        blocks text not null,
        created_at integer not null
     ) strict;
     create unique index prompt_presets_by_name on prompt_presets (user_id, name);
     alter table users add column prompt_preset_id integer references prompt_presets (id) on delete set null;
     alter table chats add column prompt_preset_own integer not null default 0 check (prompt_preset_own in (0, 1));
     alter table chats add column prompt_preset_id integer references prompt_presets (id) on delete set null;
     create index chats_by_prompt_preset on chats (prompt_preset_id);",
    // Accounts: another account's password (argon2id, as a PHC string; this
    // computer's account has the database's own, `password.rs`), an account's
    // picture, and the sessions of the pages signed in, by their token's
    // SHA-256. `meta`'s `network` says whether other devices reach the server.
    "alter table users add column password text;
     alter table users add column picture blob;
     alter table users add column picture_at integer;
     create table sessions (
        token blob primary key,
        user_id integer not null references users (id) on delete cascade,
        created_at integer not null
     ) strict, without rowid;
     create index sessions_by_user on sessions (user_id);",
    // Pictures (see `images`): an account's image model, at its own address
    // with its own key, or at the chat provider's with its key where
    // `base_url` is null; and a picture a model made, with the message it
    // came as and the words it was made from.
    "create table image_models (
        user_id integer primary key references users (id) on delete cascade,
        base_url text,
        api_key text not null,
        model text not null,
        updated_at integer not null
     ) strict;
     create table pictures (
        message_id integer primary key references messages (id) on delete cascade,
        data blob not null,
        prompt text not null
     ) strict;",
    // A persona's picture, made small as an account's is; see `personas`.
    "alter table personas add column picture blob;
     alter table personas add column picture_at integer;",
    // On a reply, the tokens its prompt took and the context it had; see `chats::save_lore`.
    "alter table messages add column context_used integer;
     alter table messages add column context_size integer;",
    // What a chat allows its tools without asking ("Allow … for this chat"); see `chats::allow_tool`.
    "create table chat_tools_allowed (
        chat_id integer not null references chats (id) on delete cascade,
        kind text not null,
        primary key (chat_id, kind)
     ) strict, without rowid;",
    // The tools the model wrote (code mode); see `tools::written`. A deleted
    // one waits for Undo, flagged, until the server starts again.
    "create table written_tools (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        name text not null,
        description text not null,
        parameters text not null,
        code text not null,
        enabled integer not null default 1,
        deleted integer not null default 0,
        chat_id integer references chats (id) on delete set null,
        created_at integer not null,
        uses integer not null default 0
     ) strict;
     create unique index written_tools_by_name on written_tools (user_id, name) where deleted = 0;",
    // The coding team's tasks, each with its card in a chat, its steps in
    // order, and per step the files it changed as they were before and after
    // it (none for a file not there), its checkpoint; see `coding`.
    "create table coding_tasks (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        chat_id integer not null references chats (id) on delete cascade,
        message_id integer references messages (id) on delete set null,
        goal text not null,
        folder text not null,
        team text not null,
        state text not null,
        planned integer not null default 0,
        verdict text,
        error text,
        started_at integer not null,
        ended_at integer
     ) strict;
     create index coding_tasks_by_message on coding_tasks (message_id);
     create table coding_steps (
        id integer primary key,
        task_id integer not null references coding_tasks (id) on delete cascade,
        who text not null,
        what text not null,
        detail text not null default '',
        state text not null,
        output text not null default '',
        checkpoint text,
        undone integer not null default 0,
        started_at integer not null
     ) strict;
     create table coding_changes (
        step_id integer not null references coding_steps (id) on delete cascade,
        path text not null,
        before blob,
        after blob,
        primary key (step_id, path)
     ) strict, without rowid;",
    // Assistant and companion (see `assistant`): the mode a chat was set to by
    // hand (none: it picks by itself) and the one it picked last; a
    // character's personality, the tools it may not use as an assistant (a
    // JSON list of their names) and whether it remembers; and an assistant's
    // memory, kept with its card's character across its chats.
    "alter table chats add column mode text;
     alter table chats add column auto_mode text;
     create table personalities (
        card_id integer not null references cards (id) on delete cascade,
        character text not null,
        tools_off text not null default '[]',
        memory integer not null default 1 check (memory in (0, 1)),
        primary key (card_id, character)
     ) strict, without rowid;
     alter table memories add column card_id integer references cards (id) on delete cascade;
     alter table memories add column character text;
     create index memories_by_character on memories (card_id, character);",
    // The model a reply was asked of, which a chat without a character names it by.
    "alter table messages add column model text;",
    // Every picture a card has had, which none is thrown away of: a card keeps
    // one version from now on (see `cards`), and its pictures stay here.
    "create table card_pictures (
        card_id integer not null references cards (id) on delete cascade,
        image_id integer not null references blobs (id),
        added_at integer not null,
        primary key (card_id, image_id)
     ) strict, without rowid;
     insert into card_pictures (card_id, image_id, added_at)
        select card_id, image_id, min(created_at) from card_versions group by card_id, image_id;",
    // A card version's id is never given again: the browser keeps its picture and files by it.
    "create table version_seq (last integer not null) strict;
     insert into version_seq select coalesce(max(id), 0) from card_versions;
     create trigger card_version_ids after insert on card_versions
     begin update version_seq set last = max(last, new.id); end;",
    // Where each of a card's pictures came from: `imported`, `file` or `made` (see `cards::pictures`).
    "alter table card_pictures add column source text not null default 'imported';",
    // Expression packs (see `expressions`): kept once per user by their pictures (`hash`), a picture per mood,
    // shared by the cards that have one; a pack goes to the Trash alone.
    "create table expression_packs (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        name text not null,
        hash blob not null,
        trashed_at integer,
        created_at integer not null,
        unique (user_id, hash)
     ) strict;
     create table expression_pictures (
        pack_id integer not null references expression_packs (id) on delete cascade,
        mood text not null,
        image_id integer not null references blobs (id),
        primary key (pack_id, mood)
     ) strict, without rowid;
     alter table cards add column expression_pack_id integer references expression_packs (id) on delete set null;",
    // 3D figures (see `figures`): kept once per user by their file (`hash`), shared by the cards that have one,
    // as the card's or as one of its modes'; a figure goes to the Trash alone. Its number is never given again
    // (`autoincrement`), as the companion tells a figure by it.
    "create table figures (
        id integer primary key autoincrement,
        user_id integer not null references users (id) on delete cascade,
        name text not null,
        kind text not null,
        hash blob not null,
        file_id integer not null references blobs (id),
        still_id integer not null references blobs (id),
        trashed_at integer,
        created_at integer not null,
        unique (user_id, hash)
     ) strict;
     alter table cards add column figure_id integer references figures (id) on delete set null;
     create table card_mode_figures (
        card_id integer not null references cards (id) on delete cascade,
        mode text not null,
        figure_id integer not null references figures (id) on delete cascade,
        primary key (card_id, mode)
     ) strict, without rowid;",
    // A reply's "Used in this reply" (see `chats::messages`): its prompt's parts' tokens, and the pages and
    // files it read, each JSON.
    "alter table messages add column sent text;
     alter table messages add column reads text;",
    // How a chat's replies are written (see `chats::set_reply`): their length in tokens, and Code mode, which
    // were the account's settings before and are the chat's now, each chat keeping what its account had.
    "alter table chats add column reply_length integer not null default 350 check (reply_length > 0);
     alter table chats add column code_mode integer not null default 0 check (code_mode in (0, 1));
     update chats set code_mode = 1
      where user_id in (select id from users where json_extract(settings, '$.tools.code') = 1);
     update chats set reply_length = (select json_extract(p.sampling, '$.max_response_length')
                                      from providers p where p.user_id = chats.user_id)
      where (select json_extract(p.sampling, '$.max_response_length') from providers p where p.user_id = chats.user_id)
            between 1 and 100000;",
    // What a user attaches to a message (see `attachments`): a picture, kept here, or a document, kept in
    // `documents` for the chat; waiting for its message (none yet) until the message is sent.
    "create table attachments (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        chat_id integer not null references chats (id) on delete cascade,
        message_id integer references messages (id) on delete cascade,
        name text not null,
        picture blob,
        document_id integer references documents (id) on delete set null,
        created_at integer not null
     ) strict;
     create index attachments_by_chat on attachments (chat_id);
     create index attachments_by_message on attachments (message_id);",
    // How the characters of a chat of several keep replying by themselves (see `chats::set_talk`): the pause
    // between their replies in seconds and how many they write in a row, which were fixed at 4 and 10 before.
    "alter table chats add column talk_pause integer not null default 4 check (talk_pause between 0 and 600);
     alter table chats add column talk_replies integer not null default 10 check (talk_replies between 1 and 100);",
    // An account's providers (see `provider::kinds`): a row each, with its address, key and the name the user
    // gave it, and a row per kind of model (chat, background, images) naming the provider it is at, its model and
    // how its thinking is turned off (empty: it is not). The values for a reply are the account's. What was
    // kept before becomes rows of these: the stored provider with its chat and worker model and its values, the
    // image model's own address (else the chat provider's), and each model preset's provider; `providers` and
    // `image_models` go, keys and all.
    "create table provider_entries (
        id integer primary key autoincrement,
        user_id integer not null references users (id) on delete cascade,
        name text not null,
        base_url text not null,
        api_key text not null,
        created_at integer not null
     ) strict;
     create index provider_entries_by_user on provider_entries (user_id);
     create table model_kinds (
        user_id integer not null references users (id) on delete cascade,
        kind text not null check (kind in ('chat', 'background', 'images')),
        entry_id integer not null references provider_entries (id) on delete cascade,
        model text not null,
        thinking text not null default '',
        primary key (user_id, kind)
     ) strict, without rowid;
     create index model_kinds_by_entry on model_kinds (entry_id);
     alter table users add column sampling text not null default '{}';
     insert into provider_entries (user_id, name, base_url, api_key, created_at)
        select user_id, name, base_url, api_key, updated_at from providers order by user_id;
     insert into model_kinds (user_id, kind, entry_id, model)
        select p.user_id, 'chat', e.id, p.model from providers p join provider_entries e on e.user_id = p.user_id;
     insert into model_kinds (user_id, kind, entry_id, model)
        select p.user_id, 'background', e.id, p.worker_model
        from providers p join provider_entries e on e.user_id = p.user_id where p.worker_model <> '';
     update users set sampling = (select sampling from providers p where p.user_id = users.id)
        where id in (select user_id from providers);
     insert into provider_entries (user_id, name, base_url, api_key, created_at)
        select i.user_id, '', i.base_url, i.api_key, i.updated_at from image_models i
        where i.base_url is not null and not exists (select 1 from provider_entries e
            where e.user_id = i.user_id and e.base_url = i.base_url and e.api_key = i.api_key);
     insert into model_kinds (user_id, kind, entry_id, model)
        select i.user_id, 'images', coalesce(
            (select min(e.id) from provider_entries e
              where e.user_id = i.user_id and e.base_url = i.base_url and e.api_key = i.api_key),
            (select k.entry_id from model_kinds k where k.user_id = i.user_id and k.kind = 'chat')), i.model
        from image_models i
        where i.base_url is not null or exists (select 1 from model_kinds k where k.user_id = i.user_id and k.kind = 'chat');
     insert into provider_entries (user_id, name, base_url, api_key, created_at)
        select r.user_id, min(r.provider_name), r.base_url, r.api_key, min(r.created_at) from presets r
        where r.replaced = 0 and not exists (select 1 from provider_entries e
            where e.user_id = r.user_id and e.base_url = r.base_url and e.api_key = r.api_key)
        group by r.user_id, r.base_url, r.api_key;
     delete from presets where replaced = 1;
     alter table presets drop column worker_model;
     drop table providers;
     drop table image_models;",
];
