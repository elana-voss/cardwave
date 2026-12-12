//! Every number of NODES in one place (spec section 4), each named by its spec
//! section: starting values, to be tuned in testing. A rate given per emotion
//! follows `Emotion::ALL`'s order.

/// The lowest and highest a value can be; a change stops at them.
pub const LOWEST: f64 = 0.0;
pub const HIGHEST: f64 = 1.0;

/// Resistance of every value (emotions, body, toward the user), up and down:
/// a change is multiplied by (1 - value x RESISTANCE).
pub const RESISTANCE: f64 = 0.8;

/// The size of one change (spec 4, "Size"): the director's at most so much
/// up or down, a value toward the user's at most so much; a larger one is cut.
pub const DIRECTOR_CHANGE_MOST: f64 = 0.3;
pub const DIRECTOR_TOWARD_MOST: f64 = 0.1;
/// A node's effect at most so much, a value toward the user's so much.
pub const NODE_CHANGE_MOST: f64 = 0.5;
pub const NODE_TOWARD_MOST: f64 = 0.3;

/// What an emotion nothing changed in a turn sinks by: joy, sadness, anger,
/// fear, trust, disgust, surprise, anticipation.
pub const EMOTION_FADE: [f64; 8] = [0.08, 0.05, 0.10, 0.10, 0.03, 0.08, 0.30, 0.05];
/// What a body value nothing changed in a turn sinks by.
pub const BODY_FADE: f64 = 0.05;

/// An emotion risen by more than this in one turn locks its opposite ...
pub const LOCK_RISE: f64 = 0.4;
/// ... for this many turns after it.
pub const LOCK_TURNS: u64 = 3;

/// The longest lists.
pub const KNOWLEDGE_MOST: usize = 50;
pub const FLAGS_MOST: usize = 50;
pub const EVENTS_MOST: usize = 50;
/// A scene's details (spec 4).
pub const DETAILS_MOST: usize = 2;
/// The names present in a scene, on the card or not (Claude: spec 4 and 18
/// name no size; it holds a crowded room and keeps the "Present:" line short).
pub const PRESENT_MOST: usize = 8;
/// What already happened: the texts of the last so many fired nodes (spec 4).
pub const HAPPENED_MOST: usize = 8;

/// The longest texts, in characters.
pub const GOAL_CHARS: usize = 200;
pub const EVENT_CHARS: usize = 200;
/// A text value of a flag or knowledge record (Claude: the spec names no
/// length; an event line's).
pub const VALUE_CHARS: usize = 200;

/// The longest topic or flag name a condition reads, in characters.
pub const NAME_CHARS: usize = 40;
/// How deep brackets and `not` may nest in a condition (Claude: the spec
/// names no depth; it keeps a model's condition from overflowing the stack).
pub const CONDITION_DEPTH: usize = 32;

/// A node's parts (spec 5's table): the least and most each may be, and the
/// value of one missing. Chance is a weight in the draw ...
pub const CHANCE_LIMITS: (f64, f64) = (0.05, 1.0);
pub const CHANCE_DEFAULT: f64 = 0.5;
/// ... wait, rest (0, or from the least on), lasting and lifetime in turns;
/// a missing wait, rest or lasting takes its least ...
pub const WAIT_LIMITS: (u32, u32) = (1, 20);
pub const REST_LIMITS: (u32, u32) = (2, 20);
pub const LASTING_LIMITS: (u32, u32) = (0, 3);
pub const LIFETIME_LIMITS: (u32, u32) = (1, 30);
pub const LIFETIME_DEFAULT: u32 = 12;
/// ... and a lifetime never below the wait plus so many turns.
pub const LIFETIME_OVER_WAIT: u32 = 3;

/// The longest text of a node, in characters; a longer one is cut at a word.
pub const NODE_TEXT_CHARS: usize = 300;
/// The most nodes a pool holds, follow-ups included.
pub const POOL_MOST: usize = 40;
/// The most follow-ups a node carries ...
pub const FOLLOW_UPS_MOST: usize = 2;
/// ... and how deep they nest below it: a follow-up's follow-up carries none.
pub const FOLLOW_UP_DEPTH: usize = 2;

/// The pressure (spec 6) rises by so much each turn no node fires ...
pub const PRESSURE_RISE: f64 = 0.05;
/// ... up to so much.
pub const PRESSURE_MOST: f64 = 0.25;
/// The dial's rate (spec 9), how likely a node fires on a turn: Gentle,
/// Balanced, Bold, Total chaos (`Dial`'s order).
pub const DIAL_RATE: [f64; 4] = [0.15, 0.35, 0.55, 0.85];
/// At Total chaos, the likelihood of a second node after the first (spec 6).
pub const SECOND_LIKELIHOOD: f64 = 0.5;
/// The pool size the director fills to (spec 9), by the same levels.
pub const DIAL_POOL: [usize; 4] = [4, 6, 8, 10];
/// The nodes the director may invent per run (spec 9), by the same levels,
/// times the rhythm's N; twice that for a changed scene. Follow-ups are not
/// counted.
pub const DIAL_NODES: [usize; 4] = [1, 2, 3, 4];
/// The most nodes the director may drop on a run (spec 7), but for one
/// reporting a changed scene.
pub const DROP_MOST: usize = 2;

/// The director's line for the reply: at most so long (spec 7) ...
pub const LINE_CHARS: usize = 160;
/// ... and none where a line was shown on so many turns before (spec 7).
pub const LINE_REST: u64 = 2;
/// The marks that drop a line (Claude); an apostrophe is none.
pub const QUOTATION_MARKS: [char; 12] = [
    '"', '\u{201c}', '\u{201d}', '\u{201e}', '\u{ab}', '\u{bb}', '\u{300c}', '\u{300d}',
    '\u{300e}', '\u{300f}', '\u{2039}', '\u{203a}',
];
/// The widest a written `change` is read, up or down (Claude); the turn then
/// cuts it to its source's size (`DIRECTOR_CHANGE_MOST`, `NODE_CHANGE_MOST`).
pub const CHANGE_MOST: f64 = 1.0;

/// The director's call: the longest it may take, in seconds ...
pub const DIRECTOR_SECONDS: u64 = 20;
/// ... the most tokens its answer may have (Claude) ...
pub const DIRECTOR_TOKENS: u32 = 3_000;
/// ... and the most messages of the branch it is given.
pub const DIRECTOR_MESSAGES: usize = 10;

/// The block's share of the model's window: at most one part in so many.
pub const BLOCK_SHARE: usize = 10;
/// The most lasting texts the block lists (spec 8).
pub const STILL_MOST: usize = 3;
