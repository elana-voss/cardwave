//! Builds the message list for one generation: the card's sections, the active
//! lorebook entries, as much chat history as fits the context, and the example
//! dialogue in what is left.
//!
//! What stays the same from reply to reply comes first, so the provider's cache
//! of the prompt's start holds (the owner): the system message, the steady
//! lorebook entries, the example dialogue, the history; what changes (tools'
//! note, entries triggered, documents, memory) stands just before the newest
//! message (build spec A7); `cache_at` hands out where the steady start ends.
//! The tools' definitions, sent beside the messages, are counted first.
//! The history is dropped in blocks of an eighth of the context (`history`),
//! counted from the chat's first message (the owner). The reply's room is kept
//! first, then a margin for the estimate's error, the rest converted by the
//! provider's ratio where known (`Room`); then the newest message's room and
//! `MEMORY_ROOM`, so the history does not move as it grows.

use crate::lorebook::{self, Activated};
use crate::macros::{self, MacroContext};
use crate::{Character, ChatState, PromptMessage, Role, Variables, tokens};

mod assemble;
mod history;
mod room;

use room::Room;

/// Share of the context kept free for the reply when no longer reply is asked for.
const REPLY_RESERVE_RATIO: f64 = 0.1;
const EXAMPLE_WRAPPER_SAFETY_MARGIN: usize = 10;
const EXAMPLE_TRUNCATION_SAFETY_RATIO: f64 = 0.95;
/// What follows example dialogue cut short.
const TRUNCATED: &str = "\n...[Example truncated for context limit]";
/// The context a memory note takes at least, in tokens (`tokens::estimate`):
/// what `memory` writes a note to fit.
pub const MEMORY_ROOM: usize = 2_000;

/// Everything a build needs besides the chat itself.
pub struct PromptRequest<'a> {
    /// The model's context window in tokens.
    pub context_size: usize,
    /// Tokens the reply may take, when that is more than a tenth of the context.
    pub max_response_length: Option<usize>,
    pub character: &'a Character,
    /// Text of the unlimited-NSFW section; set when the chat is in that mode.
    pub unlimited_mode: Option<&'a str>,
    /// Text of the scenario-mode section; set when the chat is in that mode.
    pub scenario_mode: Option<&'a str>,
    /// The memory note, as written, a system message of its own just before the newest message.
    pub memory_context: Option<&'a str>,
    /// Pieces of the documents of the chat and of the card, as written (no
    /// macro is expanded in them), a system message before the memory note.
    pub data_context: Option<&'a str>,
    /// What the chat's own tools on for this reply tell the model of them, a
    /// system message just before the newest message, its macros expanded.
    pub tools_advertisement: Option<&'a str>,
    /// A one-off message placed after the chat log.
    pub injected_message: Option<(Role, &'a str)>,
    /// The model writes the user's next message, so an empty last reply stays in.
    pub is_impersonating: bool,
    pub count_tokens: &'a dyn Fn(&str) -> usize,
    /// The provider's tokens per token of `count_tokens`, as its count of an
    /// earlier prompt to the same model showed; None where none is known.
    pub ratio: Option<f64>,
    /// The tools' definitions sent beside the prompt, as sent: counted first in
    /// its room and among its tokens (a `Tools` segment), as they go in any case.
    pub tool_definitions: Option<&'a str>,
    /// The chat model sees no picture: each goes as its description (`history`).
    pub blind: bool,
}

impl<'a> PromptRequest<'a> {
    /// A plain request for `character`, counting tokens with [`tokens::estimate`].
    pub fn new(character: &'a Character, context_size: usize) -> Self {
        Self {
            context_size,
            max_response_length: None,
            character,
            unlimited_mode: None,
            scenario_mode: None,
            memory_context: None,
            data_context: None,
            tools_advertisement: None,
            injected_message: None,
            is_impersonating: false,
            count_tokens: &tokens::estimate,
            ratio: None,
            tool_definitions: None,
            blind: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentKind {
    Identity,
    SystemPrompt,
    NsfwMode,
    ScenarioMode,
    Description,
    Personality,
    Scenario,
    UserPersona,
    Memory,
    CardData,
    Tools,
    PostHistory,
    DepthPrompt,
    WorldInfo,
    Injected,
    ExampleDialogue,
    History,
    CurrentMessage,
}

/// One part of the prompt and what it costs, for display.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub kind: SegmentKind,
    pub tokens: usize,
    pub text: String,
}

/// Where the context went, part by part.
#[derive(Clone, Debug)]
pub struct Breakdown {
    pub context_size: usize,
    pub reserved_reply: usize,
    pub segments: Vec<Segment>,
}

#[derive(Clone, Debug)]
pub struct BuiltPrompt {
    pub messages: Vec<PromptMessage>,
    pub breakdown: Breakdown,
    /// The lorebook entries in the prompt, by their key in the chat's sticky
    /// and cooldown state, in the order they stand there.
    pub lore: Vec<String>,
    /// What the prompt cannot go without and left out as it did not fit.
    pub left_out: Option<LeftOut>,
    /// Where in `messages` the tools' note stands, to be taken out of a
    /// round that offers no tools.
    pub tools_at: Option<usize>,
    /// The messages that end a part of the prompt's start that stays the same
    /// from reply to reply, for a provider's cache mark: the last before the
    /// chat log, and the last before the first part that moves or draws anew
    /// (`assemble`); at most two, in order, none where the first message moves.
    pub cache_at: Vec<usize>,
    /// Where the chat's reading begins: the id of the oldest chat message the
    /// prompt holds, only where older ones were left out; none where the whole
    /// chat was sent.
    pub history_start: Option<String>,
}

/// A part of the prompt it cannot go without that did not fit, with the
/// tokens the prompt would need with it, the reply's room included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftOut {
    /// The system message: the character, the persona, the tools.
    System(usize),
    /// The newest message sent.
    Newest(usize),
    /// The instruction given with the request (`injected_message`).
    Injected(usize),
}

/// Builds the prompt for the next reply in `chat`. Macros may write `chat`'s and
/// the user's `globals` variables, lorebook entries start and end their timed
/// phases in `chat`, and messages get their token counts cached.
pub fn build(
    req: &PromptRequest<'_>,
    chat: &mut ChatState,
    globals: &mut Variables,
) -> BuiltPrompt {
    let reservation = (req.context_size as f64 * REPLY_RESERVE_RATIO) as usize;
    // A reply length near or past the context keeps half of it for the prompt.
    let reserved_reply = req
        .max_response_length
        .map_or(reservation, |max| max.max(reservation))
        .min(req.context_size / 2);
    let mut builder = Builder {
        req,
        chat,
        globals,
        room: Room::new(req.context_size - reserved_reply, req.ratio),
        reserved_reply,
        used: 0,
        segments: Vec::new(),
        messages: Vec::new(),
        depth_insertions: Vec::new(),
        post_history: None,
        depth_prompts: Vec::new(),
        tools: None,
        triggered: None,
        documents: None,
        memory: None,
        injected: None,
        history_cut: false,
        history_start: None,
        left_out: None,
    };
    builder.charge_definitions();
    builder.build_static();
    // The newest message's room, kept while what is recalled for it is added.
    let newest = builder.newest_cost();
    builder.used += newest;
    builder.build_recalled();
    let lore = builder.build_lorebook();
    builder.used -= newest;
    let history = builder.build_history();
    builder.build_examples();
    let (tools_at, cache_at) = builder.assemble(history);
    BuiltPrompt {
        tools_at,
        cache_at,
        messages: builder.messages,
        breakdown: Breakdown {
            context_size: req.context_size,
            reserved_reply,
            segments: builder.segments,
        },
        lore,
        left_out: builder.left_out,
        history_start: builder.history_start,
    }
}

struct Builder<'r, 'a> {
    req: &'r PromptRequest<'a>,
    chat: &'r mut ChatState,
    globals: &'r mut Variables,
    /// What the prompt may take, in the tokens of `count_tokens`.
    room: Room,
    reserved_reply: usize,
    /// Tokens of the prompt so far. The one figure the room is checked
    /// against; segment counts are for display only.
    used: usize,
    segments: Vec<Segment>,
    messages: Vec<PromptMessage>,
    /// Messages to place inside the chat log, with their depth.
    depth_insertions: Vec<(PromptMessage, usize)>,
    post_history: Option<PromptMessage>,
    depth_prompts: Vec<(PromptMessage, usize)>,
    /// The tools' note, the lorebook entries triggered that are not steady,
    /// the documents' pieces and the memory note: just before the newest
    /// message, after every depth insertion, in this order.
    tools: Option<PromptMessage>,
    triggered: Option<PromptMessage>,
    documents: Option<PromptMessage>,
    memory: Option<PromptMessage>,
    injected: Option<PromptMessage>,
    /// Older messages of the chat were left out of the history.
    history_cut: bool,
    /// The id of the oldest message held where the history was cut.
    history_start: Option<String>,
    /// The first part left out that the prompt cannot go without.
    left_out: Option<LeftOut>,
}

/// Appends `<tag>` / content / `</tag>`, each on its own line.
fn add_section(buffer: &mut String, tag: &str, content: &str) {
    if content.is_empty() {
        return;
    }
    buffer.push_str(&format!("<{tag}>\n{content}\n</{tag}>\n"));
}

/// Whether an entry, once in the prompt, is there at every reply: one always
/// given, by no chance and without a cooldown. Such stand at the start.
fn is_steady(entry: &crate::LorebookEntry) -> bool {
    entry.constant && entry.probability >= 100 && entry.cooldown == 0
}

/// The world-info block of `entries`; none without words.
fn world_info(entries: &[String]) -> Option<PromptMessage> {
    let text = entries.join("\n\n");
    let text = text.trim();
    (!text.is_empty())
        .then(|| PromptMessage::new(Role::System, format!("<world_info>\n{text}\n</world_info>")))
}

impl Builder<'_, '_> {
    fn count(&self, text: &str) -> usize {
        (self.req.count_tokens)(text)
    }

    /// `text` with its macros run on the chat's variables, telling whether it drew anew.
    fn expand(&mut self, text: &str, tracking_id: &str) -> macros::Rendered {
        let mut ctx = MacroContext {
            char_name: self.req.character.display_name(),
            user_name: &self.chat.persona_name,
            local: Some(&mut self.chat.local_variables),
            global: Some(&mut *self.globals),
            tracking_id: Some(tracking_id),
            language: None,
            seed: None,
        };
        macros::render(text, &mut ctx)
    }

    /// The chat's `i`th message with its macros run, its draws seeded by its id
    /// so they are the same on every build; one of the messages whose effects
    /// the variables hold already (`ChatState::settled`) is read on copies of them.
    /// Only the clock draws anew in it.
    fn expand_message(&mut self, i: usize) -> macros::Rendered {
        let message = &self.chat.messages[i];
        if !message.content.contains("{{") {
            return macros::Rendered {
                text: message.content.clone(),
                drawn_anew: false,
            };
        }
        let raw = message.content.clone();
        let tracking_id = format!("history_{}", message.id);
        let seed = seed_of(&message.id);
        let mut copies = (i < self.chat.settled)
            .then(|| (self.chat.local_variables.clone(), self.globals.clone()));
        let (local, global) = match &mut copies {
            Some((local, global)) => (local, global),
            None => (&mut self.chat.local_variables, &mut *self.globals),
        };
        let mut ctx = MacroContext {
            char_name: self.req.character.display_name(),
            user_name: &self.chat.persona_name,
            local: Some(local),
            global: Some(global),
            tracking_id: Some(&tracking_id),
            language: None,
            seed: Some(seed),
        };
        macros::render(&raw, &mut ctx)
    }

    /// Adds a section to the system message and records its cost.
    fn add_counted(&mut self, buffer: &mut String, kind: SegmentKind, tag: &str, content: &str) {
        if content.is_empty() {
            return;
        }
        add_section(buffer, tag, content);
        let tokens = self.count(content);
        self.segments.push(Segment {
            kind,
            tokens,
            text: content.to_string(),
        });
    }

    /// The system message, where it fits, then what stands after the chat (`build_later`).
    fn build_static(&mut self) {
        let recorded = self.segments.len();
        let system = self.character_text();
        if !system.is_empty() {
            let rendered = self.expand(&system, "system");
            let content = rendered.text.trim().to_string();
            let tokens = self.count(&content);
            if self.fits(tokens) {
                self.used += tokens;
                self.messages.push(PromptMessage {
                    drawn_anew: rendered.drawn_anew,
                    ..PromptMessage::new(Role::System, content)
                });
            } else {
                self.segments.truncate(recorded);
                self.left_out = Some(LeftOut::System(self.needed(tokens)));
            }
        }
        self.build_later();
    }

    /// The tools' note, the memory note and the documents' pieces, each where
    /// it fits. The latter two are given as written: their `{{…}}` is no macro, and a memory is not
    /// rolled anew at each reply.
    fn build_recalled(&mut self) {
        let req = self.req;
        if let Some(text) = req.tools_advertisement.filter(|text| !text.is_empty()) {
            let content = self.expand(text, "tools").text.trim().to_string();
            if self.record(SegmentKind::Tools, &content) {
                self.tools = Some(PromptMessage::new(Role::System, content));
            }
        }
        if let Some(text) = req.memory_context.filter(|text| !text.is_empty()) {
            let content = format!("[Memory]\n{text}");
            let tokens = self.count(&content);
            // Its whole budget where that fits, else what it takes.
            let room = [tokens.max(MEMORY_ROOM), tokens]
                .into_iter()
                .find(|room| self.fits(*room));
            if let Some(room) = room {
                self.used += room;
                self.segments.push(Segment {
                    kind: SegmentKind::Memory,
                    tokens,
                    text: text.to_string(),
                });
                self.memory = Some(PromptMessage::new(Role::System, content));
            }
        }
        if let Some(text) = req.data_context.filter(|text| !text.is_empty()) {
            let mut buffer = String::new();
            add_section(&mut buffer, "supplemental_data_context", text);
            let content = buffer.trim().to_string();
            if self.record(SegmentKind::CardData, &content) {
                self.documents = Some(PromptMessage::new(Role::System, content));
            }
        }
    }

    /// The system message's sections of the character, its modes and the
    /// user's persona, counted, as written (macros unexpanded).
    fn character_text(&mut self) -> String {
        let req = self.req;
        let card = req.character;
        let mut system = String::new();

        if !card.name.is_empty() {
            let identity = format!("You are {}.", card.name);
            self.add_counted(&mut system, SegmentKind::Identity, "identity", &identity);
        }
        self.add_counted(
            &mut system,
            SegmentKind::SystemPrompt,
            "system_prompt",
            &card.system_prompt,
        );
        if let Some(text) = req.unlimited_mode {
            self.add_counted(
                &mut system,
                SegmentKind::NsfwMode,
                "unlimited_nsfw_mode",
                text,
            );
        }
        if let Some(text) = req.scenario_mode {
            self.add_counted(
                &mut system,
                SegmentKind::ScenarioMode,
                "scenario_mode",
                text,
            );
        }
        self.add_counted(
            &mut system,
            SegmentKind::Description,
            "description",
            &card.description,
        );
        self.add_counted(
            &mut system,
            SegmentKind::Personality,
            "personality",
            &card.personality,
        );
        self.add_counted(
            &mut system,
            SegmentKind::Scenario,
            "scenario",
            &card.scenario,
        );

        let persona_name = self.chat.persona_name.trim();
        let persona_description = self.chat.persona_description.trim();
        if !persona_name.is_empty() || !persona_description.is_empty() {
            let persona = if persona_description.is_empty() {
                format!("Name: {persona_name}")
            } else {
                format!("Name: {persona_name}\n{persona_description}")
            };
            self.add_counted(
                &mut system,
                SegmentKind::UserPersona,
                "user_persona",
                &persona,
            );
        }

        system
    }

    /// What stands after the chat: the post-history instructions, the notes
    /// at a depth and the injected message.
    fn build_later(&mut self) {
        let req = self.req;
        let card = req.character;
        if !card.post_history_instructions.is_empty() {
            let mut buffer = String::new();
            add_section(
                &mut buffer,
                "post_history_instructions",
                &card.post_history_instructions,
            );
            let content = self.expand(buffer.trim(), "postHistory").text;
            if self.record(SegmentKind::PostHistory, &content) {
                self.post_history = Some(PromptMessage::new(Role::System, content));
            }
        }

        for (i, depth_prompt) in card.depth_prompts.iter().enumerate() {
            if depth_prompt.prompt.is_empty() {
                continue;
            }
            let tracking_id = if i == 0 {
                "depthPrompt".to_string()
            } else {
                format!("depthPrompt_{i}")
            };
            let mut content = self.expand(&depth_prompt.prompt, &tracking_id).text;
            if depth_prompt.role == Role::System {
                let mut buffer = String::new();
                add_section(&mut buffer, "depth_prompt", &content);
                content = buffer.trim().to_string();
            }
            if self.record(SegmentKind::DepthPrompt, &content) {
                self.depth_prompts.push((
                    PromptMessage::new(depth_prompt.role, content),
                    depth_prompt.depth,
                ));
            }
        }

        if let Some((role, text)) = req.injected_message {
            let content = self.expand(text, "injected").text;
            if self.record(SegmentKind::Injected, &content) {
                self.injected = Some(PromptMessage::new(role, content));
            } else {
                let needed = self.needed(self.count(&content));
                self.left_out.get_or_insert(LeftOut::Injected(needed));
            }
        }
    }

    /// Adds the lorebook entries that apply and fit. Returns their keys.
    fn build_lorebook(&mut self) -> Vec<String> {
        let card = self.req.character;
        let candidates = lorebook::evaluate(card, self.chat);
        let budget = card.lorebook.as_ref().map_or(0, |book| book.token_budget);
        let mut budget_used = 0;
        let mut accepted: Vec<(Activated<'_>, String, bool)> = Vec::new();
        let mut world_info_tokens = 0;
        let mut world_info_text = Vec::new();

        // Candidates come in budget order; one that does not fit is skipped and
        // the smaller ones after it still get their chance.
        for candidate in candidates {
            let rendered = self.expand(&candidate.content, &format!("lorebook_{}", candidate.uid));
            let content = rendered.text;
            let cost = self.count(&content);
            if !self.fits(cost) {
                continue;
            }
            let ignore_budget = candidate.entry.ignore_budget;
            if !ignore_budget && budget > 0 && budget_used + cost > budget {
                continue;
            }
            self.used += cost;
            world_info_tokens += cost;
            world_info_text.push(content.clone());
            if !ignore_budget {
                budget_used += cost;
            }
            accepted.push((candidate, content, rendered.drawn_anew));
        }

        lorebook::commit_timed_effects(self.chat, accepted.iter().map(|(candidate, ..)| candidate));
        accepted.sort_by_key(|(candidate, ..)| candidate.entry.insertion_order);
        let lore = accepted
            .iter()
            .map(|(candidate, ..)| candidate.uid.clone())
            .collect();

        // Entries either join a world-info block, the steady ones' at the start
        // or the others' before the newest message, or go into the chat log at
        // a depth, where those sharing depth and role become one message.
        let (mut steady, mut triggered) = (Vec::new(), Vec::new());
        let mut steady_drawn = false;
        let mut at_depth: Vec<(usize, Role, String)> = Vec::new();
        for (candidate, content, drawn_anew) in accepted {
            let entry = candidate.entry;
            if !entry.at_depth && candidate.depth_override.is_none() {
                if is_steady(entry) {
                    steady_drawn |= drawn_anew;
                    steady.push(content);
                } else {
                    triggered.push(content);
                }
                continue;
            }
            let depth = candidate.depth_override.unwrap_or(entry.depth);
            let role = candidate.role_override.unwrap_or(entry.role);
            match at_depth
                .iter_mut()
                .find(|(d, r, _)| *d == depth && *r == role)
            {
                Some((_, _, existing)) => {
                    existing.push_str("\n\n");
                    existing.push_str(&content);
                }
                None => at_depth.push((depth, role, content)),
            }
        }

        self.messages
            .extend(world_info(&steady).map(|block| PromptMessage {
                drawn_anew: steady_drawn,
                ..block
            }));
        self.triggered = world_info(&triggered);
        for (depth, role, content) in at_depth {
            self.depth_insertions
                .push((PromptMessage::new(role, content), depth));
        }
        if world_info_tokens > 0 {
            self.segments.push(Segment {
                kind: SegmentKind::WorldInfo,
                tokens: world_info_tokens,
                text: world_info_text.join("\n\n").trim().to_string(),
            });
        }
        lore
    }

    /// Adds the card's example dialogue after the system message and the
    /// steady lorebook entries if room is left, cut short when it only fits in part.
    fn build_examples(&mut self) {
        let card = self.req.character;
        if card.mes_example.is_empty() || self.history_cut {
            return;
        }
        let rendered = self.expand(&card.mes_example, "mesExample");
        let mut example = rendered.text;
        let wrapper_cost = self.count("<example_dialogue>\n\n</example_dialogue>");
        let available = self.room.prompt.saturating_sub(self.used);
        if available <= wrapper_cost + EXAMPLE_WRAPPER_SAFETY_MARGIN {
            return;
        }
        let mut content_budget = available - wrapper_cost;
        let example_tokens = self.count(&example);
        if example_tokens > content_budget {
            // Whole blocks of room beside the note that it is cut, so a
            // growing chat cuts the examples anew only now and then.
            let block = self.block();
            content_budget = content_budget.saturating_sub(self.count(TRUNCATED)) / block * block;
            let ratio = content_budget as f64 / example_tokens as f64;
            let chars = example.chars().count() as f64;
            let keep = (chars * ratio * EXAMPLE_TRUNCATION_SAFETY_RATIO).floor() as usize;
            if keep == 0 {
                return;
            }
            let kept: String = example.chars().take(keep).collect();
            example = format!("{kept}{TRUNCATED}");
        }
        if example.is_empty() {
            return;
        }
        let mut buffer = String::new();
        add_section(&mut buffer, "example_dialogue", &example);
        let content = buffer.trim().to_string();
        if self.record(SegmentKind::ExampleDialogue, &content) {
            self.messages.push(PromptMessage {
                drawn_anew: rendered.drawn_anew,
                ..PromptMessage::new(Role::System, content)
            });
        }
    }
}

/// A message's id as a seed (FNV-1a), the same in every build and app version.
fn seed_of(id: &str) -> u64 {
    id.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
