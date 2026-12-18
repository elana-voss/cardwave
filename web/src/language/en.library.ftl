### The UI's words in English: the library, the card and the lorebooks (en.ftl's head says how).

## sort-filter (library/sort-filter.ts)

sort-filter-apply = Apply
sort-filter-clear-all = Clear all
sort-filter-sort-by = Sort by
sort-filter-find-a-tag = Find a tag
sort-filter-tags = Tags
sort-filter-tags-every = Characters with every tag you pick show.
sort-filter-no-tags-to-choose = No tags to choose from.

## card-block (card/card-block.ts)

card-untitled = Untitled
card-user-stand-in = Guest
card-block-keep = Keep
card-block-undo = Undo
card-block-show-all = Show all
card-block-restore-this-version = Restore this version
card-block-now = Now
card-block-no-earlier-versions-yet = No earlier versions yet.

## card-box (card/card-box.ts)

card-box-chat-moved-to-trash = Chat moved to Trash.
card-box-move-chat-to-trash = Move chat to Trash
card-box-move-to-trash = Move to Trash
card-box-remove-from-this-card = Remove from this character
card-box-this-characters-own = { " " }· this character's own
card-box-copy-to-library = Copy to library

## card-expressions (card/card-expressions.ts)

card-expressions-add-expressions = Add expressions
card-expressions-expressions-removed-from-this = Expressions removed from this character.

## card-figure (card/card-figure.ts)

card-figure-add-a-3d-figure = Add a 3D figure
card-figure-3d-figure-removed-from = 3D figure removed from this character.
card-figure-for = Used for
card-figure-a-3d-figure-is = A 3D figure is a .vrm, .glb or .fbx file.

## card-languages (card/card-languages.ts)

card-languages-translate-the-card = Translate the character
card-languages-translate = Translate
card-languages-its-lorebook-too = Its lorebook too
card-languages-choose-a-language = Choose a language.

## card-modes (card/card-modes.ts)

card-modes-all-modes = All modes
card-modes-a-text-for-each = A text for each mode
card-modes-mode = Mode
card-modes-the-texts-below-are = The texts below are the ones this mode uses.
card-modes-a-mode-needs-a = A mode needs a name.
card-modes-default = { " " }· default
card-modes-first-default = Roleplay
card-modes-make-default = Make default
card-modes-add-mode = Add a way to chat
card-modes-modes = Modes
card-modes-a-chat-starts-in = A mode is another way this character behaves, with its own texts. A chat starts in the default mode and switches by itself as the story moves.

## card-page (card/card-page.ts)

card-page-card-info = Card info

## card-picture (card/card-picture.ts)

card-picture-card-picture = Character picture
card-picture-card-picture-click-to = Character picture: click to choose a picture, or drop one here
card-picture-card-picture-tap-to = Character picture: tap to choose a picture
card-picture-make-a-picture = Make a picture
card-picture-name-first = Name the character first
card-picture-earlier-pictures = Earlier pictures
card-picture-click-or-drop-a = Click to choose a picture, or drop one here
card-picture-tap-to-choose = Tap to choose a picture
card-picture-drop-to-use-this = Drop to use this picture
card-picture-set-up-an-image = Set up an image model first, in{ " " }
card-picture-settings-models = Settings › Models
card-picture-previous-picture = Previous picture
card-picture-next-picture = Next picture
card-picture-use-this-picture = Use this picture
card-picture-make-another-picture = Draw again from these words
card-picture-write-the-description-again = Let the AI describe the picture again
card-picture-what-the-picture-shows = What the picture shows
card-picture-making-a-picture = Making a picture…
card-picture-the-picture-made = The new picture
card-picture-reading-the-card = Reading the card…
card-picture-no-answer = Your provider didn't answer within 30 seconds. Press “Let the AI describe the picture again” to ask once more.
card-picture-no-earlier-pictures = No earlier pictures.

## card-texts (card/card-texts.ts)

card-texts-add-greeting = Add a first message
card-texts-greeting-deleted-earlier-versions = First message deleted. Its earlier versions (the clock) can bring it back.
card-texts-first-message = First message
card-texts-delete-this-greeting = Delete this first message
card-texts-start-with-this-greeting = Start a chat with this message
card-texts-talkativeness = Talkativeness
card-texts-talkativeness-in-percent-from = Talkativeness, in percent, from 0 to 100
card-texts-creator-notes = Creator notes

## card-tools (card/card-tools.ts)

card-tools-the-card-has-no = The character has no text to change.
card-tools-no-changes = No changes.
card-tools-ai-tools-for-the = AI tools for the character

## held-dialog (card/held-dialog.ts)

held-dialog-from-a-file = From a file…
held-dialog-from-files = From files…

## add-character (library/add-character.ts)

add-character-add-a-character = Add a character
add-character-archived = Archived
add-character-search-characters = Search characters
add-character-name-or-tag = Name or tag
add-character-name-tag-or-about = Name, tag or what it's about
add-character-holds-no-character = This file holds no character to chat with (it may be a lorebook).
add-character-add-to-the-chat = Add to a group chat
add-character-in-the-new-chat = In this chat
add-character-start-chat = Start chat

## card-folder (library/card-folder.ts)

card-folder-change-the-cards-folder = Change the cards folder
card-folder-c-users-you-cards =
    { $system ->
        [linux] /home/you/Cards
       *[other] C:\Users\you\Cards
    }
card-folder-its-card-files-and =
    Its cards, and those in its subfolders, are imported into your library, and so are cards put in it later. { $system ->
        [linux] To get a folder's path on Linux, open it in your file manager and press Ctrl+L: the path shows, ready to copy.
       *[other] To get a folder's path in Windows, right-click it in Explorer and choose Copy as path.
    }
card-folder-use = Use this folder

## importing (library/importing.ts)

importing-imported = Imported
importing-html-title = Remove HTML?
importing-html-cards = { $count ->
    [one] A card you imported holds HTML.
   *[other] { $count } of the cards you imported hold HTML.
}
importing-html-kept = Removing it takes out the tags and comments and keeps their words. The card's earlier version keeps the HTML.
importing-html-remove = Remove HTML
importing-html-keep = Keep
importing-html-failed = The HTML could not be removed from: { $cards }. { $reason }
importing-importing-cards = Importing cards

## library-actions (library/library-actions.ts)

library-actions-add-document = Add a document
library-actions-add-document-sub = The AI reads it in this character's chats
library-actions-favourite = Favourite
library-actions-unarchive = Unarchive
library-actions-archive = Archive
library-actions-in-trash = { " " }· in Trash
library-actions-import-lorebooks-in-the = Import lorebooks into the library…
library-actions-add-lorebook = Add a lorebook
library-actions-add-lorebook-sub = Facts about the world the AI looks up while chatting
library-actions-export = Export
library-actions-export-card = Export as card file

## play-as (card/play-as.ts)

play-as = Play as this character
play-as-done = “{ $name }” is now one of your personas.

## list-screen (library/list-screen.ts)

list-screen-all = All
list-screen-all-but-archived = All but the archived
list-screen-favourites = Favourites
list-screen-show = Show

## persona-form (library/persona-form.ts)

persona-form-none-yet = None yet.
persona-form-remove-from-this-persona = Remove from this persona
persona-form-used-in-every-chat = Facts the AI looks up while you chat as this persona, besides the characters' own lorebooks.
persona-form-add-picture = Add picture
persona-form-description = Description
persona-form-description-hint = What the characters know about you: looks, age, how you speak

## lore-own (card/lore-own.ts)

lore-own-copied-to-the-library = Copied to the library.
lore-own-moved-to-the-library = Moved to the library.
lore-own-move-to-library = Move to library

## lore-tools (lorebook/lore-tools.ts)

lore-tools-ai-tools-for-the = AI tools for the lorebook
lore-tools-into-which-language = Into which language?
lore-tools-every-entry-has-keywords = Every entry has keywords.
lore-tools-no-entry-has-words = No entry has words to change.
lore-tools-ai-change = Proposed by the AI
lore-tools-keywords = Keywords:{ " " }
lore-tools-secondary-keywords = Secondary keywords:{ " " }

## lorebook-dialog (lorebook/lorebook-dialog.ts)

lorebook-dialog-messages-searched = Messages searched
lorebook-dialog-how-many-of-the = How many of the newest messages are searched for keywords. Leave empty for 4.
lorebook-dialog-token-limit = Token limit
lorebook-dialog-the-most-tokens-its = The most tokens its entries may take. Leave empty for no limit.
lorebook-dialog-use-in-every-chat = Use in every chat
lorebook-dialog-every-chat-with-a = Every chat with a character uses it, beside the character's own lorebooks. A chat can still switch it off.

## lorebook-entry (lorebook/lorebook-entry.ts)

lorebook-entry-keywords = Keywords
lorebook-entry-always = Always
lorebook-entry-by-meaning = By meaning
lorebook-entry-keywords-said = Keywords: { $keywords }
lorebook-entry-this-lorebook-has-no = This lorebook has no entries yet.
lorebook-entry-this-lorebook-has-no-2 = This lorebook has no such entry.
lorebook-entry-used-when = Used when
lorebook-entry-entry-name = Entry name
lorebook-entry-name-the-entry = Name the entry
lorebook-entry-delete-entry = Delete entry
lorebook-entry-entry-menu = Entry menu
lorebook-lorebook-menu = Lorebook menu
lorebook-entry-content = Content
lorebook-entry-entry-added = Entry added.
lorebook-entry-the-entry-is-kept = Name it, then write what the AI should know. It is kept once it has a name; leave it empty to make none.
lorebook-entry-how-many-messages-before = 0: after the newest message. 4: four messages back.
lorebook-entry-position = Where the AI reads it
lorebook-entry-secondary-count = How the secondary keywords count
lorebook-entry-a-keyword-alone-is = A keyword alone is then not enough: the secondary keywords must appear too, as chosen above.
lorebook-entry-order = Order
lorebook-entry-entries-with-a-higher = Entries with a higher number come later in what the AI reads, and so weigh more.
lorebook-entry-chance = Chance (%)
lorebook-entry-the-chance-that-the = The chance that the entry is used when it applies.
lorebook-entry-how-many-of-the = How many of the newest messages are searched for the keywords. Leave empty to use the lorebook's.
lorebook-entry-more-settings = More settings

## character (views/character.ts)

character-showcase = Showcase
character-details = Details
character-facts = Facts
character-fields = Fields
character-show-fields = Show fields
character-hide-fields = Hide fields
character-tag = Tag
character-remove-tag = Remove tag {$tag}
character-add-tag = Add tag
character-tags-more = +{ $count } more
character-new-chat-needs = Write a name and a first message to start a chat
character-saved = Saved
character-name-in-the-chat = Name in the chat
character-name-line = Name in the chat: { $name }
character-name = the title character
character-creator = Creator
character-add-creator = Add creator
character-modes = Modes…
character-add-mode = Add a way to chat…
character-add-mode-sub = Other texts for another kind of chat, such as a story
character-translate = Translate…
character-translate-card = Translate the character…
character-discard-card = Discard character
character-card-menu = Character menu
character-title = Title
character-click-to-edit = Click to edit
character-name-the-card = Name the character
character-summary = One-line summary for the library
character-this-card-is-in = This character is in the Trash.{ " " }
character-more-texts = More texts
card-new-help = Or let the AI help
card-new-generate-sub = Pick a few traits; the AI writes the character, its story and first message.
card-new-together-sub = Answer a few questions about what you want; the AI writes the character from them.
character-describing = The AI is describing the character…

## library (views/library.ts)

library-list = List
library-gallery = Gallery
library-discovery = Discovery
library-by-need = By need
library-posters = Posters
library-i-need = I need…
library-need-hint = Pick one or more. Characters with any of them show.
library-need-clear = Clear
library-need-sorts = By need orders the characters by how well they fit.
library-need-none = The AI reads your characters to sort them by what you may need. They show here once it has.
library-need-reading = The AI is reading your characters · { $read } of { $of }
library-date-added = Date added
library-last-chat = Last chat
library-chatted = Chatted { $when }
library-continue-chat = Continue chat

## lorebook (views/lorebook.ts)

lorebook-lorebook-settings = Lorebook settings
lorebook-entry = Entry
lorebook-entries = Entries
lorebook-new-entry = New entry
lorebook-find-an-entry = Find an entry
lorebook-on = Used
lorebook-this-cards-own = · this character's own
lorebook-use-this-entry = Use this entry

## lorebooks (views/lorebooks.ts)

lorebooks-name-description-or-entry = Name, description or entry
lorebooks-in-every-chat = In every chat

## personas (views/personas.ts)

personas-name-or-description = Find a persona
personas-new-chats-start-without = New chats start without a persona.
personas-remove-as-default = Remove as default
personas-set-as-default = Set as default

## card-box (card/card-box.ts)

card-box-expressions = Expressions
card-box-3d-figure = 3D figure
card-box-none-the-companion-shows = None yet · Cardwave’s own figure stands in for the character
card-box-expressions-none = None yet · the chat shows the character’s picture
card-box-this-cards-chats = This character's chats
card-pictures = Pictures from chats
card-pictures-all-chats = All chats
card-pictures-from = From { $chat }
card-pictures-picture-from = Picture from { $chat }, { $when }
card-pictures-newer = Newer picture
card-pictures-older = Older picture
card-pictures-show-all = Show all pictures

## importing (library/importing.ts)

importing-why = Why?
importing-prompts-done = { $failed ->
    [0] { $count } prompts imported
   *[other] { $count } prompts: { $imported } imported, { $failed } failed
}

## lorebook-entry (lorebook/lorebook-entry.ts)

lorebook-entry-add-a-keyword = Add a keyword, then Enter
lorebook-entry-by-meaning-used-when = By meaning: used when the chat is about the same thing, even without the keywords. Needs the search model (Settings › Models); without it the keywords decide.
lorebook-entry-secondary-keywords = Secondary keywords
lorebook-entry-known-by = Known by
lorebook-entry-not-known-by = Not known by
lorebook-entry-known-by-hint = Leave empty for everyone.
lorebook-entry-add-a-character = Add a character
lorebook-entry-not-in-your-library = Not in your library
lorebook-entry-also-by-tag = Also by tag: { $tags }
lorebook-entry-where-the-ai-reads = Where the AI reads the entry: with the character's own texts, or between the chat's messages.
lorebook-entry-case-sensitive = Match capital letters
lorebook-entry-whole-words = Match whole words only

## character (views/character.ts)

character-example-dialogue = Example dialogue

## lorebooks (views/lorebooks.ts)

lorebooks-search-lorebooks = Search lorebooks
lorebooks-couldnt-load = Couldn't load your lorebooks.

## personas (views/personas.ts)

personas-search-personas = Search personas
personas-couldnt-load = Couldn't load your personas.

## list-screen, what an empty list says (library/list-screen.ts)

list-screen-none-match = No { $many }{ $having } match “{ $q }”.
list-screen-no-favorites-having = No favourites{ $having }.
list-screen-no-favorites = No favourites yet.
list-screen-none-archived = No archived { $many }{ $having }.
list-screen-all-archived = All your { $many }{ $having } are archived.
list-screen-none-having = No { $many }{ $having }.
list-screen-last-seen = { $about }: { $at }
list-screen-chats = chats
list-screen-lorebooks = lorebooks
list-screen-personas = personas
list-screen-prompts = prompts

sort-filter-sort-and-filter = Sort and filter
sort-filter-sort = Sort
sort-filter-tags-chosen = { $count ->
    [one] 1 tag chosen
   *[other] { $count } tags chosen
}
sort-filter-by = by { $order }
sort-filter-name-chosen = { $name }: { $chosen }
sort-filter-no-tags-match = No tags match “{ $typed }”.

card-folder-none = Card files in a folder and its subfolders, imported into your library

library-actions-document-added = “{ $name }” added to { $to }.
library-actions-kind-pdf = PDF
library-actions-kind-word = Word
library-actions-kind-markdown = Markdown
library-actions-kind-text = Text
library-actions-done-archived = “{ $title }” archived: find it under Show › Archived.
library-actions-done-unarchived = “{ $title }” unarchived.
library-actions-done-trashed = “{ $title }” moved to Trash.
library-actions-exported = { $what } exported.
library-actions-exported-to = { $what } exported to { $folder }.
library-actions-exported-alone = { $what } exported with { $alone } only: a card file holds one character.
library-actions-exported-to-alone = { $what } exported to { $folder } with { $alone } only: a card file holds one character.
library-actions-quoted = “{ $name }”

## The library's characters (views/library.ts)

library-with-tags = { " " }with the { $count ->
    [one] tag
   *[other] tags
} { $named }
library-characters = characters
library-with-needs = { " " }for the needs you picked
library-no-cards = No characters yet. Make one, or import a character card (a PNG or JSON file from a card website or another chat app).
library-couldnt-load = Couldn't load your characters.
library-as = as { $names }

## add-character (library/add-character.ts)

add-character-the-library-has-no = The library has no characters yet.
add-character-in-this-chat = In this chat
add-character-added = Added
add-character-add-to-the-chat-2 = Add { $title } to a group chat
add-character-chat-with = Chat with { $title }
add-character-add = Add { $title }
add-character-remove = Remove { $name }
add-character-with = Chat with
add-character-change = Change

## importing (library/importing.ts)

importing-importing = Importing { $some }
importing-imported-2 = { $some } imported{ $lost }
importing-of = { $imported } of { $count }{ $lost }
importing-brings-a-lorebook = Brings a lorebook: { $name }
importing-in-the-library-as = In the library as “{ $made }”
importing-importing-2 = Importing…
importing-the-lorebook-is-in = The lorebook is in the library as “{ $copy }”.
importing-looking-for-card-files = Looking for card files…
importing-importing-3 = Importing { $cards }
importing-imported-3 = { $cards } imported{ $had }{ $lost }
importing-failed = { " " }· { $failed } failed
importing-failed-2 = { " " }· { $count } failed
importing-already-in-the-library = { " " }· { $skipped } already in the library
importing-some = { $kind ->
    [card] { $count ->
        [0] No cards
        [one] 1 card
       *[other] { $count } cards
    }
    [lorebook] { $count ->
        [0] No lorebooks
        [one] 1 lorebook
       *[other] { $count } lorebooks
    }
    [prompt] { $count ->
        [0] No prompts
        [one] 1 prompt
       *[other] { $count } prompts
    }
   *[file] { $count ->
        [0] No files
        [one] 1 file
       *[other] { $count } files
    }
}
importing-one = “{ $title }” imported.
importing-open = Open
importing-one-with-lorebook = “{ $title }” imported. It brings the lorebook “{ $name }”.
importing-done-of = { $done } of { $found }{ $lost }

## personas (views/personas.ts)

personas-no-personas-yet-a = No personas yet. A persona is who you are in a chat: a name and a description.
personas-added = “{ $name }” added.
personas-new-chats-start-as = New chats start as “{ $name }”.

## persona-form (library/persona-form.ts)

persona-form-remove-from-this-persona-2 = Remove { $name } from this persona

## character (views/character.ts)

character-edited = edited { $day }
character-continue-chat = Continue chat
character-rating-sfw = For everyone
character-rating-suggestive = Suggestive
character-rating-nsfw = For adults
character-rating-nsfw-extreme = For adults, extreme
character-by-2 = by { $creator }
character-tokens = { $count ->
    [one] { $shown } token
   *[other] { $shown } tokens
}

## card-page (card/card-page.ts)

card-page-scenario = Scenario
card-page-instructions-for-the-ai = Instructions for the AI
card-page-instructions-after-the-chat = Closing instructions
card-page-the-description = who the character is: looks, past, situation
card-page-the-personality = how the character thinks, talks and acts
card-page-the-scenario = where and when the chat begins
card-page-example-dialogue = a few lines that show how the character talks
card-page-the-system-prompt = instructions the AI follows in every chat
card-page-instructions-after-the-chat-2 = instructions the AI reads after the latest messages

## card-box (card/card-box.ts)

card-box-show-all = Show all { $count }: { $key }
card-box-chat-ago = { " " }· { $ago }
card-box-copied-to-the-library = Copied to the library as “{ $name }”.
card-box-remove-from-this-card-2 = Remove { $name } from this character
card-box-copy-to-library-2 = Copy { $name } to library

## card-block (card/card-block.ts)

card-block-changed-as-asked = Changed as asked
card-block-earlier-versions-of = Earlier versions of { $label }
card-block-ai-tools-for = AI tools for { $label }
card-block-empty-click-to-write = Empty · { $what }
card-block-change-said = { $said } · { $counted }
card-block-deleted-greeting = Deleted first message
card-block-changes = { $count ->
    [0] no changes
    [one] 1 change
   *[other] { $count } changes
}
card-block-translate-from = Translate from { $from }
card-block-version-of = Version of { $when }
card-block-deleted-greeting-of = Deleted first message of { $when }
card-block-translated-into = Translated into { $given }

## art (art.ts)

art-is-not-a-png = “{ $name }” is not a PNG, JPEG or WebP picture. Choose another file.
art-cannot-be-read-as = “{ $name }” cannot be read as a picture. Choose another file.
art-cannot-be-made-a = “{ $name }” cannot be used as a picture. Choose another file.

## card-text (card/card-text.ts)

card-text-improve-the-prose = Improve the writing
card-text-improving-the-prose = Improving the writing…
card-text-fix-grammar-and-spelling = Fix grammar and spelling
card-text-fixing-grammar-and-spelling = Fixing grammar and spelling…
card-text-make-it-shorter = Make it shorter
card-text-making-it-shorter = Making it shorter…
card-text-make-it-longer = Make it longer
card-text-making-it-longer = Making it longer…
card-text-translating = Translating…
card-text-ask-for-a-change = Ask for a change…
card-text-changing-it = Changing it…
card-text-what-should-change = What should change?
card-text-edited-by-you = Edited by you
card-text-restored = Restored
card-text-translated = Translated
card-text-html-removed = HTML removed

## card-texts (card/card-texts.ts)

card-texts-greeting-at = { $at } / { $count }
card-texts-the-first-message = the message that starts a chat
card-texts-first-message-empty = Empty · the first message; *stars* make the narration italic
card-texts-the-greeting = another message a chat can start with
card-texts-notes-for-those-who = notes for people who use this character; the AI does not read them
card-texts-previous-greeting = Previous first message
card-texts-next-greeting = Next first message
card-texts-talkativeness-said = { $percent } % · how readily the character replies in a chat of several where a random one replies
card-texts-note = Note
card-texts-the-note = the note

## card-languages (card/card-languages.ts)

card-languages-original = Original
card-languages-texts = { $count ->
    [one] 1 text
   *[other] { $count } texts
}
card-languages-translating-into = Translating into { $name }: { $doing }…
card-languages-first-message = First message { $at }
card-languages-of = { $ready } of { $texts }
card-languages-translated-into-keep-the = Translated into { $name }: { $texts }{ $entries }. Keep the translation, or undo it.
card-languages-numbered = { $name } { $at }
card-languages-its-lorebook = its lorebook
card-languages-and-entries = { " " }and { $count ->
    [one] 1 lorebook entry
   *[other] { $count } lorebook entries
}

## card-tools (card/card-tools.ts)

card-tools-of-texts = { $working } · { $done } of { $count } texts

## held-dialog (card/held-dialog.ts)

held-dialog-cards = { $count ->
    [0] used by no character
    [one] used by 1 character
   *[other] used by { $count } characters
}
held-dialog-added-to = “{ $name }” added to { $addedTo }.
held-dialog-item-about = { $about } · { $usedBy }
held-dialog-this-card = this character

## card-picture (card/card-picture.ts)

card-picture-from-a-file = From a file
card-picture-made = Made by the AI
card-picture-of = { $at } of { $count }
card-picture-drawn-by = Drawn by { $provider }. The AI read the card and wrote these words; change any word, then draw again.
card-picture-drawn-here = Drawn by a program on this computer. The AI read the card and wrote these words; change any word, then draw again.
card-picture-in-use = In use
card-picture-tile = { $came } · { $on }

## card-expressions (card/card-expressions.ts)

card-expressions-moods = { $count ->
    [one] 1 expression
   *[other] { $count } expressions
}
card-expressions-pack-moods = { " " }· { $moodCount }
card-expressions-search-packs = Search sets
card-expressions-no-expression-packs-yet = No expressions yet: pictures of the character's moods, which the chat shows to match each reply. Add a set from files: a zip file (a packed folder) or the pictures of a folder, each named by its mood in English (joy.png, anger.png). The moods: admiration, amusement, anger, annoyance, approval, caring, confusion, curiosity, desire, disappointment, disapproval, disgust, embarrassment, excitement, fear, gratitude, grief, joy, love, nervousness, optimism, pride, realization, relief, remorse, sadness, surprise, and neutral, shown where a mood has no picture.

## card-figure (card/card-figure.ts)

card-figure-3d-figure-removed-from-2 = 3D figure removed from { $mode }.
card-figure-remove-from = Remove { $name } from { $mode }
card-figure-search-figures = Search figures
card-figure-no-3d-figures-yet = No 3D figures yet. Add one from a file: a 3D model of a person that can move (a .vrm file, as VRoid Studio makes; also .glb or .fbx).
card-figure-in = { " " }· in { $mode }
card-figure-by = { " " }· by { $maker }
card-figure-made-by = by { $maker }
card-figure-the-card = The character
card-figure-what = The figure the character appears as in the companion window.

## card-modes (card/card-modes.ts)

card-modes-modes-of = Modes of { $label }: { $modeTag }
card-modes-only = { $one } only
card-modes-adds-an-empty-for = Adds an empty { $label } that only { $join } uses, beside this one
card-modes-the-card-has-a = The character has a mode “{ $typed }” already.
card-modes-rename-mode = Rename mode

## modes (card/modes.ts)

modes-pictures = Pictures
modes-let-the-ai-write = Let the AI write tools
modes-coding-tasks = Coding tasks
modes-group-chat-greeting = Group chat greeting
modes-automatic = { $mode } · automatic
modes-group-chat-greeting-2 = Group chat greeting { $at }
modes-note = { $depth ->
    [one] Note, 1 message back
   *[other] Note, { $depth } messages back
}

## lorebooks (views/lorebooks.ts)

lorebooks-no-lorebooks-yet-make = No lorebooks yet. Make one, or import a lorebook file (SillyTavern world info, .json). A chat takes one along by Chat options › Add a lorebook.
lorebooks-entries = { $count ->
    [one] 1 entry
   *[other] { $count } entries
}
lorebooks-entries-named = { $count ->
    [one] 1 entry: { $names }
   *[other] { $count } entries: { $names }
}
lorebooks-no-entries = No entries yet
lorebooks-in = in { $title }
lorebooks-used-by = Used by { $names }
lorebooks-in-chats = { $count ->
    [one] In 1 chat
   *[other] In { $count } chats
}
lorebooks-used-by-in-chats = Used by { $names } · { $count ->
    [one] in 1 chat
   *[other] in { $count } chats
}
lorebooks-not-used = Not used yet
prompts-default = Default
prompts-default-line = The card's own texts in their usual order · every card without a prompt goes by it
prompt-card-about = What the AI is given in this character's chats, and in what order
prompt-open = Open “{ $name }”
prompts-entries-on = { $on } of { $count } entries on
prompts-used-by = { $count ->
    [0] used by no card
    [one] used by 1 card
   *[other] used by { $count } cards
}
prompts-delete-ask = Delete “{ $name }”?
prompts-delete-ask-cards = Delete “{ $name }”? { $count ->
    [one] Its card goes by Default from then on.
   *[other] Its { $count } cards go by Default from then on.
}
prompts-deleted = “{ $name }” deleted.
prompts-only-default = Import SillyTavern presets, a JSON file each, several at once, or make your own.
prompts-couldnt-load = Couldn't load your prompts.
prompts-search = Search prompts
prompts-name-or-entry = Name or entry
prompts-prefer-prompt = Prefer the card's instructions for the AI
prompts-prefer-instructions = Prefer the card's closing instructions
prompts-prefer-hint = Where a card has them, they take the place of the prompt's
prompts-came = { $count ->
    [one] 1 entry
   *[other] { $count } entries
} · { $on } on
prompts-renamed = Imported as “{ $name }”: “{ $taken }” was taken
prompts-refused-text-completion = This is a text completion preset; only chat completion presets have entries.
prompts-refused-not-a-preset = Not a SillyTavern preset
prompts-refused-broken = The file could not be read
prompt-entry = Entry
prompt-entries-label = Entries
prompt-entries = Entries · { $on } of { $all } on
prompt-entries-all = Entries · { $all }
prompt-new-entry = New entry
prompt-find-entry = Find an entry
prompt-no-entry-found = No entry matches
prompt-head-entry = Entry, in the order the AI reads them
prompt-on = On
prompt-off = Off
prompt-drag = Drag to move
prompt-default-meta = Every card without a prompt
prompt-default-line = Default can't be changed. Duplicate it to make your own.
prompt-name = Prompt's name
prompt-rename = Rename
prompt-gone = This prompt no longer exists.
prompt-entry-gone = This entry was deleted elsewhere, so your change to it was not saved.
prompt-entry-name = Entry name
prompt-entry-menu = Entry menu
prompt-delete-entry = Delete entry
prompt-main = Instructions for the AI
prompt-post-history = Closing instructions
prompt-special-about = Every prompt has it; it can be emptied and switched off, not deleted.
prompt-role-system = System
prompt-role-user = You
prompt-role-assistant = AI
prompt-said-as = Said as
prompt-where = Where
prompt-in-place = In its place
prompt-in-chat = In the chat
prompt-where-hint = In its place: where it stands in the list. In the chat: between the chat's messages, as many back as set below.
prompt-messages-back = Messages back
prompt-messages-back-hint = 0: after the newest message. 4: four messages back.
prompt-text = Text
prompt-empty = Empty · the AI is told nothing here
prompt-empty-special = Empty · the AI is told nothing here, unless the card has instructions of its own
prompt-card-may-replace = Card may replace this
prompt-may-replace-main = A card's own instructions for the AI take this text's place, while “Prefer the card's instructions for the AI” is on
prompt-may-replace-post = A card's own closing instructions take this text's place, while “Prefer the card's closing instructions” is on
prompt-off-main = Off for every prompt: “Prefer the card's instructions for the AI” is off
prompt-off-post = Off for every prompt: “Prefer the card's closing instructions” is off
prompt-from-card = From the card
prompt-from-persona = From your persona
prompt-from-lorebooks = From the lorebooks
prompt-from-chat = The chat's messages
prompt-slot-description = Description
prompt-slot-personality = Personality
prompt-slot-scenario = Scenario
prompt-slot-persona = Persona
prompt-slot-lorebook = Lorebooks
prompt-slot-examples = Dialogue examples
prompt-slot-chat = Chat
prompt-slot-description-about = The card's description, as written on its page.
prompt-slot-personality-about = The card's personality, as written on its page.
prompt-slot-scenario-about = The card's scenario, as written on its page.
prompt-slot-examples-about = The card's dialogue examples, as written on its page.
prompt-slot-persona-about = The persona you chat as, as written on its page.
prompt-slot-lorebook-about = The lorebooks' entries the latest messages call up.
prompt-slot-chat-about = The chat's messages, the latest last.
prompt-line-special = { $role } · card may replace
prompt-line-in-place = { $role } · in its place
prompt-line-back = { $role } · { $count ->
    [one] { $count } message back
   *[other] { $count } messages back
}

## lorebook (views/lorebook.ts)

lorebook-entries-2 = Entries · { $count }
lorebook-on-2 = { $label } on
lorebook-no-entries-yet = No entries yet.
lorebook-no-entry-found = No entry found.

## entry (lorebook/entry.ts)

entry-no-keywords = No keywords
entry-remove = Remove { $key }

## lore-own (card/lore-own.ts)

lore-own-a-separate-lorebook-to = A separate lorebook to use elsewhere. This character keeps its own.
lore-own-one-lorebook-in-the = One lorebook in the library, still used by this character. Edits apply everywhere it's used.

## lore-tools (lorebook/lore-tools.ts)

lore-tools-write-missing-keywords = Write missing keywords
lore-tools-writing-missing-keywords = Writing missing keywords…
lore-tools-fix-grammar-in-every = Fix grammar in every entry
lore-tools-fixing-grammar-in-every = Fixing grammar in every entry…
lore-tools-translate-the-lorebook = Translate the lorebook…
lore-tools-translating-the-lorebook = Translating the lorebook…
lore-tools-working = { $working } · { $many }
lore-tools-keywords-written = Keywords written
lore-tools-grammar-fixed = Grammar fixed
lore-tools-translated-into = Translated into { $given }

## lorebook-entry (lorebook/lorebook-entry.ts)

lorebook-entry-any-of-these = any of these
lorebook-entry-all-of-these = all of these
lorebook-entry-none-of-these = none of these
lorebook-entry-not-all-of-these = not all of these together
lorebook-entry-what-the-ai-is = what the AI is told when the entry is used
lorebook-entry-with-the-character = With the character
lorebook-entry-at-depth-in-the = At depth in the chat
lorebook-entry-entry-deleted = Entry “{ $label }” deleted.
lorebook-entry-ai-change = Proposed by the AI · { $said }
lorebook-entry-about = lorebook entry
# What an import says of a file it took with a flaw (ImportNote's codes).
import-note-asset = file
import-note-entries-not-a-list = the lorebook's entries could not be read; the lorebook was left out
import-note-outlet-entries-off = lorebook entries for an outlet were imported switched off ({ $count })
import-note-asset-only-linked = the { $kind } "{ $name }" is only linked, not part of the card; it was not downloaded
import-note-asset-unreadable = the { $kind } "{ $name }" could not be read and was left out
import-note-unlisted-files = extra files inside the card were left out ({ $count })
import-note-first-character-kept = Only its first character, “{ $name }”, was kept: Cardwave keeps one character per card.
import-note-misplaced = { $kind } stands in the wrong part of the card ({ $file })
import-note-dangling = { $owner } refers to “{ $reference }”, which the card does not hold
import-note-unknown-placeholder = { $owner } holds a placeholder Cardwave does not know: { $placeholder }
import-note-missing-asset = { $owner } names the file “{ $file }”, which the card does not hold
