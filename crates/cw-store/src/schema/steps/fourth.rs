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
];
