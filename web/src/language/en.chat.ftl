

## card-block (card/card-block.ts)

card-block-text = { $madeBy } · { $under }

## coding (chat/coding.ts)

coding-the-team = The AI team
coding-open-task = Open coding task
coding-undo-all = Undo all
coding-put-the-folder-back = Put the folder back as it was before the task?
coding-add-an-export-of = Add an export of chats as Markdown, with a test.
coding-c-users-you-projects =
    { $system ->
        [linux] /home/you/Projects/app
       *[other] C:\Users\you\Projects\app
    }
coding-start-a-coding-task = Start a coding task
coding-start = Start
coding-goal = Goal
coding-a-checkpoint-is-kept = Cardwave keeps a copy of the folder before every step, so each step can be undone.

## composer (chat/composer.ts)

composer-whoever-is-named-replies = Whoever is named replies
composer-the-character-named-in = The character named in the newest messages replies, and where none is named, one of the others by chance.
composer-each-replies-in-turn = Each replies in turn
composer-the-characters-reply-one = The characters reply one after the other, in the order the side panel lists them.
composer-a-random-one-replies = A random one replies
composer-one-of-the-characters = One of the characters replies by chance, and not the one who spoke last.
composer-keep-replying-by-themselves = Characters keep talking by themselves
composer-write-for-me = Write for me
composer-uses-what-you-typed = The AI writes your message; what you typed guides it and is not sent.
composer-improve = Improve my message
composer-rewrites-what-you-typed = Rewrites what you typed
composer-attach-picture-or-document = Attach picture or document
composer-ai-draws-a-picture = The AI draws a picture for the chat; what you typed guides it
composer-joins-this-chat = Another character joins this chat
composer-add-or-write = Attach, or let the AI write
composer-message = Message
composer-send = Send
composer-writing-your-message = Writing your message…
composer-who-replies = Who replies: { $says }
composer-writes-every-reply = { $name } writes every reply.
composer-who-replies-group = Who replies
composer-joined-the-chat = { $name } joined the chat.
composer-message-improved = Message improved.
composer-message-written-for-you = Message written for you.
composer-message-2 = Message { $whom }
composer-replies = { $name } replies
composer-remove-the-quote = Remove the quote
composer-write-a-message-to-go = Write a message to go with the quote

## dictate (chat/dictate.ts)

dictate-dictate = Dictate
mic-none = No microphone was found: plug one in, then try again.
mic-not-allowed-desktop = Cardwave may not use the microphone: allow it in your computer's privacy settings, under Microphone.
mic-not-allowed-browser = This page may not use the microphone: allow it in the browser's settings for this site.
mic-not-started = The microphone could not be started: close any other program that uses it, then try again.
mic-not-offered = The browser offers no microphone at this address: use one on the computer Cardwave runs on.
dictate-dictation-failed = Dictation failed: { $reason }. Try again.
dictate-writing-what-was-said = Writing what was said…
dictate-nothing-was-heard = Nothing was heard.
dictate-stop-dictating = Stop dictating

## header (chat/header.ts)

header-chat-title = Chat title
header-the-title-was-not = The title was not saved: { $reason }. Try again.
header-automatic = Automatic
header-automatic-sub = Picks one of the modes below from what you write
header-new-chat-with-these = New chat with these characters
header-new-chat-with = New chat with { $name }
header-add-to-favourites = Add to Favourites
header-remove-from-favourites = Remove from Favourites
header-chat-options = Chat options
header-with = with { $join }

## messages (chat/messages.ts)

messages-ai = AI
messages-you-2 = You
messages-writing = Writing…
messages-message-and-the-after = Deleted the message and the { $after } after it.
messages-message-deleted = Message deleted.
messages-branch-from-here = Try another way from here
messages-edit-message = Edit message
messages-quote = Quote
messages-stop-reading = Stop reading
messages-read-aloud = Read aloud
messages-message-options = Message options
messages-previous-version = Previous version
messages-next-version = Next version
messages-write-again = Write again
messages-continue-reply = Continue this reply
messages-version-of = Version { $at } of { $count }
messages-delete-versions = Delete, with all its versions ({ $count })
messages-delete-version = Delete this version
messages-continue-uses-what-you = Continue this reply · the words in the field steer it
messages-generate-reply = Generate reply

## narration (narration.ts)

narration-show-pictures-from-the = Show pictures from the web
narration-a-picture-from-another = A picture from another website is hidden: loading it tells that website the chat was opened.
narration-you-can-change-this = You can change this in Settings › Appearance at any time.

## panel (chat/panel.ts)

panel-in-trash = { " " }(in Trash)
panel-remove-from-this-chat = Remove from this chat
panel-chat-details = Chat details
panel-in-trash-locked = In the Trash: restore the chat to change it.
nodes-part = Story director
nodes-dial = Strength
nodes-dial-off = Off
nodes-dial-gentle = Gentle
nodes-dial-balanced = Balanced
nodes-dial-bold = Bold
nodes-dial-total-chaos = Total chaos
nodes-rhythm = How often it runs
nodes-rhythm-every1 = Every reply
nodes-rhythm-every2 = Every 2nd reply
nodes-rhythm-every3 = Every 3rd reply
nodes-rhythm-every5 = Every 5th reply
nodes-show = Show what it does
nodes-none = No story director state yet: the next reply sets it up.
nodes-turn = Turn { $turn }
nodes-goal = Goal: { $goal }
nodes-phase = Phase: { $phase }
nodes-scene = Scene: { $place }, { $time }; present: { $present }
nodes-characters = Characters
nodes-pool = Pool
nodes-node = { $kind } · chance { $chance } · wait { $wait } · lasts { $lifetime } · quiet through { $quiet }
nodes-holds = holds now
nodes-holds-not = does not hold
nodes-record = That turn
nodes-roll = Roll at likelihood { $likelihood } (rate { $rate }, pressure { $pressure }): { $won ->
    [yes] won
    [no] lost
   *[other] { $won }
}
nodes-roll-second = Second roll at likelihood { $likelihood }: { $won ->
    [yes] won
    [no] lost
   *[other] { $won }
}
nodes-ready = Ready: { $nodes }
nodes-ready-none = Ready: none
nodes-drawn = Drawn: { $node }
nodes-drawn-none = Drawn: none
nodes-fired = Fired: { $nodes }
nodes-effects = { $node } changed: { $changes }
nodes-effects-none = { $node } changed nothing
nodes-effect-know = knows { $topic }: { $value } (sure { $sure })
nodes-effect-flag = flag { $name }: { $value }
nodes-effect-event = event log: { $line }
nodes-effect-goal = goal: { $goal }
nodes-effect-phase = phase: { $phase }
nodes-effect-scene = the scene changes
nodes-phase-ended = The phase ended
nodes-scene-ended = The scene changed
nodes-follow-ups = Follow-ups entered: { $nodes }
nodes-pushed-out = Pushed out: { $nodes }
nodes-not-applied = Not applied: { $changes }
nodes-dropped-no-character = { $character } is not in the chat
nodes-dropped-locked = { $emotion } is locked
nodes-dropped-flags-full = flag { $name }: no room for a new flag
nodes-block = The block as sent
nodes-block-none = None was sent
nodes-answer = The director's answer
nodes-not-due = Not due this turn
nodes-setup-run = The setup run
nodes-outcome = { $outcome ->
    [ran] It ran
    [failed] It failed: the call failed
    [timed_out] It failed: it timed out
    [unreadable] It failed: its answer could not be read
    [cut] It failed: its answer was cut off
    [played_again] Played again: the answer kept
   *[other] { $outcome }
}
nodes-unread = Why it could not be read: { $why ->
    [no_object] it holds no JSON object
    [not_json] its object is not valid JSON
   *[other] { $why }
}
nodes-verdict = { $verdict ->
    [mended] mended
    [refused] refused
    [dropped] dropped
    [cut] cut
   *[other] { $verdict }
}
nodes-why = { $code ->
    [not_a_part] no answer holds this part
    [not_a_list] not a list
    [not_a_text] not a text
    [not_true_or_false] neither true nor false
    [not_an_object] not an object
    [unreadable] its form could not be read
    [not_a_phase] not a phase
    [not_a_time_of_day] not a time of day
    [not_in_pool] no node of the pool has this name
    [no_text] it has no text
    [condition_not_a_text] its condition is not a text
    [not_a_value] no value a node can change
    [not_a_flag] no flag of the chat or of a character
    [unknown_name] it names something no condition can read
    [no_character] it names a character not in the chat
    [bad_name] a name too long or with signs other than letters, digits and underscores
    [condition_unreadable] its condition could not be read
    [usual_taken] unreadable: the usual value taken
    [limited] set to its nearest limit, or raised by a rule
    [unknown_word] a word not among its own: the usual value taken
    [name_missing_or_taken] its name missing or taken: one given
    [scene_change_at_gentle] a change of scene, left out at { nodes-dial-gentle }
    [over_follow_ups] past the most follow-ups a node carries
    [follow_up_of_follow_up] a follow-up below a follow-up's own follow-up
    [wrong_type] an effect of the wrong type
   *[other] { $code }
}
nodes-left = { $why ->
    [over_count] past the number of nodes that holds
    [over_drop] past the most names to drop
    [not_asked] not asked of this run
    [quoted] it held a quotation mark
    [line_too_soon] a line was shown on one of the two turns before
    [repeated] a name to drop given again
   *[other] { $why }
}
nodes-no-answer = None kept
nodes-start-over = Start over
nodes-start-over-ask = Clear the story director's state on every branch of this chat? This cannot be undone.
panel-as-an-assistant = Personality as an assistant
panel-kept-with-the-character = Kept with the character, for every chat with this character.
panel-memory = Memory
panel-move-up = Move up
panel-move-down = Move down
panel-in-speaking-order = In speaking order
panel-options-for = Options for { $name }
panel-user = { card-user-stand-in }
panel-new-persona = New persona…
panel-not-used-this-model = Not used: this model decides its own reply length
panel-not-used-while-a = Not used while the AI uses tools
panel-very-short = Very short
panel-short = Short
panel-medium = Medium
panel-long = Long
panel-very-long = Very long
panel-pause-between-replies = Pause between replies
panel-seconds-when-they-reply = In seconds; only while the characters talk by themselves
panel-replies-in-a-row = Replies in a row
panel-by-themselves-then-they = By themselves, then they stop
panel-reply-length = Reply length
panel-small-tools-then-kept = The AI may write itself small programs to look things up or work things out; they stay usable in every chat
panel-the-characters-bring-none = The characters bring no lorebook.
panel-restore = Restore
panel-put-back-2 = Put { $name } back
panel-left-out = Not used in this chat
panel-in-trash-2 = In Trash
panel-used-in-last-reply = Used in last reply
panel-used-in-this-reply = Used in this reply
panel-memorized-from-last-reply = Memorized from last reply
panel-memorized-from-this-reply = Memorized from this reply
panel-tools-used = Tools used
panel-lorebook-entries = Lorebook entries
panel-memories = Memories
panel-group-count = { $name } · { $count }
panel-show-all = Show all
panel-show-fewer = Show fewer
panel-call-not-allowed = not allowed
panel-call-failed = failed
panel-call-stopped = stopped
panel-tool-dice = Dice
panel-tool-names = Name for a new character
panel-tool-web-search = Web search
panel-tool-read-web-page = Web page
panel-tool-list-files = List files
panel-tool-read-file = Read file
panel-tool-write-file = Write file
panel-tool-run-command = Run command
panel-tool-coding-task = Coding task
panel-tool-make-picture = Make picture
panel-tool-make-tool = Make tool
panel-tool-cardwave = Cardwave
panel-tool-cardwave-help = Cardwave help
panel-this-character-has-no = This character has no picture.
panel-show-portrait = Show the character's picture
panel-add-lorebook-to-chat = Add a lorebook to this chat
panel-portrait-beside = Beside the chat
panel-remove-from-this-chat-2 = Remove { $name } from this chat
panel-remove-lorebook-from-this = Remove lorebook { $name } from this chat

## pictures (chat/pictures.ts)

pictures-open-the-picture = Open the picture
pictures-change-prompt = Edit description
pictures-save-picture = Save picture
pictures-picture-options = Picture options
pictures-prompt = Description
pictures-make-again = Make again

## split (chat/split.ts)

split-open-card-page = Open character page
split-hide-card-editor = Hide character page
split-card-editor = Character page
split-changes-are-used-from = Changes are used from the next reply
split-this-card-is-in = This character is in the Trash.

## stats (chat/stats.ts)

stats-chat-history = Earlier messages
stats-story-director = Story director
stats-reply-statistics = About this reply
stats-context-used = How much of what the AI can read is used
stats-sent-to-the-ai = Sent to the AI · { $count } tokens
stats-in-all = { $seconds } in all
stats-to-the-first-word = { $seconds } to the first word · { $all }

## talk (chat/talk.ts)

talk-the-characters-stopped-after = The characters stopped after { $asked } replies.
talk-go-on = Go on

## title (chat-title.ts)

title-new-chat = New chat

## chat (companion/chat.ts)

chat-open-in-cardwave = Open in Cardwave
chat-compact-chat = Chat with your companion
chat-read-replies-aloud = Read replies aloud
chat-reading-start = Earlier messages are no longer sent to the AI
chat-no-voice = No voice set up: choose one in Settings › Voices
chat-the-card-has-no = This card has no character to chat with. Choose another with Change character.
chat-message = Message { $name }

## main (companion/main.ts)

main-open-chat = Open chat
main-figure-hint = Double-click to chat, right-click for more
main-walk-around = Walk around
main-sit-still = Sit still
main-change-character = Change character
main-hide-until-tomorrow = Hide until tomorrow
main-quit-companion = Close companion

## dialogs (dialogs.ts)

dialogs-folder-on-this-computer = Folder on this computer

## dom (dom.ts)

dom-text = { $name }: { $reason }
dom-keep-all = Keep all changes
dom-chosen-by-you = Chosen by you
dom-address-copied = Address copied.
dom-the-browser-did-not = copying was not allowed here; select the text and press Ctrl+C

## edit-form (edit-form.ts)

edit-form-from-to = From { $least } to { $most }
edit-form-a-whole-number-from = A whole number from { $least }

## load (figures/load.ts)

load-this-figure-has-no = Cardwave cannot make this figure move. Figures made for Mixamo, VRChat, Unity or Ready Player Me can.

## format (format.ts)

format-today = Today
format-comma = { ", " }
format-day-at = { $day }, { $time }
format-yesterday = Yesterday
format-kb = { $kb } KB
format-seconds = { $seconds } s

## downloaded (models/downloaded.ts)

downloaded-set-up = Set up
downloaded-text = { $action } { $toLowerCase }
downloaded-local = On this computer

## fit-models (models/fit-models.ts)

fit-models-cancel = Cancel { $name }
fit-models-download = Download { $name }
fit-models-model-menu-delete = Model menu: delete { $name }
fit-models-delete-this-model = Delete this model from this computer? It frees { $size }.
fit-models-gb-of-memory = { $round } GB of RAM · { $folder }
fit-models-downloading = { $fits } · downloading { $percent }%
fit-models-downloaded = { $fits } · downloaded
fit-models-model-deleted = Model “{ $name }” deleted.

## images-setup (models/images-setup.ts)

images-setup-image-model = Image model
images-not-set-up = Pictures of your characters · not set up

## kinds (models/kinds.ts)

kinds-chat-model = Chat model
kinds-models-from-all-your = Models from all your providers that write text. The one you pick writes the chats, whichever provider it comes from.
kinds-models-from-all-your-2 = Models from all your providers that write text. The one you pick is the helper model, whichever provider it comes from.
kinds-models-from-all-your-edits = Models from all your providers that write text. The one you pick is the editing model, whichever provider it comes from.
kinds-images-model = Images model
kinds-models-from-all-your-3 = Models from all your providers that make pictures. The one you pick makes the pictures, whichever provider it comes from.
kinds-search-model = Search model
kinds-models-on-this-computer = Models on this computer and from all your providers that find texts by their meaning. The one you pick does the searching, whichever provider it comes from.
kinds-models-on-this-computer-2 = Models on this computer and from all your providers that read messages aloud. The one you pick reads the messages, whichever provider it comes from.
kinds-loading-models = Loading models…
kinds-couldnt-load-the-models = Couldn't load the models.
kinds-search-the-models = Search the models
kinds-use-this-model = Use this model
kinds-model = Model
kinds-type-unknown = Not known whether it can do this
kinds-this-computer = A program on this computer
kinds-asking-the-provider = Asking the provider…
kinds-own-on-this-computer = { $own } · on this computer
kinds-none-of-the-kind = None of your providers has a model that does this.

## language-line (models/language-line.ts, settings/app-language.ts)

language-line-taken-from-this-computer = Same as this computer's until you choose another
language-line-follows-the-app = Follows the language of the app until you change it

## models-group (models/models-group.ts)

models-group-not-configured = Not set up
models-group-no-longer-offered = Your provider no longer offers this model: choose another.

## provider-form (models/provider-form.ts)

provider-form-a-key-is-saved = A key is saved
provider-form-asking-the-provider-for = Asking the provider for its models…
provider-form-the-provider-lists-no = The provider lists no models. Type the model’s name exactly as the provider’s site writes it.
provider-form-no-image-models = The provider lists no model that makes pictures. Type the model’s name exactly as the provider’s site writes it.
provider-form-text = { $action } { $what }
provider-form-test-passed = { " " }· test passed
provider-form-testing = { " " }· testing…
provider-form-is-saved = ····{ $key_end } is saved
provider-form-or-type-the-models = { $listedCount }{ $have }. Or type the model’s name exactly as the provider’s site writes it.
provider-form-test-failed = The test failed: { $failed }. Check the key and the address.
provider-form-test-failed-own = The test failed: { $failed }. Choose another model, or download this one again.

## search-setup (models/search-setup.ts)

search-setup-not-downloaded = Not downloaded
search-setup-ready = Ready
search-setup-on-this-computer-download = { $name } · on this computer · { $bytes } download
search-setup-the-librarys-search-then = The library's search then finds characters by what they are about, not only by their words.
search-setup-reading-left = { " " }· reading, { $left } left
search-setup-reading-left-2 = Reading · { $left } left

## find (shell/find.ts)

find-pages = Pages
find-messages = Messages
find-page = Page

## search-panel (shell/search-panel.ts)

search-panel-nothing-found-for = Nothing found for “{ $asked }”.
search-panel-show-all = Show all { $count }
search-panel-open-in-a-new = Open in a new tab
search-panel-what = Characters, chats and their messages, lorebooks, memories, documents and pages

## advanced (views/advanced.ts)

advanced-sillytavern-v3 = SillyTavern V3
advanced-ccv4 = Character Card V4

## chat (views/chat.ts)

chat-your-next-message-starts = Your next message tries another way from the marked message.{ " " }
chat-this-chat-is-in = This chat is in the Trash. Restore it to go on writing.
chat-hide-side-panel = Hide side panel
chat-show-side-panel = Show side panel
chat-show-card-editor = Show character page
chat-set-up-a-model = Set up a model
chat-the-characters-keep-replying = The characters keep replying by themselves: { $asked } of { $talk_replies } replies.{ " " }

## chats (views/chats.ts)

chats-last-message = Last message
chats-date-started = Date started
chats-no-chats-yet = No chats yet.
chats-search-chats = Search chats
chats-couldnt-load = Couldn't load your chats.
chats-chat-character-or-card = Find a chat or character
chats-with = with { $others }
chats-from = listed in Characters as { $join }
chats-select = Select
chats-select-chats = Select chats
chats-selected = { $count ->
    [one] 1 selected
   *[other] { $count } selected
}
chats-select-all = Select all
chats-select-none = Select none
chats-select-first = Select a chat first
chats-done-archived = { $count ->
    [one] 1 chat archived.
   *[other] { $count } chats archived.
}
chats-done-unarchived = { $count ->
    [one] 1 chat unarchived.
   *[other] { $count } chats unarchived.
}
chats-done-trashed = { $count ->
    [one] 1 chat moved to the Trash.
   *[other] { $count } chats moved to the Trash.
}

## coding-task (views/coding-task.ts)

coding-task-checkpoints = Undo points
coding-task-put-the-folder-back = Put the folder back to { $toLowerCase }?
coding-task-none-yet = None yet
coding-task-changed-files = Changed files
coding-task-text = { " " }· { $stepSays }
coding-task-team-started = { $folder } · { $team } team · started { $format } ·{ " " }
coding-task-steps = Steps
coding-task-undone = { $detail } · undone

## documents (views/documents.ts)

documents-no-documents-yet-a = No documents yet. Add one here, or attach one in a chat.
documents-needs-an-owner = A document belongs to a character or a chat. Make one of those first.
documents-what-they-are = The AI reads these files when it answers: a character’s in every chat with that character, a chat’s only in that chat.
documents-found-by-meaning-once = The AI finds the right parts by meaning once Search is set up.
documents-set-up-search = Set up Search in Settings
documents-no-document-found = No document found.
documents-search-documents = Search documents
documents-name-chat-or-character = Name, chat or character
documents-document-deleted = Document deleted.
documents-for-the-character = For the character{ " " }
documents-for-the-chat = For the chat{ " " }

## memories (views/memories.ts)

memories-nothing-remembered-yet = Nothing remembered yet.
memories-come-from-chats = Memories come from your chats: every 20 messages, Cardwave keeps what each character should remember. You can change or delete them here.
memories-no-memory-found = No memory found.
memories-search-memories = Search memories
memories-text-chat-or-character = Text, chat or character
memories-known-by = Known by
memories-known-by-hint = Who in the chat knows this and may bring it up.
memories-you = you
memories-you-alone = You
memories-edit-memory = Edit memory
memories-memory-deleted = Memory deleted.
memories-from-the-chat = { " " }· From the chat{ " " }
memories-from-your-chat-with = { " " }· From your chat with{ " " }
memories-because = because { $end }
memories-so = so { $end }

## dictation-setup (voice/dictation-setup.ts)

dictation-setup-on-this-computers-graphics = { $name } · on this computer's graphics card · { $bytes }
dictation-setup-the-microphone-beside-the = The microphone beside the message field then writes what you say, in English, German and other languages. What you say stays on this computer.

## make-voice (voice/make-voice.ts)

make-voice-my-voice = My voice
make-voice-make-voice = Make voice
make-voice-choose-a-file = Choose a file
make-voice-record = Record
make-voice-play-back = Play back
make-voice-record-again = Record again
make-voice-the-recording-is-too = The recording is too short: at least { $SHORTEST } seconds.
make-voice-cardwave-cant-read-choose = Cardwave can't read “{ $name }”. Choose a WAV or MP3 file.
make-voice-recording = Recording
make-voice-a-short-recording-of = A short recording of one person speaking clearly: 10 to { $LONGEST } seconds. WAV or MP3.
make-voice-consent = Use only your own voice, or that of someone who explicitly agreed to have it copied.
make-voice-give-the-voice-a = Give the voice a name.

## voice-setup (voice/voice-setup.ts)

voice-setup-made-from-your-recording = Made from your recording
voice-setup-on-this-computer-download = On this computer · { $bytes } download
voice-setup-play-a-sample-of = Play a sample of { $name }
voice-setup-stop-the-sample-of = Stop the sample of { $name }
voice-setup-messages-are-read-aloud = Messages are read aloud in English, on this computer.
voice-setup-use-this-voice = Use this voice
voice-setup-hello-im-this-is = Hello, I'm { $name }. This is how your messages sound when they are read aloud.

## voice (voice/voice.ts)

voice-the-voice-stopped-answering = The voice stopped answering. Try again, or choose another voice in Settings › Voices.
voice-this-window-cannot-play = This window cannot play sound: { $reason }. Check this device's sound output.

## Written by hand: plurals, conditions and numbers

client-backup-failed = The backup could not be made. Check that the folder can be written to, then try again.
composer-tokens-of = { NUMBER($used, useGrouping: "auto") } of { NUMBER($size, useGrouping: "auto") } tokens
header-chat = Chat
header-chat-archived = Chat archived.
header-chat-unarchived = Chat back from the archive.
messages-tokens = { $count ->
    [one] 1 token
   *[other] { NUMBER($count, useGrouping: "auto") } tokens
  }
dom-texts-changed-by-ai = { $count ->
    [one] 1 text
   *[other] { $count } texts
  } changed by AI
format-days-ago = { $count ->
    [one] 1 day ago
   *[other] { $count } days ago
  }
format-weeks-ago = { $count ->
    [one] 1 week ago
   *[other] { $count } weeks ago
  }
format-months-ago = { $count ->
    [one] 1 month ago
   *[other] { $count } months ago
  }
format-years-ago = { $count ->
    [one] 1 year ago
   *[other] { $count } years ago
  }
format-mb = { NUMBER($mb, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB
format-gb = { NUMBER($gb, minimumFractionDigits: 1, maximumFractionDigits: 1) } GB
fit-models-fits = Runs on this computer
fit-models-too-large = Too large for this computer
fit-models-sized = { $size } · { $says }
fit-models-used-for = { $fits } · used for { $kinds }
provider-form-models = { $count ->
    [one] 1 model
   *[other] { NUMBER($count, useGrouping: "auto") } models
  }
provider-form-listed = { $count ->
    [one] 1 model
   *[other] { NUMBER($count, useGrouping: "auto") } models
  } listed
provider-form-listed-not-all = { $count ->
    [one] 1 model
   *[other] { NUMBER($count, useGrouping: "auto") } models
  } listed; couldn't load the rest
provider-form-have = ; { NUMBER($count, useGrouping: "auto") } have “{ $part }”
coding-task-verdict-passed = Auditor's verdict: passed
coding-task-verdict-not-passed = Auditor's verdict: not passed
documents-words = { $count ->
    [one] 1 word
   *[other] { NUMBER($count, useGrouping: "auto") } words
  }
memories-known-by-everyone = Known by everyone
memories-known-by-these = Known by { $names }
memories-known-by-nobody = Known by nobody
lore-tools-entries-changed-by-ai = { $count ->
    [one] 1 entry
   *[other] { $count } entries
  } changed by AI
coding-failed-with-error = Failed: { $error }
coding-planner-doing = Planner: { $what }
coding-step-doing = Step { $begun } of { $planned } · { $who }: { $what }
coding-worker = Worker { $number }
coding-plans = Plans the steps
coding-planned = { $steps ->
    [one] Planned 1 step
   *[other] Planned { $steps } steps
  }
coding-fixes = Fixes what the auditor found
coding-checks-step = Checks step { $step }
coding-checks-all = Checks every step and runs the tests
coding-verdict-tests = { $said } · { $tests }
coding-show-plan = Show the plan
coding-before-step = Before step { $step }
coding-before-fix = Before the fix
coding-looking-at-folder = Looking at the folder
coding-looking-at = Looking at { $target }
coding-reading = Reading { $target }
coding-writing = Writing { $target }
coding-running-command = Running: { $target }
coding-installing = Installing: { $target }
coding-searching-web = Searching the web: { $target }
coding-files = { $files ->
    [one] 1 file
   *[other] { $files } files
  }
coding-no-files-changed = No files changed
coding-lines-files = { $lines } · { $files }
coding-output-cut-off = (The reply reached the model's length limit.)
coding-output-plan = The plan:
coding-output-tests = Tests: { $command }
coding-output-refused = You did not allow this.
coding-output-cut-text = … (cut at { $kept } characters of { $whole })
coding-output-empty-folder = The folder is empty.
coding-output-more = [{ $more } more]
coding-output-wrote = Wrote { $size } to { $path }.
coding-output-no-results = No results for “{ $query }”.
coding-output-exit-code = Exit code { $code }.
coding-output-stopped-after = Stopped after { $seconds } s.
coding-output-drive-refused = (The sandbox lets no command read the drive.)
messages-copy-refused = copying was not allowed here; select the text and press Ctrl+C
panel-book-persona = persona
panel-book-every-chat = every chat
stats-model = Model
stats-response-time = Response time
stats-context = Context
stats-context-says = { $used } of { $size } tokens used · { $free } free
documents-the-chat = the chat
models-download-recommended = Finds characters by what they are about · { $size } download · recommended
search-model-name = Finds characters by what they are about
models-downloading = { $name } · downloading { $percent }%
models-on-this-computer = { $name } · This computer{ $reading }
voice-setup-voice-download = Reads replies aloud · { $name } ({ $about }) · { $size } download
voice-setup-downloading = Downloading { $percent }%
panel-persona-default = Used for new chats
panel-prompt-about = What the AI is given, and in what order
panel-prompt-cards = { $name } (the card's)
panel-prompt-default-cards = Default (the card's)
panel-prompt-each-own = Each character's own
panel-who-you-are-in-this-chat = Who you are in this chat
panel-use-in-this-chat = Use in this chat
panel-click-a-reply = Click a reply to see what it used.
chat-translate-offer = This character is in { $name }. Translate the card?
