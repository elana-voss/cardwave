//! The schema's first steps: meta, cards, personas, chats and their messages,
//! up to the cards' search vectors. Released; never changed.

pub(super) const STEPS: &[&str] = &[
    "create table meta (key text primary key, value text not null) strict, without rowid;",
    // Cards, personas and chats. A card version keeps the card's files as imported:
    // TOML as text, assets and the picture once per content hash in `blobs`.
    // A chat's messages form a tree: siblings are swipes, `head_id` is the newest
    // message of the branch in view. Messages go with their chat; `parent_id` has no
    // cascade of its own because SQLite stops a cascade after 1000 nested levels.
    // Trash is `trashed_at`, apart from `archived`, so a restored item is what it was.
    // Cards, personas and chats belong to one user. What a prompt build changes
    // (macro variables, the lorebook's timed state) is kept in `state` on the
    // message the build ended at, so every branch has its own.
    "create table blobs (
        id integer primary key,
        hash blob not null unique,
        data blob not null
     ) strict;
     create table users (
        id integer primary key,
        name text not null unique,
        created_at integer not null
     ) strict;
     create table cards (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        title text not null,
        favorite integer not null default 0,
        archived integer not null default 0,
        trashed_at integer,
        created_at integer not null,
        updated_at integer not null
     ) strict;
     create table card_versions (
        id integer primary key,
        card_id integer not null references cards (id) on delete cascade,
        number integer not null,
        image_id integer not null references blobs (id),
        created_at integer not null,
        unique (card_id, number)
     ) strict;
     create table card_files (
        version_id integer not null references card_versions (id) on delete cascade,
        name text not null,
        toml text,
        asset_id integer references blobs (id),
        primary key (version_id, name),
        check ((toml is null) <> (asset_id is null))
     ) strict, without rowid;
     create table personas (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        name text not null,
        description text not null default '',
        favorite integer not null default 0,
        archived integer not null default 0,
        trashed_at integer,
        created_at integer not null
     ) strict;
     create table chats (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        title text not null,
        persona_id integer references personas (id) on delete set null,
        head_id integer references messages (id) on delete set null,
        favorite integer not null default 0,
        archived integer not null default 0,
        trashed_at integer,
        created_at integer not null,
        updated_at integer not null
     ) strict;
     create table chat_characters (
        id integer primary key,
        chat_id integer not null references chats (id) on delete cascade,
        position integer not null,
        version_id integer not null references card_versions (id),
        character text not null,
        unique (chat_id, position)
     ) strict;
     create index chat_characters_by_version on chat_characters (version_id);
     create table messages (
        id integer primary key,
        chat_id integer not null references chats (id) on delete cascade,
        parent_id integer references messages (id),
        role text not null check (role in ('system', 'user', 'assistant')),
        speaker_id integer references chat_characters (id) on delete set null,
        content text not null,
        complete integer not null default 1,
        token_count integer,
        state text,
        created_at integer not null
     ) strict;
     create index cards_by_user on cards (user_id);
     create index personas_by_user on personas (user_id);
     create index chats_by_user on chats (user_id);
     create index messages_by_chat on messages (chat_id);
     create index messages_by_parent on messages (parent_id);
     create index chats_by_persona on chats (persona_id);",
    // The model provider of each user: one OpenAI-compatible server. `sampling` is
    // JSON, the parameters the user chose to send along. A chat is asked on every
    // write whether a reply is being generated in it, hence the index.
    "create table providers (
        user_id integer primary key references users (id) on delete cascade,
        base_url text not null,
        api_key text not null,
        model text not null,
        sampling text not null,
        updated_at integer not null
     ) strict;
     create index messages_being_written on messages (chat_id) where complete = 0;",
    // What the library shows and searches of a card, taken from its newest version:
    // the characters' names and the card's tags (JSON lists), the start of the first
    // greeting, and `search`, the lower-case text a search looks in. All of it can
    // be built again from the card's files.
    "create table card_index (
        card_id integer primary key references cards (id) on delete cascade,
        version_id integer not null references card_versions (id) on delete cascade,
        names text not null,
        tags text not null,
        excerpt text not null,
        search text not null
     ) strict;",
    // What a user has chosen for the app as a whole, as JSON; see `settings`.
    "alter table users add column settings text not null default '{}';",
    // A chat that went to the trash with one of its cards comes back with it; see `trash`.
    // Until now a card went there alone: the chats of those that are there follow them.
    "alter table chats add column trashed_with integer references cards (id) on delete set null;
     update chats set (trashed_at, trashed_with) =
        (select c.trashed_at, c.id from chat_characters p
         join card_versions v on v.id = p.version_id join cards c on c.id = v.card_id
         where p.chat_id = chats.id and c.trashed_at is not null order by c.id limit 1)
     where trashed_at is null and exists
        (select 1 from chat_characters p
         join card_versions v on v.id = p.version_id join cards c on c.id = v.card_id
         where p.chat_id = chats.id and c.trashed_at is not null);",
    // What of its cards' lore a chat leaves out of its prompts, by the reference in
    // the card: a whole lorebook (`lorebook.ID`) or one entry (`lore.ID`). And on a
    // reply, as JSON, the entries that went into the prompt it answers.
    "create table chat_lore_off (
        chat_id integer not null references chats (id) on delete cascade,
        card_id integer not null references cards (id) on delete cascade,
        reference text not null,
        primary key (chat_id, card_id, reference)
     ) strict, without rowid;
     create index chat_lore_off_by_card on chat_lore_off (card_id);
     alter table messages add column lore text;",
    // The persona a user's new chats start with; see `personas`.
    "alter table users add column default_persona_id integer references personas (id) on delete set null;",
    // Lorebooks of the user's own (see `lorebooks`): each one CCV4 document, with
    // what the library lists and searches of it beside it. A chat takes some of
    // them along, and leaves out of each what `chat_lorebook_off` names: the
    // lorebook as a whole or single entries, by their references in the document,
    // as `chat_lore_off` does for a card's lore. That goes when the chat lets the
    // lorebook go.
    "create table lorebooks (
        id integer primary key,
        user_id integer not null references users (id) on delete cascade,
        name text not null,
        description text not null default '',
        toml text not null,
        entries integer not null,
        entry_names text not null,
        favorite integer not null default 0,
        archived integer not null default 0,
        trashed_at integer,
        created_at integer not null
     ) strict;
     create index lorebooks_by_user on lorebooks (user_id);
     create table chat_lorebooks (
        chat_id integer not null references chats (id) on delete cascade,
        lorebook_id integer not null references lorebooks (id) on delete cascade,
        added_at integer not null,
        primary key (chat_id, lorebook_id)
     ) strict, without rowid;
     create index chat_lorebooks_by_lorebook on chat_lorebooks (lorebook_id);
     create table chat_lorebook_off (
        chat_id integer not null,
        lorebook_id integer not null,
        reference text not null,
        primary key (chat_id, lorebook_id, reference),
        foreign key (chat_id, lorebook_id) references chat_lorebooks (chat_id, lorebook_id) on delete cascade
     ) strict, without rowid;",
    // The lorebooks of the library a card has attached: every chat with one of
    // the card's characters has them, as it has those it took along itself. A
    // chat leaves things out of those too, so `chat_lorebook_off` no longer
    // hangs on the chat having taken the lorebook: it is made anew without
    // that tie, and its rows go with the chat, with the lorebook, or when the
    // chat no longer has the lorebook either way (`lorebooks::forget_unused`).
    "create table card_lorebooks (
        card_id integer not null references cards (id) on delete cascade,
        lorebook_id integer not null references lorebooks (id) on delete cascade,
        added_at integer not null,
        primary key (card_id, lorebook_id)
     ) strict, without rowid;
     create index card_lorebooks_by_lorebook on card_lorebooks (lorebook_id);
     create table chat_lorebook_left_out (
        chat_id integer not null references chats (id) on delete cascade,
        lorebook_id integer not null references lorebooks (id) on delete cascade,
        reference text not null,
        primary key (chat_id, lorebook_id, reference)
     ) strict, without rowid;
     insert into chat_lorebook_left_out select chat_id, lorebook_id, reference from chat_lorebook_off;
     drop table chat_lorebook_off;
     alter table chat_lorebook_left_out rename to chat_lorebook_off;
     create index chat_lorebook_off_by_lorebook on chat_lorebook_off (lorebook_id);",
    // What a chat's character is called in it, for the list of chats, which reads
    // no card: the name the card's version gives it, written when the chat starts
    // and when it is moved to another version. A character of a chat started
    // before has none until the server's start reads it (`chats::name_missing`).
    "alter table chat_characters add column name text;",
    // A card's picture made small for the lists (see `thumbnails`), by the box
    // in pixels it was made to fill. It is made when a list first asks for it
    // and can be made again, so the table may be emptied at any time. A small
    // picture goes with the picture it is of.
    "create table thumbnails (
        blob_id integer not null references blobs (id) on delete cascade,
        width integer not null,
        height integer not null,
        data blob not null,
        primary key (blob_id, width, height)
     ) strict;",
    // Who replies next in a chat of several characters (see `chats::turn`): the
    // chat's turn order, and the character picked by hand to reply in the
    // order's place, which the chat forgets when that character leaves it.
    "alter table chats add column turn_order text not null default 'natural'
        check (turn_order in ('natural', 'list', 'random'));
     alter table chats add column replier_id integer references chat_characters (id) on delete set null;
     create index chats_by_replier on chats (replier_id);",
    // Whether a character of a chat was muted, while there was muting; read
    // by nothing since (see `chats::turn`).
    "alter table chat_characters add column muted integer not null default 0 check (muted in (0, 1));",
    // Which user is this computer's account (see `users`): the one every
    // request acts for until there is a login. It was known by its name,
    // `local`, and is known by this mark from here on, so that it can be
    // renamed; there is at most one.
    "alter table users add column local integer not null default 0 check (local in (0, 1));
     update users set local = 1 where name = 'local';
     create unique index users_local on users (local) where local = 1;",
    // What the user calls a provider whose address is not on the list (see
    // `provider`), empty for none.
    "alter table providers add column name text not null default '';",
    // Model presets: providers under names, each with its key, its model and
    // its values as `providers` keeps them, one of which the user puts in the
    // stored provider's place. The provider it took that place of is kept as a
    // row of its own without a name (`replaced`), for the Undo of that, and no
    // list shows it (see `provider::presets`). A row's number is no other
    // row's later (`autoincrement`): the page names such a row by its number,
    // which must find nothing once the row is gone, not a preset made since.
    "create table presets (
        id integer primary key autoincrement,
        user_id integer not null references users (id) on delete cascade,
        name text not null,
        base_url text not null,
        api_key text not null,
        model text not null,
        sampling text not null,
        provider_name text not null,
        replaced integer not null default 0 check (replaced in (0, 1)),
        created_at integer not null
     ) strict;
     create unique index presets_by_name on presets (user_id, name) where replaced = 0;",
    // A message the user deleted is kept, hidden, until its deletion can no
    // longer be taken back (see `chats::delete_message`): `deleted_from` is the
    // chat's head when it was deleted, and null for a message that is there.
    "alter table messages add column deleted_from integer;
     create index messages_deleted on messages (chat_id) where deleted_from is not null;",
    // The worker model beside the chat model (see `provider`), empty for none;
    // of a preset, only the row kept for an Undo holds one.
    "alter table providers add column worker_model text not null default '';
     alter table presets add column worker_model text not null default '';",
    // A card described by the worker model (see `describe`): one row from the
    // moment it is queued, `state` saying how far it came. `tags` are the
    // classifier's terms as the library shows them, `terms` what is searched
    // for and not shown, `facets` the classification as read. A card's title
    // that the user gave (`title_edited`) is never replaced by a generated
    // one, and `own_tags` are the tags the user wrote, which a description
    // leaves as they are (see `cards`).
    "create table card_descriptions (
        card_id integer primary key references cards (id) on delete cascade,
        state text not null check (state in ('queued', 'described', 'failed', 'refused')),
        version_id integer,
        tags text not null default '[]',
        terms text not null default '',
        facets text not null default '',
        logline text not null default '',
        summary text not null default '',
        reason text not null default '',
        updated_at integer not null
     ) strict;
     alter table cards add column title_edited integer not null default 0 check (title_edited in (0, 1));
     alter table cards add column own_tags text not null default '[]';",
    // A card as the search model read it (see `search`): its vectors, each of
    // a piece of one of its fields, as 4-byte floats, and of which version and
    // by which model they were made. All of it can be made again.
    "create table card_search (
        card_id integer primary key references cards (id) on delete cascade,
        version_id integer not null,
        model text not null,
        read_at integer not null
     ) strict;
     create table card_chunks (
        id integer primary key,
        card_id integer not null references cards (id) on delete cascade,
        field integer not null,
        embedding blob not null
     ) strict;
     create index card_chunks_by_card on card_chunks (card_id);",
];
