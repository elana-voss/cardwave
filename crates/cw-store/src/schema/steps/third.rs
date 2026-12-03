//! The schema's last part of steps: from ComfyUI's workflow on. A new step
//! is appended here; past about 400 lines it goes into a next file, named in
//! `steps::MIGRATIONS`. A released step never changes.

pub(super) const STEPS: &[&str] = &[
    // A ComfyUI's saved workflow picked on Settings › Providers, by its name, and the node and input its
    // picture's words go into (`provider::kinds::Workflow`); empty while ComfyUI's default one is used.
    "alter table provider_entries add column workflow text not null default '';
     alter table provider_entries add column workflow_node text not null default '';
     alter table provider_entries add column workflow_input text not null default '';",
    // Voices (see `voice::own`): those a user made from a recording, the recording as prepared (a WAV file),
    // each numbered once (`autoincrement`), as a voice is told by its number; and the voice a card's character
    // reads in, a shipped voice's id or `own-<n>`.
    "create table own_voices (
        id integer primary key autoincrement,
        user_id integer not null references users (id) on delete cascade,
        name text not null,
        recording blob not null,
        created_at integer not null
     ) strict;
     create table card_voices (
        card_id integer primary key references cards (id) on delete cascade,
        voice text not null
     ) strict;",
    // What the user typed in a field and has not saved yet (`unsaved`), by the name the page gives the field.
    "create table unsaved (
        user_id integer not null references users (id) on delete cascade,
        field text not null,
        text text not null,
        updated_at integer not null,
        primary key (user_id, field)
     ) strict, without rowid;",
    // The memories of `memory` (`memory.rs`' head): a chat's (roleplay) or a card's character's (assistant,
    // companion), with its day 1; its state after each block read, kept to read the blocks after a changed one
    // again; its texts' vectors. What was remembered before goes, unread (the owner: greenfield).
    "drop table memory_reads;
     drop table memory_replaced;
     drop table memories;
     create table memory_stores (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        chat_id integer unique references chats (id) on delete cascade,
        card_id integer references cards (id) on delete cascade,
        character text,
        day_one integer,
        check ((chat_id is null) <> (card_id is null))
     ) strict;
     create unique index memory_stores_by_character on memory_stores (card_id, character);
     create index memory_stores_by_user on memory_stores (user_id);
     create table memory_blocks (
        id integer primary key autoincrement,
        store_id integer not null references memory_stores (id) on delete cascade,
        chat_id integer references chats (id) on delete set null,
        block integer not null,
        chain text not null,
        state text not null,
        saved text not null default '[]',
        message_id integer references messages (id) on delete set null
     ) strict;
     create index memory_blocks_by_store on memory_blocks (store_id, id);
     create index memory_blocks_by_chat on memory_blocks (chat_id);
     create index memory_blocks_by_message on memory_blocks (message_id);
     create table memory_vectors (
        store_id integer not null references memory_stores (id) on delete cascade,
        hash blob not null,
        embedding blob not null,
        primary key (store_id, hash)
     ) strict, without rowid;",
    // Search and voice as kinds a provider serves (`provider::kinds::Kind`), beside this computer's downloads.
    "create table model_kinds_new (
        user_id integer not null references users (id) on delete cascade,
        kind text not null check (kind in ('chat', 'background', 'images', 'search', 'voice')),
        entry_id integer not null references provider_entries (id) on delete cascade,
        model text not null,
        thinking text not null default '',
        primary key (user_id, kind)
     ) strict, without rowid;
     insert into model_kinds_new select user_id, kind, entry_id, model, thinking from model_kinds;
     drop table model_kinds;
     alter table model_kinds_new rename to model_kinds;
     create index model_kinds_by_entry on model_kinds (entry_id);",
    // Lorebooks of the library for every chat (`everywhere_at`, when it was made
    // one, null for none) and for a persona's chats (`persona_lorebooks`); a chat
    // has them as it has those of its cards (`lorebooks::HAD`).
    "alter table lorebooks add column everywhere_at integer;
     create table persona_lorebooks (
        persona_id integer not null references personas (id) on delete cascade,
        lorebook_id integer not null references lorebooks (id) on delete cascade,
        added_at integer not null,
        primary key (persona_id, lorebook_id)
     ) strict, without rowid;
     create index persona_lorebooks_by_lorebook on persona_lorebooks (lorebook_id);",
    // Whether an answer of the kind's model carried thinking (`provider::kinds::saw_thinking`).
    "alter table model_kinds add column seen_thinking integer not null default 0 check (seen_thinking in (0, 1));",
    // A reply's statistics (`chats::messages`): whom its model was asked of, in words, and how long it took (JSON).
    "alter table messages add column provider text;
     alter table messages add column times text;",
    // Search Cardwave (`find`): what a card's characters say, its words searched in (`card_index.texts`; the
    // index is built anew at the next start), and the texts of lorebooks and their entries, personas and memories,
    // each by its owner (`search::kept::Owner`) and with its vectors once the search model read them (all can be made again).
    // An entry's row has its lorebook's name in `within`, a memory's the names of who know it in `line`.
    "alter table card_index add column texts text not null default '';
     delete from card_index;
     create table search_texts (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        lorebook_id integer references lorebooks (id) on delete cascade,
        card_id integer references cards (id) on delete cascade,
        persona_id integer references personas (id) on delete cascade,
        store_id integer references memory_stores (id) on delete cascade,
        chat_id integer references chats (id) on delete cascade,
        book text not null default '',
        entry text not null default '',
        title text not null,
        within text not null default '',
        keys text not null default '',
        text text not null default '',
        line text not null default '',
        model text,
        embedding blob,
        check ((lorebook_id is not null) + (card_id is not null) + (persona_id is not null) + (store_id is not null) = 1)
     ) strict;
     create index search_texts_by_user on search_texts (user_id);
     create index search_texts_by_lorebook on search_texts (lorebook_id);
     create index search_texts_by_card on search_texts (card_id);
     create index search_texts_by_persona on search_texts (persona_id);
     create index search_texts_by_store on search_texts (store_id);
     create index search_texts_by_chat on search_texts (chat_id);",
    // The name of the file a card was imported from, which its texts' imported drafts show; none for a card
    // made in the app or sent without one.
    "alter table cards add column file_name text;",
    // The SHA-256 of the file a card was imported from, by which the same file is known again; none for a
    // card made in the app or imported by an older build.
    "alter table cards add column fingerprint blob;
     create index cards_by_fingerprint on cards (user_id, fingerprint);",
    // The files of a folder of cards found to hold no card (`cards/folder.rs`), by their path, size and time
    // written (ms), so one unchanged is passed over unread.
    "create table not_cards (
        user_id integer not null references users (id) on delete cascade,
        path text not null,
        len integer not null,
        modified integer not null,
        primary key (user_id, path)
     ) strict, without rowid;",
    // The files the watched folder of cards took (`cards/folder.rs`), imported or found in the library, by
    // the same stamp, so one unchanged is passed over unread at the next start too.
    "create table watched_files (
        user_id integer not null references users (id) on delete cascade,
        path text not null,
        len integer not null,
        modified integer not null,
        primary key (user_id, path)
     ) strict, without rowid;",
    // The SHA-256 of what a card version holds (`copies`), by which an exact copy is known at import; those
    // written before are sealed at the start.
    "alter table card_versions add column content blob;
     create index card_versions_by_content on card_versions (content);",
    // How many lorebooks a card brings itself (`CardIndex::brings`), so the lorebooks list reads only
    // those cards; the index is built anew at the next start.
    "alter table card_index add column brings integer not null default 0;
     delete from card_index;",
    // Whether a chat has its title (`titled`): one with a character is named by the model after its first turns
    // too, once; a chat still called as it started (empty, or its first character's name) is still to be named.
    "alter table chats add column titled integer not null default 1 check (titled in (0, 1));
     update chats set titled = 0 where title = ''
        or title = (select name from chat_characters where chat_id = chats.id order by position limit 1);",
    // A card's needs (`needs`), a row from its queueing on; `levels` the found needs as JSON.
    "create table card_needs (
        card_id integer primary key references cards(id) on delete cascade,
        state text not null check (state in ('queued', 'asked', 'refused', 'failed')),
        version_id integer,
        levels text not null default '[]',
        reason text not null default '',
        updated_at integer not null
     ) strict;",
    // A need's rank in its card (`needs`): answers from before it are dropped, and asked anew at the next start.
    // A refusal holds no needs, and one by the describer would not be queued again, so it stays.
    "delete from card_needs where state <> 'refused';",
    // A character waiting to be read again (`needs::read_again`), or how that ended; apart from `card_needs`,
    // whose reading stands until the new one has come.
    "create table card_rereads (
        card_id integer primary key references cards(id) on delete cascade,
        state text not null check (state in ('waiting', 'read', 'failed')),
        reason text not null default ''
     ) strict;",
    // "Describe all again" (`again`) in place of reading the needs again; a summary the user wrote stays through it.
    "drop table card_rereads;
     create table card_redos (
        card_id integer primary key references cards(id) on delete cascade,
        state text not null check (state in ('waiting', 'describing', 'needs', 'read', 'failed')),
        reason text not null default '',
        stopped integer not null default 0
     ) strict;
     alter table card_descriptions add column summary_edited integer not null default 0;",
    // A poster's texts (`posters`) and the faces on a picture (`faces`), [] where it has none.
    "alter table card_descriptions add column tagline text not null default '';
     alter table card_descriptions add column mood text not null default '';
     create table picture_faces (
        blob_id integer primary key references blobs (id) on delete cascade,
        faces text not null
     ) strict;",
    // Which of its mood's poster designs a card takes and its picture's means (`posters`), given once.
    "alter table cards add column poster_letter text;
     alter table cards add column poster_means text;",
    // A coding step and a memory's search row keep their JSON in a form read strictly (`json`): the older
    // ones go (a memory's rows are written anew at the next start, `index_missing`).
    "delete from coding_tasks;
     delete from search_texts where store_id is not null;",
    // A persona is neither a favourite nor archived: the Personas page has neither (131s).
    "alter table personas drop column favorite;
     alter table personas drop column archived;",
    // A memory's search row tells the user apart from the characters who know it (131s): the older rows go,
    // written anew at the next start (`index_missing`).
    "delete from search_texts where store_id is not null;",
    // A reply cut off by the app's close says so when its chat is opened again (`chat_messages::end_unwritten`).
    "alter table messages add column broke_off integer not null default 0;",
    // Whether the provider said it no longer offers the kind's model (`provider::kinds::set_gone`).
    "alter table model_kinds add column gone integer not null default 0 check (gone in (0, 1));",
    // What the user changed of a memory's entries, held when their block is read again (`memory::changes`).
    "alter table memory_stores add column changes text not null default '';",
    // A deleted row's unsaved texts go with it, as SQLite gives its number to the next row made
    // (`unsaved`'s names: the page's, web/src/unsaved.ts; a lorebook's by its `LoreOf` as JSON).
    r#"create trigger unsaved_of_chat after delete on chats begin
        delete from unsaved where field = 'chat.' || old.id;
     end;
     create trigger unsaved_of_message after delete on messages begin
        delete from unsaved where field = 'message.' || old.id;
     end;
     create trigger unsaved_of_card after delete on cards begin
        delete from unsaved where field glob 'card.' || old.id || '.*'
           or field glob 'lorebook.{"card":' || old.id || '[},]*';
     end;
     create trigger unsaved_of_lorebook after delete on lorebooks begin
        delete from unsaved where field glob 'lorebook.{"library":' || old.id || '}*';
     end;"#,
    // A memory is of a persona (none: the user without one) and a chat or a card's character (the owner,
    // 2026-11-14): another persona is another memory. A deleted persona's memories go with it. NULL is
    // distinct in a unique index, so the keys read none as 0 (a persona's ID is never 0). What was
    // remembered before goes, unread (the owner: greenfield), and its search rows.
    "delete from search_texts where store_id is not null;
     drop table memory_vectors;
     drop table memory_blocks;
     drop table memory_stores;
     create table memory_stores (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        chat_id integer references chats (id) on delete cascade,
        card_id integer references cards (id) on delete cascade,
        character text,
        persona_id integer references personas (id) on delete cascade,
        day_one integer,
        changes text not null default '',
        check ((chat_id is null) <> (card_id is null))
     ) strict;
     create unique index memory_stores_by_chat on memory_stores (chat_id, ifnull(persona_id, 0))
        where chat_id is not null;
     create unique index memory_stores_by_character on memory_stores (card_id, character, ifnull(persona_id, 0))
        where card_id is not null;
     create index memory_stores_by_user on memory_stores (user_id);
     create index memory_stores_by_persona on memory_stores (persona_id);
     create table memory_blocks (
        id integer primary key autoincrement,
        store_id integer not null references memory_stores (id) on delete cascade,
        chat_id integer references chats (id) on delete set null,
        block integer not null,
        chain text not null,
        state text not null,
        saved text not null default '[]',
        message_id integer references messages (id) on delete set null
     ) strict;
     create index memory_blocks_by_store on memory_blocks (store_id, id);
     create index memory_blocks_by_chat on memory_blocks (chat_id);
     create index memory_blocks_by_message on memory_blocks (message_id);
     create table memory_vectors (
        store_id integer not null references memory_stores (id) on delete cascade,
        hash blob not null,
        embedding blob not null,
        primary key (store_id, hash)
     ) strict, without rowid;",
    // A reply's tool calls ("Used in this reply"), which take the place of the
    // pages and files it read; those are not carried over.
    "alter table messages drop column reads;
     alter table messages add column calls text;",
    // The names a chat's names tool used (`tools::names`), as "culture/name",
    // `last` 1 for a surname.
    "create table chat_used_names (
        chat_id integer not null references chats (id) on delete cascade,
        last integer not null,
        name text not null,
        primary key (chat_id, last, name)
     ) strict, without rowid;",
    // Who made a figure, as a VRM file's terms of use name them (see `figures::maker_of`); none before.
    "alter table figures add column maker text;",
    // How a reply's writing ended (`chats::Ending`), in `broke_off`'s place, which is not carried over.
    "alter table messages drop column broke_off;
     alter table messages add column ending text not null default 'whole'
        check (ending in ('whole', 'broke_off', 'cut_off'));",
    // A coding step's output as a JSON list of its lines (`coding::shown::StepLine`), which the page words; the
    // English text kept before is dropped.
    "alter table coding_steps drop column output;
     alter table coding_steps add column output text not null default '[]';",
    // How much a model of an entry thinks (`provider::steps::Thinking` as `kept`) and what the entry's list says
    // of its thinking (`thinks` and `efforts`, a JSON list of its levels, null where it does not say), kept per model so a model taken again finds its
    // step; the on or off per kind kept before is dropped.
    "create table model_thinking (
        entry_id integer not null references provider_entries (id) on delete cascade,
        model text not null,
        thinking text not null default '',
        thinks integer check (thinks in (0, 1)),
        mandatory integer not null default 0 check (mandatory in (0, 1)),
        efforts text,
        primary key (entry_id, model)
     ) strict, without rowid;
     alter table model_kinds drop column thinking;",
    // What the entry's list says of a model's adaptive thinking and longest reply (Anthropic's
    // `capabilities.thinking.types.adaptive` and `max_tokens`), null where it does not say.
    "alter table model_thinking add column adaptive integer check (adaptive in (0, 1));
     alter table model_thinking add column max_output integer check (max_output > 0);",
    // Whether the list says thinking is turned off by Anthropic's `between_tools` alone (Sonnet 5.5).
    "alter table model_thinking add column between_tools integer not null default 0
        check (between_tools in (0, 1));",
    // What Anthropic's list told (only it fills `adaptive`) before `between_tools` was kept is dropped
    // with its step, so the list is read anew when the model is picked.
    "delete from model_thinking where adaptive is not null;",
    // On a reply, the tokens its prompt took as its provider counted them, where
    // it did and the count was near `context_used`; see `chats::save_reported`.
    "alter table messages add column context_reported integer check (context_reported > 0);",
    // On a reply, the provider's tokens per estimated token its prompt was fitted by
    // (`chats::window`), where known; see `chats::reported::shown`.
    "alter table messages add column context_ratio real check (context_ratio > 0);",
    // On a reply, the oldest message its prompt held where older ones were left out
    // (`chats::save_start`); null where the whole chat was sent.
    "alter table messages add column history_start integer;",
    // Whether a reply ended in the chat since the user last had it in view (`chats::seen`).
    "alter table chats add column unread integer not null default 0 check (unread in (0, 1));",
    // A picture's short description, written once by the helper model (`attachments::describe`);
    // null until written.
    "alter table attachments add column description text;",
    // On the user's message, the quote it answers (`chats::quote`): its words as the screen showed them,
    // the message they came from (no reference: the quote stays after that one is purged) and its
    // speaker's name as it was; all null where it quotes nothing.
    "alter table messages add column quote_words text;
     alter table messages add column quote_from integer;
     alter table messages add column quote_name text;",
    // On a reply, the memories its prompt was given, as sent (`chats::save_read`): a JSON list of
    // words; null where it was given none.
    "alter table messages add column memories_read text;",
    // What the search model read of a message (`find_messages.rs`), a row per piece: the piece's beginning and
    // its vector, or one row without either where it could not read it. A message rewritten is read anew. An ID
    // is never used again, which the vectors held in memory rest on.
    "create table message_vectors (
        id integer primary key autoincrement,
        message_id integer not null references messages (id) on delete cascade,
        model text not null,
        line text not null,
        embedding blob not null
     ) strict;
     create index message_vectors_by_message on message_vectors (message_id, model);
     create trigger message_vectors_of_rewritten after update of content on messages
     when new.content is not old.content begin
        delete from message_vectors where message_id = new.id;
     end;",
    // As of a message: an ID of what the search model read of a card or a text is never used again, and which model
    // read a text is told by an index alone (`vectors.rs`).
    "create table card_chunks_new (
        id integer primary key autoincrement,
        card_id integer not null references cards (id) on delete cascade,
        field integer not null,
        embedding blob not null
     ) strict;
     insert into card_chunks_new select * from card_chunks;
     drop table card_chunks;
     alter table card_chunks_new rename to card_chunks;
     create index card_chunks_by_card on card_chunks (card_id);
     create table search_texts_new (
        id integer primary key autoincrement,
        user_id integer not null references users (id) on delete cascade,
        lorebook_id integer references lorebooks (id) on delete cascade,
        card_id integer references cards (id) on delete cascade,
        persona_id integer references personas (id) on delete cascade,
        store_id integer references memory_stores (id) on delete cascade,
        chat_id integer references chats (id) on delete cascade,
        book text not null default '',
        entry text not null default '',
        title text not null,
        within text not null default '',
        keys text not null default '',
        text text not null default '',
        line text not null default '',
        model text,
        embedding blob,
        check ((lorebook_id is not null) + (card_id is not null) + (persona_id is not null) + (store_id is not null) = 1)
     ) strict;
     insert into search_texts_new select * from search_texts;
     drop table search_texts;
     alter table search_texts_new rename to search_texts;
     create index search_texts_by_user on search_texts (user_id);
     create index search_texts_by_lorebook on search_texts (lorebook_id);
     create index search_texts_by_card on search_texts (card_id);
     create index search_texts_by_persona on search_texts (persona_id);
     create index search_texts_by_store on search_texts (store_id);
     create index search_texts_by_chat on search_texts (chat_id);
     create index search_texts_by_model on search_texts (model) where model is not null;",
];
