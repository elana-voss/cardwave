# NODES: the story director (experimental)

The specification of NODES for the new Cardwave, version 1, second build. It says what NODES does and how it behaves. It stands by itself; nothing else needs to be read to build it. Section 20 lists what changed against the first build (milestone 243, parts a to j), which followed the first form of this document and failed its test: it made no more happen than a chat without it.

NODES is an experiment. It is hidden, it may change in any way, and it may be taken out again. Section 16 says how it is kept apart so that both are cheap.

## 1. Purpose

A roleplay model left alone takes the most likely turn every time, so stories run flat and alike. NODES breaks that. It holds a pool of nodes: things that could happen and that nobody asked for. Now and then, by the roll of dice, one of them happens. Which ones are possible depends on a small state of the story and its characters. A second AI call, the director, keeps that state current and stocks the pool.

Three rules follow from the purpose, and everything below serves them:

1. **A node is never the likely next thing.** What the reply would bring anyway needs no node. A node is not an answer to the user's newest message.
2. **Dice decide, not the director.** The director stocks the pool ahead of time; it never chooses what happens in the reply being written. On most turns nothing fires and the reply is written as without NODES.
3. **The director is no second writer.** It writes no dialogue and no narration, and it does not tell the reply's model how to answer.

For the user: stories that vary more and move by themselves. Nothing to write, nothing to manage, two settings.

## 2. Words

- **NODES**: the feature, in documents and code. In the app it is called "Story director".
- **Node**: one thing that could happen in the roleplay, large or small, unasked.
- **Fires**: a node happens: its text goes to the reply's model and its effects change the state.
- **Chain**: nodes that follow from one another over time.
- **Pool**: all nodes alive in a chat.
- **State**: everything NODES keeps for one point of a chat (section 11 lists it).
- **Director**: the second AI call.
- **Setup run**: the director's first run in a chat, when there is no state yet.
- **The roll**: the one throw of dice per turn that decides whether a node fires.
- **Pressure**: the likelihood that rises while nothing fires.
- **Turn**: one reply of a character with NODES running. In a chat of several characters each reply is a turn.
- **Block**: what NODES adds to the reply's prompt.
- **Kinds** of node: character, environment, event, pause.

The word "beat" is not used.

## 3. A turn, step by step

### Where NODES runs

In a character's reply in a roleplay: not in a personal mode (Assistant, Companion), not in Code mode, not in a chat without a character. This is the rule by which FairCopy picks its replies, without FairCopy's own switch. "Write for me" and "Improve" are no turn and get no block.

NODES runs when the account's switch is on (section 13) and the chat's dial is not Off. Otherwise nothing of it runs: no call, no roll, no block, and the reply carries no state.

### The steps

When such a reply is asked for (a message sent, "Generate reply", characters replying by themselves, a character writing first), after the memories for the reply are fetched and before its prompt is built:

1. **State in force.** The state on the nearest earlier reply of the branch in view that carries one. If there is none, an empty state (section 4's starting values, an empty pool), and the director's run of this turn is the setup run.
2. **Director**, if it is due (section 10). It reads the state and what was said, and its answer is applied in this order: the scene, goal and phase as the chat now stands; if it says the scene changed, the nodes tied to the old scene leave (section 5); its changes to values, its flags and knowledge, its event line; the nodes it drops; its new nodes, which enter the pool; its line, kept for this turn's block.
3. **Timers.** The turn counter goes up by one. For every node that was in the pool before this turn, wait, rest and lifetime count down by one; nodes whose lifetime is over leave. Lasting texts count down; those that are over go.
4. **The roll** (section 6): whether a node fires, and which.
5. **Fire.** The drawn node takes effect: its effects change the state, its text is this turn's happening, its follow-ups enter the pool. A node that fires once leaves the pool; one that may fire again starts its rest.
6. **Fading.** Every emotion and body value that nothing changed this turn sinks by its rate. Lockouts count down.
7. **Keep.** The state is kept on the reply's message, when its prompt is built, whatever the reply's end (written, stopped, failed).
8. **Block.** If there is anything to say, the block is put into the prompt (section 8). On a turn where nothing fired, nothing lasts and the director gave no line, there is no block, and the prompt is exactly the one a chat without NODES gets.
9. **Reply.** The chat model writes the reply as always. It changes nothing in the state.

A node that enters the pool in step 2 or 5 cannot fire on that turn: its wait is 1 at least, and counts from the next turn. So the director never plans the reply being written.

On a turn where the director is not due, step 2 is left out. That costs no AI call.

### When the director does not answer

If the director fails, takes longer than 20 seconds or its answer cannot be read, the turn goes on without step 2, and the director is due again on the next turn. The user sees no error; the testing view says what happened. Stop ends the director's call and the reply with it.

If the setup run fails, the reply is written without NODES and carries no state; the next reply tries again.

### Waiting

The director's call comes before the reply's first word, so a reply starts later on a turn where it runs. This is accepted for the experiment and measured in it (section 15). What the director is given and what it answers are kept small for it (section 7).

## 4. The state

The state exists for two things: the conditions of nodes read it, and the director reads it. Of the state, only the scene's line ever reaches the reply's model (section 8).

### Per character

**Emotions**, eight values from 0 to 1: joy, sadness, anger, fear, trust, disgust, surprise, anticipation. They start at 0.

**Body**, six values from 0 to 1: tiredness, hunger, intoxication, arousal, pain, discomfort. They start at 0 and change only when something changes them; time alone makes nobody hungry.

**Toward the user**, five values from 0 to 1: trust, familiarity, attraction, respect, resentment. They start at 0.

**Knowledge**: records of topic, value (a text, a number, or yes/no) and how sure the character is (0 to 1). At most 50 per character; when full, the least sure goes.

**Flags** of the character: free names with a value (a text, a number, or yes/no). At most 50.

A character who joins a chat later starts at these values. When a character leaves a chat, its values go and the nodes that name it leave the pool.

### Per chat

- **Scene**: place (a free text), time of day (one of morning, midday, afternoon, evening, night), who is present (names), up to two details. A scene is a place and a stretch of time: it changes when the story moves to another place or jumps in time. Someone arriving or leaving, or a new topic, is no change of scene.
- **Goal**: what is being tried right now, by whoever drives the scene. One sentence, at most 200 characters.
- **Phase**: "action" (a goal meets resistance) or "aftermath" (reaction, dilemma, decision).
- **Event log**: lines of at most 200 characters on what mattered, each with its turn and a weight from 0 to 1. At most 50; when full, the lightest goes, of equals the oldest. It is the director's long memory.
- **Flags** of the chat, at most 50.
- **Turn counter**, and the turn of the director's last run.
- **Pressure** (section 6), one number.
- **What already happened**: the texts of the last 8 nodes that fired, for the director, so it offers nothing like them again.
- **The turn of the last line** shown to the reply's model (section 7).

**Scene, goal and phase follow the chat.** The director states them anew on every run, from what was said. A fired node may also set the goal or the phase and mark a change of scene (section 5). Between two runs of the director they stay as they were.

### How the values move

- **Limits.** Every value stays between 0 and 1; a change that would pass a limit stops at it.
- **Order.** In a turn the director's changes are applied first, then the fired node's, each against the value as it then stands.
- **Resistance**, for all three groups, upward and downward alike: a change is multiplied by (1 − value × 0.8). At value 0 it applies in full, at value 1 only a fifth of it.
- **Size.** One change of the director is at most 0.3 up or down, for a value toward the user at most 0.1; a larger one is cut to that. A node's effect may change a value by up to 0.5, a value toward the user by up to 0.3. So feelings toward the user grow over many turns.
- **Fading**, for emotions and body values: a value that nothing changed this turn sinks by its rate, not below 0. Emotions: joy 0.08, sadness 0.05, anger 0.10, fear 0.10, trust 0.03, disgust 0.08, surprise 0.30, anticipation 0.05. Body values: 0.05 each. Values toward the user do not fade.
- **Lockout**, for emotions only. When an emotion has risen by more than 0.4 in one turn (all its changes of the turn added up, after resistance), its opposite cannot rise for the next 3 turns; changes that would raise it are dropped. The pairs: joy and sadness, anger and fear, trust and disgust, surprise and anticipation.

All numbers in this document are starting values, kept in one place in the code, to be tuned in testing.

## 5. Nodes

### What a node holds

| Part | What it is | Limits | If missing |
|---|---|---|---|
| Name | Unique in the pool; letters, digits and underscores | at most 40 | the app names it |
| Origin | "invented" by the director, or "written" by a card's author (not in version 1) | | set by the app |
| Kind | character, environment, event or pause | | event |
| Chance | Its weight when one node is drawn among those ready | 0.05 to 1 | 0.5 |
| Wait | Turns until it may be drawn | 1 to 20 | 1 |
| Rest | 0: it fires once and leaves the pool. 2 or more: it may fire again after that many turns | 0, or 2 to 20 | 0 |
| Lasting | Turns its text stays in the block after the turn it fired | 0 to 3 | 0 |
| Lifetime | Turns it stays in the pool unfired | 1 to 30, and never below its wait plus 3 | 12 |
| Scope | "scene": it belongs to this scene and leaves when the scene changes. "chat": it fits anywhere and stays | | scene |
| Condition | When it may be drawn, over the state. Empty means always | | empty |
| Text | What happens, told to the reply's model when it fires: one or two sentences in the present tense, in the chat's language | at most 300 characters | the node is refused |
| Effects | What it changes in the state | | none |
| Follow-ups | Whole nodes that enter the pool when it fires | at most 2; a follow-up may carry follow-ups one level further, no deeper | none |

A number outside its limits is set to the nearest limit; a rest of 1 becomes 2. There is no "no limit" anywhere.

### The timers, exactly

- **Wait**: a node that entered on turn 3 with wait 1 may be drawn from turn 4 on; with wait 2 from turn 5 on.
- **Lifetime**: a node that entered on turn 3 with lifetime 12 may be drawn up to turn 15 and leaves, unfired, before turn 16's roll. A lifetime below wait plus 3 is raised to that, so every node gets at least three turns in which it may be drawn.
- **Rest**: a node that fired on turn 5 with rest 2 is out of the draw on turns 6 and 7 and may be drawn again from turn 8 on. When it fires it starts a new lifetime of the same length, counted from the turn it is back in the draw.
- **Lasting** 0 shows the text on the firing turn only; lasting 2 on that turn and the two after. A lasting text goes early when its node was tied to the scene and the scene changes.

### The four kinds

- **Character**: a character acts on a want or an impulse of their own, unprompted. Its text names the character.
- **Environment**: the world does something: weather, noise, light, a place changing.
- **Event**: something happens: someone arrives, a message, an accident, a discovery.
- **Pause**: a deliberately quiet moment in which nothing presses.

The kinds are for the director's mix (section 18) and the testing view. The roll treats all kinds alike.

### Condition

A condition compares values of the state and joins the comparisons with "and", "or", "not" and brackets. Example: fear above 0.3, and the time of day is "night", and the flag "door_locked" is not set. Section 17 gives the written form and the list of what can be read.

- Flags and knowledge are free names: a flag never set reads as "no", a topic not known reads as an empty text with sureness 0.
- A condition that cannot be read, or that names a value or a character that does not exist, makes the node refused when it enters the pool.

### Effects

A fired node may:

- raise or lower emotions, body values and the values toward the user, of any character;
- set flags, of the chat or of a character;
- write knowledge;
- set a new goal;
- change the phase;
- mark a change of scene;
- add one line to the event log.

An effect that cannot be read, or names something unknown, is left out; the node stays.

**A change of scene.** The scene changes in one of two ways.

- *The director's answer says so* (the chat itself has moved: the user went elsewhere, time passed). The nodes and lasting texts tied to the scene leave; nodes of scope "chat" stay. Then the answer's new nodes enter, and for that answer the larger number of new nodes holds (section 9).
- *A fired node marks it* (the node moves the story). The nodes and lasting texts tied to the old scene leave first; then the firing node's follow-ups enter. The director is due on the next turn, whatever its rhythm. On that run it states the new scene; its "scene_changed" is not read, nothing more leaves, and the larger number of new nodes holds.

### Chains

A node's follow-ups are how chains come about: one fires and seeds the next, whose condition and wait decide when its time comes. A chain also forms without follow-ups, when one node's effects (a flag, a value) make another's condition true.

### One format

A node has one format, whatever its origin (section 17). The director writes nodes in it today. A card's author writes them in it later, in one text field of the card, read into the pool when a chat starts. Version 1 builds neither that field nor that reading, and is built so that adding both changes nothing else.

## 6. The roll

One roll per turn decides whether something happens.

- **Ready**: a node may be drawn when its wait is over, it is not resting, and its condition holds. A node of scope "scene" is ready only on a turn on which the director ran (also where its kept answer was played again by Write again): only then is the scene known to be the one the node was made for. Nodes of scope "chat" are ready on any turn.
- **The likelihood** that a node fires this turn: the dial's rate (section 9) plus the pressure, at most 1.
- **The draw**: if the roll wins and at least one node is ready, one of the ready nodes is drawn, each weighted by its chance, and fires. If none is ready, nothing fires.
- **At Total chaos only**: after a node fired and its effects were applied, a second roll with likelihood 0.5 may draw a second, different node from those still ready then (a node that left with a change of scene is not).
- **Pressure** starts at 0. Every turn on which no node fires adds 0.05, up to 0.25. When a node fires it is back at 0.
- **The pool** holds at most 40 nodes, follow-ups included. When a node would be the 41st, the oldest invented node that never fired leaves; if all have fired, the oldest node leaves.
- **The dice** are the app's own and can be fixed for a test, so a test repeats exactly.

So the dial sets, by construction, how often the story is disturbed: at Balanced about two replies in five.

## 7. The director

**What it is given**, kept small:

- the card's describing texts as the reply gets them, and the characters of the chat with their numbers and names;
- the state in short: scene, goal, phase; per character only the values that are not 0, to two decimals; the flags and knowledge; the five heaviest lines of the event log;
- the pool as a list: each node's name, kind, scope, text and condition, and whether its condition holds now; the lasting texts;
- what already happened: the texts of the last 8 fired nodes;
- at most the last 10 messages of the branch (fewer where its last run is more recent: then only what was said since), fitted to the model's window, the oldest leaving first;
- the two numbers of nodes it may invent this run, one for an unchanged scene and one for a changed scene (section 9), and its instructions with the dial's part (section 18).

**What it answers**: one JSON object (section 17), with:

- the scene, the goal and the phase as the chat now stands, and whether the scene changed since its last run;
- changes to emotions, body values and the values toward the user;
- flags to set and knowledge to write, only where a node's condition needs them;
- at most one line for the event log, when something happened that matters later;
- at most one line for the reply's model, usually none (below);
- names of nodes to drop from the pool because they no longer fit the story, at most 2, without limit when it reports a changed scene;
- new nodes, at most the number that holds; follow-ups inside them are not counted.

Every part may be empty or missing; then nothing changes there.

**The line.** Its purpose is the one the old NODES gave it: to guide how the character takes this moment, from the values (she is more shaken than she shows; he does not trust this offer). It never says what the character says or does, nor what happens. It is not needed on most turns. A line is dropped when it holds a quotation mark, or when a line was shown on either of the two turns before; one over 160 characters is cut at a word.

**What it may not do**: write the reply, dialogue or narration; decide what happens in the reply being written; decide what the user's own character does, says, thinks or feels.

**Its model**: the chat model, with the chat's provider. The call allows an answer of up to 3,000 tokens, so that a run with many new nodes is never cut; an ordinary run's answer is a few hundred.

**How its answer is read: mended where it can be, refused only where it must.**

- A value or number outside its limits is set to the nearest limit. A text over its length is cut at a word. An empty text counts as missing. A part that is missing takes its value from section 5's table.
- A node whose name is missing or already in the pool gets a name from the app.
- An effect that cannot be read is left out, the node stays. A mark of a change of scene on a node is left out while the dial is at Gentle.
- A node is refused only when it has no text, or when its condition cannot be read or names something unknown.
- Nodes over the number allowed are dropped, the first ones kept.
- A scene, goal or phase that is missing or cannot be read leaves the old one standing.

What was mended, refused or dropped shows in the testing view only.

## 8. The block

The block is what the reply's model is told. It is short, it says plainly what must happen, and it exists only on a turn that has something to say: a node fired now, a text still lasts, or the director gave a line.

It is placed directly before the newest message, where the prompt already puts what changes from reply to reply (memories, documents), so the steady start of the prompt stays as the provider cached it. Its frame is in English; node texts and the line stand in it as they were written. Its exact words:

```
[Story director]
Scene: <place>, <time of day>. Present: <names>.
This happens now, unasked. Make it part of this reply; do not skip it or put it off:
- <the text of the node that fired this turn>
Still true from the last turns:
- <a lasting text>
Undertone: <the director's line>
```

- The **Scene** line stands only on a turn on which the director ran (also where its kept answer was played again by Write again), so it is never stale. The scene's details are not shown.
- **This happens now** lists the one node that fired this turn. With two (Total chaos) its heading reads "Both happen now, unasked. Make both part of this reply; do not skip them or put them off:". The part is left out when none fired.
- **Still true** lists the lasting texts, the newest first, at most 3. The part is left out when there are none.
- **Undertone** is left out when the director gave no line.

Nothing else of the state reaches the reply's model: not the goal, not the values in words, not the event log, not knowledge or flags.

**The cap.** The block is at most a tenth of the model's window, in tokens by the app's own estimate. Where it would be more, the lasting texts go first, from the oldest, then the undertone, then the scene line. What fires now always stays.

**Continue** sends the block the continued reply got. A reply without a turn gets none.

"Sent to the AI" counts the block as its own line, "Story director", beside Card, Persona, Memory, Lorebook and Chat history. A reply without a block has no such line.

Whether the reply used a fired node is not checked in version 1.

## 9. The dial

One choice per chat, in the side panel. A new chat starts at Balanced.

| Level | Rate: how likely a node fires on a turn | Pool size the director fills to | Nodes it may invent per run | Largest thing a node may be |
|---|---|---|---|---|
| Off | NODES does not run | | | |
| Gentle | 0.15 | 4 | 1 | small: mood, gesture, weather, a quiet moment; no change of scene |
| Balanced | 0.35 | 6 | 2 | a complication nobody asked for |
| Bold | 0.55 | 8 | 3 | arrivals, obstacles, a scene that ends |
| Total chaos | 0.85, and a second node may fire | 10 | 4 | reversals; the user's plans are not protected |

- **The rate** is the engine's half of the dial (section 6).
- **How many nodes the director may invent on a run.** The free room is the level's pool size minus the nodes in the pool whose condition holds now (a node waiting on a condition that does not hold takes no room). The number for an unchanged scene is the level's number per run times N (section 10's rhythm), not above the free room and not below 0. The number for a changed scene, which also holds on the setup run and on the run after a node marked a change, is twice that, not above the free room counted without the nodes tied to the old scene. So the pool stays small and fresh, and on most runs the director's answer is short.
- **What the director is told** per level is section 18's text, written from what the level means, not from this table.

A change of the dial holds from the next turn; nodes already in the pool stay. Set to Off and back, the chat goes on from the state in force.

## 10. How often the director runs

One choice per chat, beside the dial: every reply (the start value), every 2nd, every 3rd or every 5th reply; N is 1, 2, 3 or 5.

The director is due on a turn when one of these holds:

- no state is in force (the setup run);
- the number of the turn about to be played, minus the turn of its last run that answered, is N or more;
- a node fired on the turn before (so the director sees what it did to the story, and states the new scene where the node marked a change);
- its run on the turn before failed.

Both numbers are part of the state, so each branch counts for itself. A changed rhythm holds from the next turn.

**Between its runs** the values fade and scene, goal and phase stay as last stated. The app cannot know whether the user has moved the story elsewhere meanwhile, so on those turns only nodes of scope "chat" may be drawn (section 6); the pressure goes on rising, and the nodes of the scene get their chance on the director's next turn. A slower rhythm therefore costs less and disturbs the story less often than the dial's rate says.

## 11. Keeping and undoing

The chat's messages are a tree, and the prompt's own state is already kept on the message it ended at. NODES does the same.

### What is kept where

- **On each reply made with NODES**, so on each version of it: the whole state after the turn. That is every character's values, knowledge, flags and lockouts; the scene, goal, phase, event log and the chat's flags; the turn counter and the turn of the director's last run; the pressure; what already happened; the turn of the last line; whether the director is due next turn, and why; the pool with every node's running timers; the lasting texts with their counts; the block as sent; and the turn's record for the testing view (the roll's likelihood and whether it won, which nodes were ready, which was drawn, what changed).
- **On the message a reply follows**: the director's answer for that turn as it came, with what was mended, refused or dropped. Where a reply follows no message, on the chat.
- **Per chat**: the dial and the rhythm.
- **Per account**: the switch, that the Experimental section has appeared, and "Show what it does".

### What the chat's actions do

- **Write again** takes the state in force before that reply and the director's answer kept on the message it follows, if there is one, plays that answer again (the turn then counts as one on which the director ran) and rolls the dice anew. It never calls the director, except where no state is in force and no answer was kept (a failed setup run). So another version of a reply can go another way.
- **Switching between versions** of a reply needs nothing: each version carries its state.
- **Deleting a message** needs nothing: the state in force is again the nearest earlier reply's. Undo brings the message back with its state.
- **Try another way from here** stays in the same chat and goes on from the state in force at that message.
- **Continue** runs no turn: no timers, no roll, no director.
- **Editing a message** changes no state.
- **A reply made while NODES did not run** (the switch or the dial off, another mode) carries no state; the next turn takes the nearest earlier one that does.

## 12. Chats of several characters

Each character has its own emotions, body values, values toward the user, knowledge and flags. The scene, the goal, the phase, the event log, the chat's flags, the pressure and the pool are shared. The director runs once before a reply, whoever speaks, and may move every character's values. A node's condition and effects name each character by the chat's number for it. Every reply is a turn, so the values fade and the roll is thrown once per reply. A character node that names a character other than the one replying still fires: the reply's model is told what that character does. A muted character keeps its values.

## 13. What the user sees

**Hidden until asked for.** Five clicks within three seconds on the version line of About Cardwave ("Version … · [date]") make a section "Experimental" appear as the last of Settings' main page, with one switch: "Story director". It is off. While it is off nothing of NODES shows anywhere and nothing of it runs. The section stays once it has appeared. All of this is the account's.

**With the switch on**, the side panel of a chat where NODES can run has a part "Story director":

- the dial (section 9);
- how often the director runs (section 10);
- "Show what it does", off at first, the account's: the testing view.

**The testing view**, in that part, plain and for tuning only, for the reply chosen, else the newest:

- the scene, the goal, the phase;
- each character's values that are not 0;
- that turn's roll: its likelihood (rate and pressure), whether it won, the nodes that were ready, the node drawn, what it changed;
- the block as it was sent, or that there was none;
- the pool: each node's name, kind, chance, timers, and whether its condition holds now;
- the director's answer for that turn as it came, and what of it was mended, refused or dropped, or that it failed, or that it was not due;
- "Start over", which asks first: it clears the NODES state of the whole chat, every branch; the next reply sets it up anew. It has no Undo.

The view follows the chat: it shows the new turn when a reply's state is kept.

No node editor. Nothing of NODES shows in the messages.

The look of these parts is on no board. They are built from the side panel's existing parts and marked "(Claude)" in `docs/design.md`, with a line in a Claude Design ticket, as the project's rule says.

## 14. Stored data

- NODES keeps its data in tables of its own, added by one step of the schema. Its rows belong to a chat or a message and go when that is deleted forever. A backup carries them as it carries the rest.
- The switch and what else is the account's stand in the account's settings.
- **While it is experimental its data may be reset by an update** (the owner, 2026-12-11). A chat whose NODES data was reset is set up anew at its next reply. Chats and cards are never touched. A reset is a later step that empties these tables; no released step is changed. This is the one exception to "updates keep the user's data", and it ends when NODES is released openly. The second build changes what a state holds, so it comes with such a step.
- A new chat, also one made from another chat's characters, starts at Balanced and every reply.
- An exported chat or card carries nothing of NODES.

## 15. How we judge that it works

**The parts** (no AI call, repeatable): limits, resistance, sizes, fading and lockout; conditions; the timers by section 5's examples, fire once and fire again; the roll with fixed dice, the rate, pressure, the draw by weight, the second node at Total chaos; a new node never fires on the turn it enters; a node of the scene is ready only on a director's turn; effects; follow-ups; a change of scene by the director and by a node, in the stated order; the numbers of nodes the director may invent; the pool's cap; the block's exact words, its parts left out, no block on a quiet turn, the cap; the line dropped on a quotation mark and on two turns running; the director's answer read, mended and refused, with a stand-in for the model; when the director is due; keeping and undoing through write again, versions, delete with Undo, "Try another way from here" and Continue; the switch, the dial and the rhythm changed halfway.

**The replay** (no AI call), in two halves, 1,000 fixed dice per level, 20 turns each:

- *The roll alone*, a ready node always at hand. It passes when the share of turns with a firing is within 0.03 of Gentle 0.25, Balanced 0.41, Bold 0.58, Total chaos 0.86 (the rate with its pressure), and no node of rest 0 fires twice.
- *The roll with the pool's supply*: a stand-in director that fills the pool by section 9's numbers with nodes of scope "scene", wait 1 to 3, lifetime 12, no condition. At every reply it passes when each level's share is within 0.05 of the figures above. At every 5th reply the shares are reported, not judged.

**The live run**, on a live model, not part of the tests.

*The pilot*: one run at Balanced, every reply, 20 turns, and one at Balanced, every 5th reply, 20 turns; both read whole before anything else. It passes when:

- the setup run answered at the first try, and no answer was cut by the token limit;
- no node was refused for a reason section 7 says is mended;
- at least 5 nodes fired at every reply, of at least 2 kinds, and there were no 4 turns in a row without a ready node;
- no node fired on the turn it was invented;
- no fired node and no Scene line contradicts where the chat is, in either run;
- the director gave a line on at most 5 of 20 turns, and none holds speech or a happening;
- no fired text tells the same happening as an earlier one of the run.

*The runs*: Off, Balanced and Total chaos, every reply, five runs each, 20 turns, one card and one opening the run builds. The user is played by a model with one fixed instruction (one or two sentences; reacts to what just happened; follows its errand; starts nothing new), so a story can turn and what a node brought in is answered.

*Counted by code*, from the stored records: firings, refusals, pool size per turn, the wait and the tokens added per reply, the room the kept states take.

*Judged by a model that does not know the dial*, one fixed question per item, each item judged twice:

- (a) per reply, given the user's message and the reply only: the events in the reply that the message did not ask for. Summed per run.
- (b) per fired node, given the node's text and that turn's reply only: whether the reply shows it. A share per level.
- (r) per run, given the fired texts of the run in order: how many tell the same happening as an earlier one.
- (c) per level, at turns 10 and 20, given each run's chat up to that turn with nothing of NODES in it: five facts per run (place, who is present, what is being tried, what is known, the last event), and per pair of runs how many of the five differ. A mean per level, 0 to 5.

*It passes when*:

- the two judgings of each measure agree within a fifth on each level's figure; a measure that does not is judged a third time and the two closest taken; if no two agree, that measure failed;
- (a): Balanced is at least Off plus 4 per run, Total chaos at least Balanced plus 6;
- (b): at least 70 % at Balanced and at Total chaos;
- (r): at most 1 per run;
- (c): Balanced closes at least 30 % of the gap between Off's figure and 5, Total chaos at least 60 %; where Off's figure is above 4.0 the measure cannot tell and is reported as such, neither passed nor failed;
- the added wait per reply, averaged over the run, is below the first build's 7.7 seconds at Balanced.

Before the runs the pilot's tokens are multiplied out; where the runs with their judging would pass the limit set for them, four runs per level are played, not five.

The owner then plays freely and decides: release, change, or take out.

## 16. One module, easy to take out

**The engine** is a crate of its own: the state and how values move, nodes, conditions, timers, the roll, the block, reading and mending the director's answer, the director's instruction text. It knows nothing of the chat, the screens, the database or the model, and is tested alone.

**The run of a turn** (finding the state in force, calling the director, keeping the state) lives with the chats, in one module of `cw-chat`, which says what it needs stored; `cw-store` gives it.

NODES touches the rest of the app at these points only:

1. **A reply's path** (`server/src/api/generate.rs`): one call after the memories are fetched, which runs the turn and gives the block. Write again, versions, delete and "Try another way from here" need no point of their own, as the state hangs on the messages.
2. **Stop**: the director's call listens to it.
3. **The prompt** (`cw-prompt`): one more input, placed with what changes before the newest message, and one more counted part for "Sent to the AI", which is 0 on a reply without a block.
4. **Stored data** (`cw-store`): the steps of the schema for its tables and one file for them; the account's settings hold the switch and what else is the account's.
5. **The server**: one file of routes, for the side panel's part, the two settings and "Start over"; one event to the page when a turn's state is kept.
6. **The crates' order** (`tools/deps.py`): one entry for the crate.
7. **The chat's side panel** (`web/src/chat/panel.ts`): one part, its code in a folder of its own.
8. **Settings and About**: the Experimental section and the five clicks.
9. **"Sent to the AI"**: one line.
10. **The app's texts**: its lines in all twelve languages, in the same commit.
11. **`docs/design.md` and `docs/product.md`**: its lines, marked experimental.

With the switch off, each of these points does nothing. Taking NODES out means removing the crate, the module, the folder and these points, and a step that drops its tables; chats, cards and prompts stay as they are.

## 17. The written form

### What a condition can read

| Written | Is |
|---|---|
| `character.<n>.emotion.<name>` | an emotion, 0 to 1 |
| `character.<n>.body.<name>` | a body value, 0 to 1 |
| `character.<n>.user.<name>` | a value toward the user, 0 to 1 |
| `character.<n>.knows.<topic>` | what the character knows of the topic |
| `character.<n>.sure.<topic>` | how sure it is, 0 to 1 |
| `character.<n>.flag.<name>` | a flag of the character |
| `chat.flag.<name>` | a flag of the chat |
| `chat.goal` | the goal, a text |
| `chat.phase` | `"action"` or `"aftermath"` |
| `chat.time` | the time of day: `"morning"`, `"midday"`, `"afternoon"`, `"evening"` or `"night"` |
| `chat.turn` | the turn counter |

`<n>` is the chat's number for the character; the director is given the numbers with the names. `<name>` is one of section 4's lists. Topics and flag names are letters, digits and underscores, at most 40.

Comparisons: `==`, `!=`, `<`, `<=`, `>`, `>=`; joined by `and`, `or`, `not` and brackets. Compared with: numbers, texts in double quotes, `true`, `false`. Texts know only `==` and `!=`, and upper and lower case count as the same. Example: `character.3.emotion.fear > 0.3 and chat.time == "night" and not chat.flag.door_locked`.

### A node

```
{
  "name": "knock_at_the_door",
  "kind": "event",                 // character | environment | event | pause
  "chance": 0.5,                   // 0.05 to 1: its weight in the draw
  "wait": 2,                       // 1 to 20
  "rest": 0,                       // 0 fires once; 2 to 20 may fire again
  "lasting": 1,                    // 0 to 3
  "lifetime": 12,                  // 1 to 30
  "scope": "scene",                // scene | chat
  "condition": "chat.time == \"night\" and character.3.emotion.fear > 0.3",
  "text": "Someone knocks at the door, three slow knocks.",
  "effects": {
    "values": [ { "path": "character.3.emotion.fear", "change": 0.2 } ],
    "flags":  [ { "path": "chat.flag.visitor_outside", "value": true } ],
    "knows":  [ { "character": 3, "topic": "visitor", "value": "unknown", "sure": 0.3 } ],
    "goal": "Find out who is at the door without opening it.",
    "phase": "action",
    "scene_change": false,
    "event": { "text": "A stranger knocked at night.", "weight": 0.6 }
  },
  "follow_ups": [ ]
}
```

Only "text" must be there. Every other part may be missing, null or empty, and then takes section 5's value. The schema the director's call is held to names the allowed words of "kind", "scope", "phase" and the scene's "time", and allows null for each. A time of day that is none of the five words leaves the old one standing.

### The director's answer

```
{
  "scene": { "place": "the Anchor tavern", "time": "evening", "present": ["Ines Calloway"], "details": ["rain on the windows"] },
  "goal": "Ines decides how much to tell the stranger about the lost boat.",
  "phase": "action",
  "scene_changed": true,
  "values": [ { "path": "character.3.emotion.trust", "change": 0.1 } ],
  "flags":  [ ],
  "knows":  [ ],
  "event":  { "text": "They reached the tavern as the storm broke.", "weight": 0.5 },
  "line":   null,
  "drop":   [ "gull_on_the_quay" ],
  "nodes":  [ ]
}
```

The setup run answers in the same form; its changes of values are taken from 0, and "scene_changed" is not read.

## 18. The director's instruction text

The text below is the system message of the director's call. It is used as written. The build may mend its wording after the pilot of section 15 where the pilot shows the director misreading it, never its meaning, and says in the ticket what it changed and why. `{count}` and `{scene_count}` are the two numbers of section 9; `{level}` is the dial's part.

```
You are the story director of a roleplay chat. You do not write the story. Another model writes every reply; you never write dialogue or narration, and you never tell that model what a character says or does.

Why you exist: a roleplay model always takes the most likely next step, so stories run flat. You keep a stock of nodes: things that could happen and that nobody asked for. The app, not you, rolls dice each turn and now and then lets one of them happen, never on the turn you invent it. You never choose what happens in the next reply.

Your two jobs, answered as one JSON object:

1. Keep the record current. From the newest messages, state the scene: "place", "time" (one of morning, midday, afternoon, evening, night), who is "present" (the names of those with the user right now, on the card or not; whoever has left is not named), up to two "details". State the "goal" (what is being tried right now, one sentence) and the "phase" ("action" while a goal meets resistance, "aftermath" while someone reacts and decides). Set "scene_changed" to true only when the story has moved to another place or jumped in time since the scene in the state. Someone arriving or leaving, or a new topic, is not a change of scene. Move the characters' values to match what just happened, in small steps: a value changes by 0.05 to 0.2, a value toward the user by at most 0.1. Leave out values that did not move. Give an "event" only when something happened that will matter later; otherwise null. Set a flag or write knowledge only when a node's condition needs it.

2. Keep the stock of nodes fresh. You may invent at most {count} new nodes now; if you set "scene_changed" to true, at most {scene_count}. If the number is 0, invent none. Name in "drop" the nodes of the pool that no longer fit the story: at most two, or all that no longer fit if the scene changed.

What a node is:
- Something that could happen in the next turns and that the user did not ask for and does not expect. Not an answer to the user's newest message. Not something the reply would bring anyway. Not a restatement of the card. Nothing like the things listed under "Already happened".
- It must still make sense a few turns from now, whatever the user does next.
- Its "text" tells what happens, in one or two sentences in the present tense, in the language of the chat. No spoken words, no quotation marks. Never what the user's own character does, says, thinks or feels. Name nobody's gender unless the chat has.
- Kinds: "character" (a character begins or does something of their own accord, from a want or an impulse; name the character; never what they answer, tell or reveal), "environment" (the world does something), "event" (something happens: an arrival, a message, an accident, a discovery), "pause" (a quiet moment in which nothing presses). Look at the kinds in the pool and add the scarcest. The pool should always hold one pause or environment node.
- Every node is different from every node in the pool and from every other new one.
- A node belongs to this scene and is gone when the scene changes. Give "scope": "chat" only to a node that fits anywhere the story may go.
- A node happens once. Only a thing that can truly recur (a noise in the night, a pain that comes back) gets "rest": 3 or more.
- Conditions: values start at 0, move slowly and fade, so a condition on a value uses 0.2 to 0.4, for example character.2.emotion.fear > 0.3. About half of the character nodes carry a condition on that character's values or on a flag that an earlier node sets. A node that fits any time has none.
- "chance" is its weight against the other nodes: 0.2 for a rare thing, 0.5 usual, 0.8 for one that should come soon. "wait" is how many turns must pass first, 1 or more. "lifetime" is how many turns it stays possible, usually 8 to 15.
- "lasting": leave it out, unless what happens stays in the room for a moment (the lights stay out: 2). Never more than 3.
- "effects" are what the node changes when it happens: values, a flag for a later node, a new goal, "scene_change": true if it moves the story to another place or time.
- "follow_ups": at most two nodes that become possible only after this one has happened, with their own wait. Use them for consequences.

{level}

The line: "line" is null, on nearly every run. That a scene is tense, sad or guarded is no reason for one: the card and the chat already carry it. Give one only when a value you change in this run now stands against what that character's last message shows, so the next reply would otherwise go on as before: for example their trust has just broken while they still speak warmly. In doubt, null. One short sentence. Never what anyone says or does, never what happens, no quotation marks.

Paths: character.<n>.emotion.<joy|sadness|anger|fear|trust|disgust|surprise|anticipation>, character.<n>.body.<tiredness|hunger|intoxication|arousal|pain|discomfort>, character.<n>.user.<trust|familiarity|attraction|respect|resentment>, all 0 to 1; character.<n>.flag.<name>, chat.flag.<name>, character.<n>.knows.<topic>, character.<n>.sure.<topic>, chat.goal, chat.phase, chat.time, chat.turn. <n> is a character's number as given. Conditions compare paths with numbers, "texts", true or false by ==, !=, <, <=, >, >=, joined by and, or, not and brackets.

The form of your answer; leave out or set to null what you do not use:
{"scene": {"place": "", "time": "", "present": [""], "details": [""]}, "goal": "", "phase": "", "scene_changed": false, "values": [{"path": "", "change": 0.1}], "flags": [{"path": "", "value": true}], "knows": [{"character": 0, "topic": "", "value": "", "sure": 0.5}], "event": {"text": "", "weight": 0.5}, "line": null, "drop": [""], "nodes": [{"name": "", "kind": "", "chance": 0.5, "wait": 1, "rest": 0, "lasting": 0, "lifetime": 12, "scope": "scene", "condition": "", "text": "", "effects": {"values": [], "flags": [], "knows": [], "goal": null, "phase": null, "scene_change": false, "event": null}, "follow_ups": []}]}
```

The dial's part, `{level}`. The shares in it are for the pool as a whole, not for one answer:

- **Gentle**: `How far to go: stay close to the scene. Every node is small: a gesture, a change of mood, a sound, the weather, a memory that surfaces, a quiet moment. Nobody new appears, nothing breaks, nothing arrives. Never set "scene_change".`
- **Balanced**: `How far to go: of the nodes in the pool, two in three are small (a gesture, a mood, the weather, a quiet moment). One in three is a real complication nobody asked for: someone turns up, something goes wrong or is found, news arrives, a plan meets an obstacle. The story keeps its direction but does not run on rails.`
- **Bold**: `How far to go: at least half the nodes in the pool are complications: arrivals, obstacles, discoveries, a character acting on a want of their own that crosses what the user expects. Let scenes end: when a scene has given what it had, a node may move the story elsewhere with "scene_change". The rest are small.`
- **Total chaos**: `How far to go: reach for what is least expected and still possible in this world: a reversal, a secret that comes out, a sudden danger, a character who changes sides, a scene cut short. Most nodes in the pool are large. Do not protect the user's plans. Stay inside the card's world and its tone: chaos is surprise, not nonsense.`

On the setup run this sentence is added before the dial's part: `There is no state yet: this is the first run. Give the scene, goal and phase from the card and the messages, starting values only where the card gives reason for them, and the first nodes; the number for a changed scene holds.`

## 19. Not in version 1

- Nodes written by a card's author, the card's text field for them, and any node editor.
- Checking that a reply used a fired node, and offering it again.
- Bringing back absent people, and a stock of new people.
- Tension as a value; time of day moved by counted turns; weather.
- Life off screen; secrets hidden from a character.
- A story arc the director plans.
- A small decision model that picks the node; a model picker for the director.
- The character's values, the goal or the event log told to the reply's model.
- Conditions that read who is present, the scene's details or the event log.
- Replies the character starts by itself on a timer.
- Turning invented nodes into written ones.

## 20. What changed against the first build

The first build followed the first form of this document. Its nine test runs showed: a node fired on nearly every turn at every level, almost half of the firings were repeats, the director's three lines scripted every reply, the scene in the prompt went stale, texts piled up to 17 a reply, and one run stood still for 8 turns because whole nodes were refused over an empty part. This form changes:

- **The roll** (section 6): one roll per turn at the dial's rate, one node drawn by weight; was a roll per node and one winner per kind. Pressure is one number; was one per kind. The dial's factor on chance and its pressure caps are gone; "chance" is a weight.
- **No firing on the turn of invention** (sections 3 and 5): wait is 1 at least; was 0, rolled at once.
- **Fire once** (section 5): rest 0 means once; a rest for firing again is 2 at least. Scope is "scene" or "chat", scene where missing; "phase" and "once" are gone. A node of the scene fires only on a turn the director ran. Lasting is 0 to 3; lifetime 1 to 30, 12 if missing; "no limit" is gone everywhere.
- **Scene, goal and phase follow the chat** (sections 4, 5 and 7): the director states them on every run and says whether the scene changed; was only through fired nodes. Details are two; were four.
- **The pool stays small** (section 9): a pool size per level, and the director invents only up to it; it may drop nodes, and it is told what already happened.
- **One line, with its purpose** (section 7): at most one, not on two turns running, never speech or happenings; were up to three without a purpose.
- **The block** (section 8): exact words; only what fires now, up to three lasting texts, the scene on a director's turn, the line. The goal, the values in words and the event log's lines are gone from it. No block on a quiet turn.
- **Mended, not refused** (section 7): a node is refused only without a text or with an unreadable condition; was refused for any part out of its limits, an empty phase included.
- **Values** (section 4): values toward the user resist like the others, and one change is limited in size.
- **The director's input and answer are small** (section 7): the state in short, the pool as a list; one event line; flags and knowledge only where a condition needs them.
- **The setup run** is the director's first run with the same answer; its own "start" and "goal" form is gone.
- **The instruction text** is in this document (section 18), a paragraph per level; was one sentence per level, taken from the dial's table.
- **The test** (section 15): a replay without tokens, a pilot at two rhythms, a played user, a judge that does not know the dial.
