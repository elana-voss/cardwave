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
];
