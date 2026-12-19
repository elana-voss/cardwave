# 0.5.2

A calmer look for a card's texts, and fixes.

- A card's texts stand on a soft background, without borders or lines between them, in Showcase, Details, the character page beside a chat and a translation. The text you write in has one ring round it.
- In Downtempo, Outrun and Retrowave a field you write in no longer shows two frames.
- Retrowave uses the app's normal font everywhere, and its palms are no longer cut off.
- Beside a chat, the character page no longer shows "Start a chat with this message"; the character's own page keeps it.
- Showcase shows a card's tokens and the day it was edited each on its own line.
- In Details, the Fields panel and its button stay while a translation is shown.
- A long word in a heading or a list no longer runs out of its text.

# 0.5.1

Fixes for faults found after 0.5.0.

- The View menu's "App theme" and "Chat message colours" stay inside a narrow window.
- Going back or forward to a card, lorebook or chat another tab shows switches to that tab.
- A right-click menu closes when you go back or forward or switch tabs.
- Deleting the open chat from the sidebar, or a lorebook in its editor, keeps the "moved to Trash" notice and its Undo.
- Prompts changed, added or deleted in another window show at once; a prompt entry deleted and brought back with Undo keeps its earlier versions.
- After another window adds or removes a part of a card, "Translate from" and the whole-card tools act on the right text.
- A model download that broke off at its very end no longer starts again from the beginning.
- Removing a voice no longer lets reading aloud start in the middle of it; when a file can't be removed, Cardwave says so, and Remove again finishes.
- Lists of names use your language's separators.

# 0.5.0

SillyTavern presets can be imported as prompts, a card in another language can be translated when a chat opens, and characters made together follow a longer set of writing rules.

- Library › Prompts lists prompts. "Import SillyTavern presets" in Create reads preset files, several at once. A prompt's entries can be switched on or off, moved, edited, added and deleted. "Default" can't be changed; duplicate it to make your own.
- A card can have a prompt of its own, and a chat can choose one in its side panel. Every card without one goes by Default.
- When a character's card is in another language than Cardwave's, the chat shows "This character is in [language]. Translate the card?" with "Translate" and "Not now".
- "Make a character together" writes by a longer set of writing rules and checks each greeting for what it says you do, see, feel or say. A short game card is no longer sent to repair for its length.
- Settings › Voices reads with Kyutai's newer Pocket TTS models for English, French, German, Italian, Portuguese and Spanish. Making a voice from a recording reminds you to use only a voice that may be copied.
- Settings › Tools has "Names per reply" and "Send the name's tags to the AI" for the names tool.
- When an update can't open your data, Cardwave says which version to install first. "Update anyway" leaves your data on the computer, untouched.
- Account › Sharing says when other devices reach Cardwave without encryption.
- Many smaller faults are fixed.

# 0.4.2

Lorebook entries can be kept secret from some characters, and an editing model can tighten a character's reply before it shows.

- A lorebook entry's "More settings" has "Known by": only the characters you name there know the entry. Left empty, everyone knows it.
- "Tighter prose" in Settings › Advanced has the editing model cut what is loose in a character's reply in a roleplay before it shows.
- "Top K" and "Min P" in Settings › Advanced, for models on This computer.
- The companion's window shows Stop in place of Send while a reply is written.
- "Used in this reply" shows the lorebook entries, memories and tools in groups; a long group shows its first three, and "Show all" opens the rest.
- When Windows still blocks other devices, Account › Sharing says where to allow Cardwave in Windows Firewall.
- On Linux, a folder that a Coding task's commands wrote in stays closed to other projects' commands after the cache is cleared.
- Many smaller faults are fixed.

# 0.4.1

Replies start sooner and end as they should, and commands in Coding tasks are sealed off more tightly.

- A reply no longer waits while the list of models is loaded, which could hold up the first reply of a day.
- A reply cut off at its length limit no longer loses the end of a speech or its last whole sentence. Continuing a reply where nothing more comes leaves it as it was.
- In Settings, Search says how much is left to read until it has read everything, and only then that it is ready.
- "Quote" takes the text you have marked, and a waiting quote goes away with its chat.
- In a Coding task, a step whose reply was cut off, unreadable or declined no longer counts as done.
- What a Coding task's command writes no longer opens any folder to other projects' commands.
- On Linux, stopping a Coding task's command ends everything it started, and programs of scoped npm packages run.
- Web pages are read with their table cells apart, the indentation of their code and their right title.
- Where a provider refuses to turn thinking off, the level you had chosen stays.
- On Linux, Cardwave tells you when your computer's password store cannot be reached.
- Many smaller faults are fixed.

# 0.4.0

Replies are read aloud in two voices, your computer tells you when a reply is ready, and search finds the words in your chats.

- Read aloud now uses two voices: a character's spoken lines in the character's own voice, the rest in the default voice. A character without a voice gets a fitting one by itself; choose another on the page Voices under "Characters' voices".
- While you are in another program, your computer tells you when a reply is ready or failed, or a tool waits for your permission. "Notifications" in Settings turns this off.
- The chat list shows three grey dots on a chat whose reply is being written, and a blue dot until you have opened the new reply.
- Search (Ctrl+K) now also finds words in your chats' messages, under "Messages".
- On the page Chats, "Select" archives several chats at once or moves them to the Trash.
- New in a message's menu: "Quote" takes it into your next message.
- A character's page shows the pictures of all its chats, with a filter by chat. A picture opens large, with arrows and a link to its chat.
- New in a character's menu: "Play as this character" makes it one of your personas.
- Under "Used in this reply", the chat's side panel now also lists the memories a reply used, and below it what was memorized from it.
- A chat model that cannot see pictures now gets a description of each, and in a longer chat older pictures are sent as short descriptions, which saves tokens. Setup picks a helper model that sees pictures where your provider has a cheap one.
- Claude with your own Anthropic key now has thinking levels, prompt caching and tools, and its words appear as they are written.
- The tokens shown for a reply are now your provider's own count, and the chat fits its older messages to it. In a long chat with the side panel open, the line "Earlier messages are no longer sent to the AI" shows where the AI starts reading.
- Account › Sharing shows a QR code to scan with your phone, and says when Windows Firewall blocks other devices: "Allow on this network" lets them in.
- "Names for new characters" has a larger list, never gives a name the chat already uses, and leaves out the names you enter under "Excluded names" in Settings › Advanced.
- Every greyed-out button and menu line says why it is greyed out, and "Copy" in About Cardwave copies the version.

# 0.3.3

Cardwave now knows how much each AI reads at once, and you can choose how much it thinks and colour your chats.

- In Settings › Providers, a model that can think more or less now offers Off, Light, Normal or Deep, kept for each model. Where a provider can't turn thinking off for a model, Cardwave says so.
- New in the view menu: "Chat message colours" (Off, Light or Dark) shows speech in quotation marks, italics, bold, links and code in their own colours, in a character's chat and the companion.
- A reply cut off at its length limit now ends at its last whole sentence. A reply that stops at the AI's own limit is kept as it came, with a grey line under it saying so, and "Continue this reply" goes on from its last word.
- When the helper model can't keep a chat's memory, the chat tells you why.
- Long chats with a Claude model through OpenRouter or NanoGPT cost less and answer sooner, through prompt caching.
- In a Coding task, each step's lines are in your language, and web pages are read more accurately.
- Each reply fits what its model can read. Cardwave takes the size from its built-in model list, or asks an AI on your computer (LM Studio, Ollama or KoboldCpp) or your local network itself. Before, every model was given 128,000 tokens.
- A long chat with a model that reads more now keeps more of its history.
- Where an AI's size is not known, the reply tells you, and you set it once as the context size in Settings › Advanced. Nothing is sent until then.
- The context size in Settings › Advanced now caps what is sent to any model.

# 0.3.2

The companion's face comes alive, and it answers your touch.

- A 3D figure with face shapes blinks, looks at you, and shows its feelings and its voice on its face, in VRM, GLB and FBX.
- Without a voice, the companion's lips still move while a reply comes in.
- Click the companion's head, a hand or another part of its body: it startles, and the character answers in its speech bubble. A double-click still opens the chat.
- At every size the companion stands, lies and walks with its feet on the window's foot, and no longer slides as it walks.
- A VRM figure you add names its maker.
- The chat's side panel lists every tool a reply used, under "Used in this reply".
- New in Settings › Advanced › Tools for the AI: "Names for new characters" lets the AI take each new character's name from a large list that fits the culture, era and genre.

# 0.3.1

A small fix for Linux.

- When reading aloud cannot start on Linux, Cardwave now asks you to reinstall it, instead of asking for a Microsoft part that Linux does not have.

# 0.3.0

Cardwave on Linux.

- Cardwave runs on Linux: the release page has an AppImage, which runs on most Linux computers, and a .deb, which installs on Ubuntu and Debian.
- On Linux too, faces are found on your graphics card, the microphone works in Cardwave's window, and the AI's coding tools run commands.
- Small fixes: the buttons at the top of a page fit a narrow window, and the account menu stays open while your accounts load.

# 0.2.0

Cardwave on your phone, and many fixes.

- Open Cardwave from anywhere: with Tailscale, Account › Sharing shows the address to open it on your phone or another computer, and every screen fits a phone.
- Memories belong to a character and your persona: switching a chat's persona starts fresh memories, and switching back finds the old ones.
- The companion moves more: many more motions, chosen by its mood, and four more feelings: afraid, playful, bashful and tired.
- 3D figures are drawn with WebGPU where your computer has it.
- A backup can be restored right at the first start, and a restored backup keeps its password.
- Tidier settings: the AI's tools moved to Advanced, and the tabs can be switched off in Settings › Appearance.
- A character's texts show "Click to edit" when you point at them, and the taskbar icon fills its square.
- Many fixes found by a search through the whole app.

# 0.1.3

Small fixes.

- Starting Cardwave while it is open brings its window to the front, and when it cannot start because other programs use its ports, it says so.
- Easier to read: the words on blue buttons and the empty hints in the dark theme, your initials in the light theme.
- Chats: dice, random picks and variables in a sent message stay as they were in every later reply.
- Dates and times in the library and on a character's page follow your language.
- Dictation hears even a single short word, and long sentences without punctuation are read aloud in full.

# 0.1.2

More fixes, from a third round of testing.

- Memories: what you changed or deleted stays when an earlier message is edited, and renaming a character or persona keeps what they remember.
- Chats: words typed while a message is sent stay in the field, dictation keeps its last words when you switch tabs, and dates in greetings follow your language.
- Clearer messages when a model on this computer fails its test, when a download's server fails, and when the update check cannot finish.
- Tabs fit a narrow window, however it got narrow.

# 0.1.1

Fixes from a second round of testing.

- Backups: a restore waits for work still running, and a backup file is named by your own day.
- First run: a provider added in Settings goes on to choosing its models, a refused key is told as refused, and setting up again with a corrected key keeps one provider.
- Chats: a character too long for the model is told, not left out; attached pictures are made smaller once, and stay attached when you leave the chat.
- The password screen and other devices' sign-in in your language, and settings that fit a phone's width.
- Many smaller fixes to texts, tabs, pictures and imports.

# 0.1.0

Cardwave, made anew from the ground up: chat with the characters of your library, with models on this computer or at a provider.

- Your library: import SillyTavern and CCV4 cards or make your own, and find them by their words or their meaning.
- Chats with one character or several, who take turns or reply by themselves, with versions, branches, personas and lorebooks.
- Any provider: paste an API key and Cardwave knows whose it is, or choose a GGUF model on this computer.
- Memory: characters remember what happened in your chats.
- Voices: replies read aloud on this computer in each character's own voice, and dictation.
- Tools, as you switch them on: web search, the files of one folder, pictures.
- Twelve languages, a light and a dark theme, a password and backups.
