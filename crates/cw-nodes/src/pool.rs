//! The pool (spec sections 5 and 6): the nodes alive in a chat with their
//! running timers, and the lasting texts of fired nodes. Nodes enter through
//! [`Pool::enter`] (its naming and cap there); [`Pool::step`] is a turn's
//! step 3; [`Pool::ready`] says what may be drawn; [`Pool::fired`] starts a
//! winner's rest and lasting text, or takes it out at rest 0; a scene's end
//! and a character leaving take nodes out. Entries keep their order of entry;
//! a stored pool is read back only by `Pool::from_stored`.
//!
//! Traps: spec 5's timers count from the turn of entry: a director's node
//! enters before step 3, which passes it by; a follow-up enters after the
//! roll, counting (entered on 3 with wait 1: drawn from 4; lifetime 12:
//! drawn up to 15, gone at 16's step 3). Rest is kept as the last quiet turn
//! (rest 2 fired on 5: quiet on 6 and 7) and starts a lifetime of rest plus
//! its length (drawn 8 to 19). Lasting texts: [`Pool::fired`].

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::consts::POOL_MOST;
use crate::node::{Node, Origin, Scope};
use crate::state::{Kind, State};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Entry {
    node: Node,
    /// Turns until it may be drawn.
    wait: u32,
    /// Turns it stays after the current one.
    lifetime: u32,
    /// The last turn its rest keeps it quiet; none before it fired.
    quiet_through: Option<u64>,
    /// False until a step 3 has passed it by since its entry.
    counting: bool,
}

/// A fired node's text while it lasts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lasting {
    name: String,
    kind: Kind,
    text: String,
    scope: Scope,
    fired_on: u64,
    /// Turns it stays after the current one.
    left: u32,
}

impl Lasting {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn kind(&self) -> Kind {
        self.kind
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    /// The turn its node fired.
    pub fn fired_on(&self) -> u64 {
        self.fired_on
    }
}

/// The nodes alive in a chat and the fired nodes' lasting texts. Stored by
/// serde; read back only by [`Pool::from_stored`].
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Pool {
    entries: Vec<Entry>,
    /// In the order they fired.
    texts: Vec<Lasting>,
}

/// A node put into the pool.
#[derive(Debug)]
pub struct Entered {
    /// Its name in the pool.
    pub name: String,
    /// The pool named it: its own was missing, unreadable or taken.
    pub named: bool,
    /// The node the cap pushed out, if any.
    pub pushed: Option<Node>,
}

impl Pool {
    /// Puts a read node into the pool before the current turn's step 3.
    ///
    /// Named where its name is missing or taken, never by a lasting text's name;
    /// the cap of 40 pushes out the oldest invented node that never fired, else the
    /// oldest.
    pub fn enter(&mut self, node: Node) -> Entered {
        self.put(node, false)
    }

    /// Puts a fired node's follow-up into the pool after the roll: its
    /// timers count from the next turn's step 3 on.
    pub(crate) fn follow_up(&mut self, node: Node) -> Entered {
        self.put(node, true)
    }

    fn put(&mut self, mut node: Node, counting: bool) -> Entered {
        let named = node.name().is_empty() || self.node(node.name()).is_some();
        if named {
            node.rename(self.free_name());
        }
        let pushed = (self.entries.len() >= POOL_MOST).then(|| {
            let at = self
                .entries
                .iter()
                .position(|entry| {
                    entry.node.origin() == Origin::Invented && entry.quiet_through.is_none()
                })
                .unwrap_or(0);
            self.entries.remove(at).node
        });
        self.entries.push(Entry {
            wait: node.wait(),
            lifetime: node.lifetime(),
            quiet_through: None,
            counting,
            node,
        });
        Entered {
            name: self
                .entries
                .last()
                .map(|entry| entry.node.name().to_string())
                .unwrap_or_default(),
            named,
            pushed,
        }
    }

    /// The first of `node_1`, `node_2`, ... that neither a node in the pool
    /// nor a lasting text holds, so a node given it never takes a text's.
    fn free_name(&self) -> String {
        let taken = |name: &str| {
            self.node(name).is_some() || self.texts.iter().any(|lasting| lasting.name == name)
        };
        let mut number = 1;
        while taken(&format!("node_{number}")) {
            number += 1;
        }
        format!("node_{number}")
    }

    /// Step 3 of a turn: the counter rises; a node whose lifetime ran out
    /// leaves, the others in the pool before this turn count wait and
    /// lifetime down; lasting texts count down and those that are over go.
    pub(crate) fn step(&mut self, state: &mut State) {
        state.turn += 1;
        self.entries.retain_mut(|entry| {
            if !entry.counting {
                entry.counting = true;
                return true;
            }
            if entry.lifetime == 0 {
                return false;
            }
            entry.wait = entry.wait.saturating_sub(1);
            entry.lifetime -= 1;
            true
        });
        self.texts.retain_mut(|lasting| {
            if lasting.left == 0 {
                return false;
            }
            lasting.left -= 1;
            true
        });
    }

    /// The nodes that may be drawn now: wait and rest over, condition
    /// holding, and one of scope "scene" only when `directed` (the director
    /// ran this turn, or its kept answer was played again).
    pub fn ready<'a>(&'a self, state: &'a State, directed: bool) -> impl Iterator<Item = &'a Node> {
        self.entries
            .iter()
            .filter(move |entry| {
                (directed || entry.node.scope() == Scope::Chat)
                    && entry.wait == 0
                    && entry.quiet_through.is_none_or(|quiet| state.turn() > quiet)
                    && entry.node.condition().holds(state)
            })
            .map(|entry| &entry.node)
    }

    /// The node `name` fired in the current turn: its text lasts (in place of
    /// its earlier one); at rest 0 it leaves, else its rest and a new lifetime
    /// start. Returns the node, for its effects and follow-ups; none when it
    /// is not in the pool.
    ///
    /// A lasting text outlives its node and goes early only at its scene's end;
    /// one fired in that turn shows in it only. A node firing again replaces its
    /// text.
    pub(crate) fn fired(&mut self, name: &str, state: &State) -> Option<Node> {
        let at = self
            .entries
            .iter()
            .position(|entry| entry.node.name() == name)?;
        let turn = state.turn();
        let entry = &mut self.entries[at];
        let node = if entry.node.rest() == 0 {
            self.entries.remove(at).node
        } else {
            entry.quiet_through = Some(turn + u64::from(entry.node.rest()));
            entry.lifetime = entry.node.rest() + entry.node.lifetime();
            entry.node.clone()
        };
        self.texts.retain(|lasting| lasting.name != node.name());
        self.texts.push(Lasting {
            name: node.name().to_string(),
            kind: node.kind(),
            text: node.text().to_string(),
            scope: node.scope(),
            fired_on: turn,
            left: node.lasting(),
        });
        Some(node)
    }

    /// A change of scene (spec 5): the nodes and lasting texts tied to it go; with
    /// `shown`, the turn's state where a node marked it, the texts fired in that turn
    /// stay, shown in it only; without, as the director reports it before the new
    /// scene's nodes enter, they go too.
    pub(crate) fn scene_ends(&mut self, shown: Option<&State>) {
        let turn = shown.map(State::turn);
        self.entries
            .retain(|entry| entry.node.scope() != Scope::Scene);
        self.texts.retain_mut(|lasting| {
            if lasting.scope != Scope::Scene {
                return true;
            }
            lasting.left = 0;
            Some(lasting.fired_on) == turn
        });
    }

    /// The director dropped the node `name` (spec 7); its lasting text stays.
    pub(crate) fn drop_node(&mut self, name: &str) {
        self.entries.retain(|entry| entry.node.name() != name);
    }

    /// The character `id` left the chat: the nodes naming it leave.
    pub fn character_left(&mut self, id: &str) {
        self.entries.retain(|entry| !entry.node.names(id));
    }

    pub fn node(&self, name: &str) -> Option<&Node> {
        self.nodes().find(|node| node.name() == name)
    }

    /// The nodes, the oldest first.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.entries.iter().map(|entry| &entry.node)
    }

    /// The nodes with their timers (turns to wait, lifetime, last quiet
    /// turn), the oldest first; for the testing view.
    pub(crate) fn timers(&self) -> impl Iterator<Item = (&Node, u32, u32, Option<u64>)> {
        (self.entries.iter()).map(|e| (&e.node, e.wait, e.lifetime, e.quiet_through))
    }

    /// The lasting texts, in the order their nodes fired.
    pub fn texts(&self) -> &[Lasting] {
        &self.texts
    }

    /// Reads a stored pool back against the stored `state`: every condition
    /// read again; a node whose condition no longer reads is left out, as a
    /// character leaving takes it.
    pub fn from_stored(stored: Json, state: &State) -> Result<Pool, serde_json::Error> {
        let Stored { entries, texts } = Stored::deserialize(stored)?;
        let entries = entries
            .into_iter()
            .filter_map(|mut entry| entry.node.read_again(state).is_ok().then_some(entry))
            .collect();
        Ok(Pool { entries, texts })
    }
}

/// A pool's stored form, its conditions not yet read again.
#[derive(Deserialize)]
struct Stored {
    entries: Vec<Entry>,
    texts: Vec<Lasting>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::node::testing::{chat, named};

    /// A pool holding `nodes`, entered before the timers of the first turn.
    fn pool(nodes: Vec<Node>) -> Pool {
        let mut pool = Pool::default();
        for node in nodes {
            pool.enter(node);
        }
        pool
    }

    /// Whether `node` may be drawn on each turn from 1 to `turns` on a
    /// director's turn, entered on turn `entered` (before its step 3) and
    /// fired on the turns in `fire`; `None` where it has left the pool.
    fn drawable(node: Node, entered: u64, turns: u64, fire: &[u64]) -> Vec<Option<bool>> {
        let name = node.name().to_string();
        let mut state = chat();
        let mut pool = Pool::default();
        let mut node = Some(node);
        (1..=turns)
            .map(|turn| {
                if let Some(node) = node.take_if(|_| turn == entered) {
                    pool.enter(node);
                }
                pool.step(&mut state);
                pool.node(&name)?;
                let ready = pool.ready(&state, true).any(|node| node.name() == name);
                if fire.contains(&state.turn()) {
                    pool.fired(&name, &state);
                }
                Some(ready)
            })
            .collect()
    }

    /// The turns of `drawable`'s result on which the node was ready.
    fn ready_on(drawable: &[Option<bool>]) -> Vec<u64> {
        (1..)
            .zip(drawable)
            .filter(|(_, ready)| **ready == Some(true))
            .map(|(turn, _)| turn)
            .collect()
    }

    /// Whether `name`'s text is shown on each of `turns` turns, fired on turn 1.
    fn shown_by_turn(pool: &mut Pool, name: &str, turns: u64) -> Vec<bool> {
        let mut state = chat();
        (0..turns)
            .map(|_| {
                pool.step(&mut state);
                if state.turn() == 1 {
                    pool.fired(name, &state);
                }
                pool.texts().iter().any(|lasting| lasting.name() == name)
            })
            .collect()
    }

    fn names<'a>(nodes: impl Iterator<Item = &'a Node>) -> Vec<&'a str> {
        nodes.map(Node::name).collect()
    }

    #[test]
    fn wait_1_entered_on_turn_3_is_drawn_from_turn_4_and_wait_2_from_turn_5() {
        let one = drawable(named("a", json!({ "wait": 1 })), 3, 6, &[]);
        assert_eq!(ready_on(&one), [4, 5, 6]);
        let two = drawable(named("a", json!({ "wait": 2 })), 3, 6, &[]);
        assert_eq!(ready_on(&two), [5, 6]);
    }

    #[test]
    fn a_node_never_may_be_drawn_on_the_turn_it_enters() {
        let mut state = chat();
        let mut pool = Pool::default();
        pool.step(&mut state);
        pool.follow_up(named("f", json!({ "wait": 0 })));
        assert_eq!(pool.ready(&state, true).count(), 0);
        let entered = drawable(named("e", json!({ "wait": 0 })), 1, 2, &[]);
        assert_eq!(entered, [Some(false), Some(true)]);
    }

    #[test]
    fn a_follow_up_entered_after_the_roll_counts_from_the_next_turn() {
        let mut state = chat();
        let mut pool = Pool::default();
        for _ in 0..3 {
            pool.step(&mut state);
        }
        pool.follow_up(named("f", json!({ "wait": 1, "lifetime": 4 })));
        let mut ready = vec![];
        for _ in 0..5 {
            pool.step(&mut state);
            ready.push(pool.ready(&state, true).count());
        }
        assert_eq!(ready, [1, 1, 1, 1, 0]);
        assert!(pool.node("f").is_none());
    }

    #[test]
    fn lifetime_12_entered_on_turn_3_is_drawn_up_to_15_and_gone_before_16s_roll() {
        let by_turn = drawable(named("a", json!({ "lifetime": 12 })), 3, 16, &[]);
        assert_eq!(ready_on(&by_turn), (4..=15).collect::<Vec<_>>());
        assert_eq!(by_turn[15], None);
    }

    #[test]
    fn rest_2_fired_on_5_is_quiet_on_6_and_7_and_drawn_8_to_19_in_a_new_lifetime() {
        let node = named("a", json!({ "rest": 2, "lifetime": 12 }));
        let by_turn = drawable(node, 3, 20, &[5]);
        let back: Vec<u64> = (8..=19).collect();
        assert_eq!(ready_on(&by_turn), [vec![4, 5], back].concat());
        assert_eq!(by_turn[19], None);
    }

    #[test]
    fn a_rest_0_node_fires_once_and_leaves() {
        let by_turn = drawable(named("a", json!({ "rest": 0 })), 1, 4, &[2]);
        assert_eq!(by_turn, [Some(false), Some(true), None, None]);
    }

    #[test]
    fn a_scene_node_is_ready_only_when_the_director_ran_a_chat_node_on_any_turn() {
        let mut pool = pool(vec![
            named("scene", json!({ "scope": "scene" })),
            named("chat", json!({ "scope": "chat" })),
        ]);
        let mut state = chat();
        pool.step(&mut state);
        pool.step(&mut state);
        assert_eq!(names(pool.ready(&state, false)), ["chat"]);
        assert_eq!(names(pool.ready(&state, true)), ["scene", "chat"]);
    }

    #[test]
    fn a_name_taken_or_missing_is_given_the_first_free_one() {
        let mut pool = pool(vec![named("a", json!({})), named("node_1", json!({}))]);
        let taken = pool.enter(named("a", json!({})));
        assert_eq!((taken.name.as_str(), taken.named), ("node_2", true));
        let nameless = Node::read(&json!({ "text": "Rain." }), &chat()).unwrap();
        let missing = pool.enter(nameless);
        assert_eq!((missing.name.as_str(), missing.named), ("node_3", true));
        let own = pool.enter(named("b", json!({})));
        assert_eq!((own.name.as_str(), own.named), ("b", false));
        assert_eq!(
            names(pool.nodes()),
            ["a", "node_1", "node_2", "node_3", "b"]
        );
    }

    #[test]
    fn a_given_name_is_never_one_a_lasting_text_still_holds() {
        let nameless = || Node::read(&json!({ "text": "Rain.", "lasting": 3 }), &chat()).unwrap();
        let mut pool = pool(vec![nameless()]);
        let mut state = chat();
        pool.step(&mut state);
        pool.fired("node_1", &state);
        let next = pool.enter(nameless());
        assert_eq!(next.name, "node_2");
        pool.step(&mut state);
        pool.fired("node_2", &state);
        let texts: Vec<&str> = pool.texts().iter().map(Lasting::name).collect();
        assert_eq!(texts, ["node_1", "node_2"]);
    }

    #[test]
    fn a_node_firing_again_replaces_its_lasting_text() {
        let mut pool = pool(vec![named("a", json!({ "rest": 2, "lasting": 1 }))]);
        let mut state = chat();
        for _ in 0..2 {
            pool.step(&mut state);
            pool.fired("a", &state);
        }
        let texts: Vec<u64> = pool.texts().iter().map(Lasting::fired_on).collect();
        assert_eq!(texts, [2]);
    }

    #[test]
    fn a_text_fired_on_its_scenes_last_turn_shows_that_turn_only() {
        let mut pool = pool(vec![
            named("three", json!({ "lasting": 3, "scope": "scene" })),
            named("zero", json!({ "lasting": 0, "scope": "scene" })),
        ]);
        let mut state = chat();
        pool.step(&mut state);
        pool.fired("three", &state);
        pool.fired("zero", &state);
        pool.scene_ends(Some(&state));
        assert_eq!(pool.texts().len(), 2);
        pool.step(&mut state);
        assert!(pool.texts().is_empty());
    }

    #[test]
    fn lasting_0_shows_the_text_on_the_firing_turn_only() {
        let mut pool = pool(vec![named("a", json!({ "lasting": 0 }))]);
        assert_eq!(
            shown_by_turn(&mut pool, "a", 5),
            [true, false, false, false, false]
        );
    }

    #[test]
    fn lasting_2_shows_the_text_on_the_firing_turn_and_two_after() {
        let mut pool = pool(vec![named("a", json!({ "lasting": 2 }))]);
        assert_eq!(
            shown_by_turn(&mut pool, "a", 5),
            [true, true, true, false, false]
        );
    }

    #[test]
    fn a_scene_text_goes_early_when_the_scene_ends() {
        let mut pool = pool(vec![named("a", json!({ "lasting": 3, "scope": "scene" }))]);
        assert_eq!(shown_by_turn(&mut pool, "a", 2), [true; 2]);
        pool.scene_ends(Some(&chat()));
        assert!(pool.texts().is_empty());
    }

    #[test]
    fn a_text_outlives_its_node_by_its_own_count() {
        let mut pool = pool(vec![named("once", json!({ "lasting": 2 }))]);
        let mut state = chat();
        pool.step(&mut state);
        pool.fired("once", &state);
        let mut shown = vec![];
        for _ in 0..3 {
            pool.step(&mut state);
            shown.push((pool.nodes().count(), pool.texts().len()));
        }
        assert_eq!(shown, [(0, 1), (0, 1), (0, 0)]);
    }

    #[test]
    fn a_change_of_scene_takes_the_scenes_nodes_and_texts() {
        let mut pool = pool(vec![
            named(
                "scene",
                json!({ "lasting": 3, "scope": "scene", "rest": 2 }),
            ),
            named("chat", json!({ "lasting": 3, "scope": "chat", "rest": 2 })),
        ]);
        let mut state = chat();
        pool.step(&mut state);
        for name in ["scene", "chat"] {
            pool.fired(name, &state);
        }
        pool.step(&mut state);
        pool.scene_ends(Some(&state));
        assert_eq!(names(pool.nodes()), ["chat"]);
        let texts: Vec<&str> = pool.texts().iter().map(Lasting::name).collect();
        assert_eq!(texts, ["chat"]);
    }

    #[test]
    fn a_chat_node_leaves_by_lifetime_only() {
        let node = named("chat", json!({ "scope": "chat", "lifetime": 4 }));
        let mut pool = pool(vec![node]);
        let mut state = chat();
        let mut alive = vec![];
        for _ in 0..6 {
            pool.step(&mut state);
            pool.scene_ends(Some(&state));
            alive.push(pool.node("chat").is_some());
        }
        assert_eq!(alive, [true, true, true, true, true, false]);
    }

    fn full(fired: &[usize]) -> (Pool, State) {
        let mut pool = pool(
            (0..POOL_MOST)
                .map(|at| named(&format!("n{at}"), json!({ "rest": 2 })))
                .collect(),
        );
        let mut state = chat();
        pool.step(&mut state);
        for at in fired {
            pool.fired(&format!("n{at}"), &state);
        }
        (pool, state)
    }

    #[test]
    fn forty_nodes_fit() {
        let (pool, _) = full(&[]);
        assert_eq!(pool.nodes().count(), POOL_MOST);
    }

    #[test]
    fn the_41st_pushes_out_the_oldest_node_that_never_fired() {
        let (mut pool, _) = full(&[0, 1]);
        let entered = pool.enter(named("last", json!({})));
        assert_eq!(entered.pushed.as_ref().map(Node::name), Some("n2"));
        assert_eq!(pool.nodes().count(), POOL_MOST);
    }

    #[test]
    fn the_41st_pushes_out_the_oldest_when_all_have_fired() {
        let all: Vec<usize> = (0..POOL_MOST).collect();
        let (mut pool, _) = full(&all);
        let entered = pool.enter(named("last", json!({})));
        assert_eq!(entered.pushed.as_ref().map(Node::name), Some("n0"));
        assert_eq!(pool.nodes().last().map(Node::name), Some("last"));
    }

    #[test]
    fn a_character_leaving_takes_the_nodes_naming_it() {
        let mut state = chat();
        state.join("5");
        let naming = Node::read(
            &crate::node::testing::written(
                json!({ "name": "fives", "condition": "character.5.emotion.joy > 0.5" }),
            ),
            &state,
        )
        .unwrap();
        let mut pool = pool(vec![naming, named("other", json!({}))]);
        pool.character_left("5");
        assert_eq!(names(pool.nodes()), ["other"]);
    }

    #[test]
    fn step_3_raises_the_counter_counts_down_and_takes_out_what_ended() {
        let mut pool = pool(vec![named("old", json!({ "lasting": 0 }))]);
        let mut state = chat();
        pool.step(&mut state);
        pool.fired("old", &state);
        pool.enter(named("new", json!({ "wait": 3 })));
        pool.step(&mut state);
        assert_eq!(state.turn(), 2);
        assert!(pool.node("old").is_none());
        assert!(pool.texts().is_empty());
        let new = pool.entries.iter().find(|entry| entry.node.name() == "new");
        assert_eq!(new.map(|entry| entry.wait), Some(3));
    }
}
