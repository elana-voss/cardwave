//! The schema's last part of steps: from the waiting quote on. A new step
//! is appended here; past about 400 lines it goes into a next file, named in
//! `steps::MIGRATIONS`. A released step never changes.

pub(super) const STEPS: &[&str] = &[
    // A deleted chat's waiting quote (`chat.<id>.quote`) goes with its unsaved text, also that of one
    // deleted before.
    "drop trigger unsaved_of_chat;
     create trigger unsaved_of_chat after delete on chats begin
        delete from unsaved where field = 'chat.' || old.id or field glob 'chat.' || old.id || '.*';
     end;
     delete from unsaved where field glob 'chat.*.quote'
        and not exists (select 1 from chats where field = 'chat.' || id || '.quote');",
    // On a reply being continued, the bytes of text it had before: whether the app's close left new
    // words is told by it (`chat_message_sql::end_unwritten`); read only while the reply is written.
    "alter table messages add column continued_from integer;",
    // The model that edits a reply after it is written (`provider::kinds::Kind::Edits`).
    "create table model_kinds_new (
        user_id integer not null references users (id) on delete cascade,
        kind text not null check (kind in ('chat', 'background', 'edits', 'images', 'search', 'voice')),
        entry_id integer not null references provider_entries (id) on delete cascade,
        model text not null,
        seen_thinking integer not null default 0 check (seen_thinking in (0, 1)),
        gone integer not null default 0 check (gone in (0, 1)),
        primary key (user_id, kind)
     ) strict, without rowid;
     insert into model_kinds_new select user_id, kind, entry_id, model, seen_thinking, gone from model_kinds;
     drop table model_kinds;
     alter table model_kinds_new rename to model_kinds;
     create index model_kinds_by_entry on model_kinds (entry_id);",
    // Every character's whole name ("Known by" offers them; `names` keeps 64, cut): the index is made anew
    // at the next start.
    "alter table card_index add column characters text not null default '[]';
     delete from card_index;",
    // A message the user edited (a greeting so is no longer replaced by a translation's), and a card
    // whose translation offer the user declined ("Not now", for good).
    "alter table messages add column edited integer not null default 0 check (edited in (0, 1));
     alter table cards add column translation_declined integer not null default 0
        check (translation_declined in (0, 1));",
    // Whether a chat's greetings are its first character's group greetings: it started with several
    // characters. None for a chat started before: a translation kept gives it no greetings anew.
    "alter table chats add column greeted_group integer check (greeted_group in (0, 1));",
    // Prompt presets as entries (`cw_chat::prompt_presets`): a preset's ordered entries as JSON, none for one
    // from before, read from its `blocks` (legacy(0.4.2)), and SillyTavern's other texts kept beside them;
    // the preset given to a card; the preset in use for every chat goes, a chat that went by it keeping it
    // as its own; whether a model takes only the strict role order.
    "alter table prompt_presets add column entries text;
     alter table prompt_presets add column kept text not null default '{}';
     create table card_prompt_presets (
        card_id integer primary key references cards (id) on delete cascade,
        preset_id integer not null references prompt_presets (id) on delete cascade
     ) strict;
     create index card_prompt_presets_by_preset on card_prompt_presets (preset_id);
     update chats set prompt_preset_id = (select users.prompt_preset_id from users where users.id = chats.user_id)
        where prompt_preset_own = 0;
     alter table chats drop column prompt_preset_own;
     alter table users drop column prompt_preset_id;
     create table model_role_order (
        entry_id integer not null references provider_entries (id) on delete cascade,
        model text not null,
        strict integer not null check (strict in (0, 1)),
        primary key (entry_id, model)
     ) strict, without rowid;",
    // The prompts' screens (229c): a deleted preset kept until the user's next delete, for Undo, its name
    // free meanwhile; an entry's earlier texts, by its ID in the preset's entries; a chat going by Default
    // where its card has another prompt.
    "alter table prompt_presets add column deleted_at integer;
     drop index prompt_presets_by_name;
     create unique index prompt_presets_by_name on prompt_presets (user_id, name) where deleted_at is null;
     create table prompt_entry_drafts (
        preset_id integer not null references prompt_presets (id) on delete cascade,
        entry integer not null,
        saved integer not null,
        made text not null,
        text text not null
     ) strict;
     create index prompt_entry_drafts_by_entry on prompt_entry_drafts (preset_id, entry);
     alter table chats add column prompt_default integer not null default 0 check (prompt_default in (0, 1));",
    // Whether a preset was imported, which its entries' first texts tell; its own step, as folders had run
    // 229c without it. No backfill: a preset imported before it exists only in a development folder (229 came
    // after the last release, 0.4.2), and reads there as not imported.
    "alter table prompt_presets add column imported integer not null default 0 check (imported in (0, 1));",
    // A preset's entries as their kinds (`cw_prompt::preset::EntryKind`): one stored before held every field,
    // `slot` and `special` null where not one; it gets its `kind` and keeps only that kind's fields.
    "update prompt_presets set entries = (
        select json_group_array(json(case
            when value ->> 'slot' is not null then
                json_remove(json_set(value, '$.kind', 'slot'), '$.text', '$.special', '$.card_may_replace', '$.depth')
            when value ->> 'special' is not null then
                json_remove(json_set(value, '$.kind', 'special'), '$.slot', '$.depth')
            else json_remove(json_set(value, '$.kind', 'text'), '$.slot', '$.special', '$.card_may_replace')
        end))
        from (select value from json_each(prompt_presets.entries) order by key)
     )
     where json_valid(entries)
        and exists (select 1 from json_each(entries) where value ->> 'kind' is null);",
    // NODES (243f, `crate::nodes`): a reply's kept state (`cw_nodes::Kept`), the director's or setup run's
    // answer on the message the reply follows or, where none, on the chat (`cw_nodes::KeptAnswer`), and a
    // chat's dial and rhythm, no row being Balanced and every reply. While NODES is experimental a later step
    // may empty these tables (docs/nodes-spec.md, section 14).
    "create table nodes_states (
        message_id integer primary key references messages (id) on delete cascade,
        kept text not null
     ) strict;
     create table nodes_answers (
        chat_id integer not null references chats (id) on delete cascade,
        message_id integer references messages (id) on delete cascade,
        answer text not null
     ) strict;
     create index nodes_answers_by_chat on nodes_answers (chat_id);
     create unique index nodes_answers_by_message on nodes_answers (message_id) where message_id is not null;
     create unique index nodes_answers_of_chat on nodes_answers (chat_id) where message_id is null;
     create table nodes_chats (
        chat_id integer primary key references chats (id) on delete cascade,
        dial text not null check (dial in ('off', 'gentle', 'balanced', 'bold', 'total_chaos')),
        rhythm text not null check (rhythm in ('every1', 'every2', 'every3', 'every5'))
     ) strict;",
    // NODES' second build (243k) changes what a kept state and its record hold: its states (with their
    // records) and answers are emptied (docs/nodes-spec.md, section 14), never a chat or a card; each chat's
    // dial and rhythm stay, being the user's choice. A chat is set up anew at its next reply.
    "delete from nodes_states;
     delete from nodes_answers;",
    // A prompt preset keeps the highest entry ID it has given, so a deleted entry's ID is never given again (a
    // window still holding it would change the new entry); 0 for one from before, whose entries' IDs stand for it.
    "alter table prompt_presets add column entry_ids_given integer not null default 0;",
];
