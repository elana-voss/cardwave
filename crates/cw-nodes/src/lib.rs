//! NODES' engine, the story director's pure core (docs/nodes-spec.md, sections
//! 3-6, 9 and 16): a chat's and its characters' state ([`State`], a turn's
//! changes in `turn`); a node ([`Node`]) and its `Condition`, read and checked
//! from JSON; the pool ([`Pool`]); the dial ([`Dial`]), the dice ([`Dice`]) and
//! one turn of steps 3 to 6 ([`play_turn`], its [`Record`]); the director's
//! answer ([`Answer`], reasons as codes [`Why`]); the reply's [`block`]; what
//! is kept ([`Kept`], [`KeptAnswer`]), the [`Rhythm`], the testing view
//! ([`view`]) and the director's instructions, schema and due turn
//! ([`director`]). It knows nothing of the chat, screens, database or model,
//! names only `cw-core` of the project's crates; every number is a starting
//! value in [`consts`]. Spec 15's replay is its tests in `replay`.
//!
//! Traps: the turn counter rises in step 3 ([`Pool::step`]), before the turn's
//! changes (both inside `play_turn`); a lockout is kept as its last turn.

mod answer;
mod block;
mod condition;
pub mod consts;
mod dice;
pub mod director;
mod kept;
mod lists;
mod node;
mod play;
mod pool;
#[cfg(test)]
mod replay;
mod roll;
mod state;
mod turn;
mod view;
mod why;

pub use answer::{Answer, Applied, Left, Run, Unread, Verdict};
pub use block::block;
pub(crate) use condition::{Condition, Refusal};
pub use dice::Dice;
pub use director::{Directed, Outcome};
pub use kept::{Kept, KeptAnswer};
pub(crate) use node::Effects;
pub use node::Node;
pub use play::play_turn;
pub use pool::{Entered, Pool};
pub use roll::{Dial, Draw, Rhythm};
pub use state::{
    Body, Character, Due, Emotion, Event, Kind, Known, Phase, Scene, State, Target, TimeOfDay,
    Toward, Value,
};
pub use turn::{Change, Dropped, Fired, Record};
pub use view::{CharacterView, NodeView, ValueView, View, view};
pub use why::Why;
