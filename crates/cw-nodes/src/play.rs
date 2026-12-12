//! One turn of NODES, steps 3 to 6 of spec section 3 ([`play_turn`]): the
//! timers, the roll (spec 6) and the node it draws firing, at Total chaos a
//! second draw, the pressure, then fading and lockouts; and its [`Record`].
//!
//! Traps: the director's step 2 comes before; its changes are applied here
//! after step 3's counter and before the roll, so a condition they make true
//! is rolled this turn. Only where `directed` are nodes of scope "scene"
//! ready. The order within a turn and the state's `due`: [`play_turn`].

use crate::consts::SECOND_LIKELIHOOD;
use crate::dice::Dice;
use crate::roll::{Dial, draw, press};
use crate::state::Due;
use crate::turn::{Change, Fired, Record, Turning};
use crate::{Pool, State};

/// Plays the current turn on `state` and `pool`: steps 3 to 6, `director`
/// being step 2's changes, `directed` whether it ran this turn. Gives what
/// was rolled, fired and changed.
///
/// `directed`: the director ran (or its kept answer was played again). A fired
/// node's effects apply at once, and a change of scene it marks ends the scene's
/// nodes at once (keeping this turn's texts), so the second draw sees both; then
/// its follow-ups enter (spec 5's order), so a later change of scene in the turn
/// takes those of scope "scene"; the record still names them as entered. Their
/// wait keeps them from the second draw. A change of scene keeps the old scene
/// until the director describes the new one. The state's `due` is set here: a
/// fired node, a reason still pending on a turn played without the director
/// (Write again after a failed run), or none.
pub fn play_turn(
    state: &mut State,
    pool: &mut Pool,
    dial: Dial,
    dice: &mut Dice,
    director: &[Change],
    directed: bool,
) -> Record {
    pool.step(state);
    let mut turning = state.begin_turn(director);
    let mut turn = Firing::default();
    let roll = draw(state, pool, directed, (dial.rate(), state.pressure()), dice);
    let mut second = None;
    if let Some(name) = &roll.drawn {
        turn.fire(name, state, pool, &mut turning);
        if dial == Dial::TotalChaos {
            let next = draw(state, pool, directed, (SECOND_LIKELIHOOD, 0.0), dice);
            if let Some(name) = &next.drawn {
                turn.fire(name, state, pool, &mut turning);
            }
            second = Some(next);
        }
    }
    let fired = !turn.fired.is_empty();
    press(state, fired);
    // A turn played without the director keeps a reason still pending.
    let pending = if directed { None } else { state.due() };
    state.set_due(fired.then_some(Due::NodeFired).or(pending));
    let mut record = state.end_turn(turning);
    record.roll = roll;
    record.second = second;
    record.fired = turn.fired;
    record.phase_ended = turn.phase_ended;
    record.scene_ended = turn.scene_ended;
    record.follow_ups = turn.entered;
    record.pushed_out = turn.pushed_out;
    record
}

/// What the turn's firings did so far.
#[derive(Default)]
struct Firing {
    fired: Vec<Fired>,
    /// The follow-ups entered, by their names in the pool.
    entered: Vec<String>,
    /// The nodes the cap pushed out for them.
    pushed_out: Vec<String>,
    phase_ended: bool,
    scene_ended: bool,
}

impl Firing {
    /// The drawn node `name` fires: its rest or leaving, its text noted as
    /// happened, its effects on the state at once, a change of scene ending
    /// the scene's nodes; then its follow-ups enter.
    fn fire(&mut self, name: &str, state: &mut State, pool: &mut Pool, turning: &mut Turning) {
        // Drawn from the nodes ready now, so always in the pool.
        let Some(node) = pool.fired(name, state) else {
            return;
        };
        state.happen(node.text());
        let effects = node.effects();
        state.fire(turning, &effects.changes);
        if let Some(goal) = &effects.goal {
            state.set_goal(goal);
        }
        if let Some(phase) = effects.phase
            && phase != state.phase()
        {
            state.set_phase(phase);
            self.phase_ended = true;
        }
        if effects.scene_change {
            state.await_scene();
            pool.scene_ends(Some(state));
            self.scene_ended = true;
        }
        for follow_up in node.follow_ups() {
            let entered = pool.follow_up(follow_up.clone());
            self.entered.push(entered.name);
            (self.pushed_out).extend(entered.pushed.map(|node| node.name().to_string()));
        }
        self.fired.push(Fired {
            name: node.name().to_string(),
            kind: node.kind(),
            effects: effects.clone(),
        });
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value as Json, json};

    use super::*;
    use crate::consts::{EMOTION_FADE, LOCK_TURNS};
    use crate::lists::log;
    use crate::node::testing::{chat, named, over, pool, wins, written};
    use crate::roll::Draw;
    use crate::state::{Emotion, Toward};
    use crate::{Node, Phase, Scene, Target, TimeOfDay, Value};

    /// A node of `kind` that changes nothing but what `with` says.
    fn sure(name: &str, kind: &str, with: Json) -> Node {
        named(
            name,
            over(json!({ "kind": kind, "chance": 1, "effects": {} }), with),
        )
    }

    /// One turn at Balanced, with no director.
    fn play(state: &mut State, pool: &mut Pool, dice: &mut Dice) -> Record {
        play_turn(state, pool, Dial::Balanced, dice, &[], true)
    }

    fn names(pool: &Pool) -> Vec<&str> {
        pool.nodes().map(Node::name).collect()
    }

    fn texts(pool: &Pool) -> Vec<&str> {
        pool.texts().iter().map(|lasting| lasting.name()).collect()
    }

    fn fired(record: &Record) -> Vec<&str> {
        record
            .fired
            .iter()
            .map(|fired| fired.name.as_str())
            .collect()
    }

    fn strings(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn the_same_seed_gives_the_same_turn() {
        let start = pool(
            ["character", "environment", "event", "pause", "character"]
                .iter()
                .enumerate()
                .map(|(at, kind)| named(&format!("n{at}"), json!({ "kind": kind, "chance": 0.5 })))
                .collect(),
        );
        let run = || {
            let (mut state, mut pool, mut dice) = (chat(), start.clone(), Dice::seeded(7));
            let records: Vec<Record> = (0..3)
                .map(|_| play(&mut state, &mut pool, &mut dice))
                .collect();
            (state, pool, records)
        };
        let first = run();
        assert_eq!(first.2[0].roll.ready.len(), 5);
        assert_eq!(first, run());
    }

    #[test]
    fn the_directors_changes_reach_the_state_before_the_roll() {
        let mut pool = pool(vec![sure(
            "afraid",
            "character",
            json!({ "condition": "character.3.emotion.fear > 0.25" }),
        )]);
        let mut state = chat();
        let director = [Change::Value {
            character: "3".to_string(),
            target: Target::Emotion(Emotion::Fear),
            by: 0.3,
        }];
        let record = play_turn(
            &mut state,
            &mut pool,
            Dial::Balanced,
            &mut wins(),
            &director,
            true,
        );
        assert_eq!(fired(&record), ["afraid"]);
    }

    #[test]
    fn one_node_fires_a_turn_and_the_one_not_drawn_does_not_rest() {
        let mut pool = pool(vec![
            sure("a", "character", json!({ "rest": 3 })),
            sure("b", "character", json!({ "rest": 3 })),
        ]);
        let (mut state, mut dice) = (chat(), wins());
        let record = play(&mut state, &mut pool, &mut dice);
        assert_eq!(record.roll.ready, strings(&["a", "b"]));
        assert_eq!(fired(&record), ["a"]);
        assert_eq!(record.second, None);
        let next = play(&mut state, &mut pool, &mut dice);
        assert_eq!(next.roll.ready, strings(&["b"]));
        assert_eq!(fired(&next), ["b"]);
    }

    #[test]
    fn a_won_roll_with_none_ready_says_so_and_the_pressure_still_rises() {
        let (mut state, mut pool, mut dice) = (chat(), Pool::default(), wins());
        let first = play(&mut state, &mut pool, &mut dice);
        let second = play(&mut state, &mut pool, &mut dice);
        let none = |pressure: f64| Draw::new((0.35, pressure), true, vec![], None);
        assert_eq!([first.roll, second.roll], [none(0.0), none(0.05)]);
        assert_eq!(state.pressure(), 0.1);
    }

    #[test]
    fn at_total_chaos_a_second_node_is_drawn_from_those_ready_after_the_first() {
        let mut pool = pool(vec![
            sure(
                "move",
                "event",
                json!({ "rest": 2, "effects": { "scene_change": true,
                    "values": [ { "path": "character.3.emotion.fear", "change": 0.5 } ] } }),
            ),
            sure("idle", "pause", json!({ "scope": "scene" })),
            sure(
                "afraid",
                "character",
                json!({ "condition": "character.3.emotion.fear > 0.4" }),
            ),
        ]);
        let mut state = chat();
        let record = play_turn(
            &mut state,
            &mut pool,
            Dial::TotalChaos,
            &mut Dice::fixed(&[0.0, 0.0, 0.49, 0.0]),
            &[],
            true,
        );
        assert_eq!(record.roll.ready, strings(&["move", "idle"]));
        // The scene's node left with the change of scene, the moved fear
        // made the third ready.
        assert_eq!(
            record.second,
            Some(Draw::new(
                (0.5, 0.0),
                true,
                strings(&["afraid"]),
                Some("afraid".into()),
            ))
        );
        assert_eq!(fired(&record), ["move", "afraid"]);
        assert!(record.scene_ended);
        assert_eq!(state.pressure(), 0.0);
    }

    #[test]
    fn a_change_of_scene_at_the_second_draw_takes_the_first_firings_scene_follow_ups() {
        let mut pool = pool(vec![
            sure(
                "seed",
                "event",
                json!({ "follow_ups": [
                    { "name": "here", "text": "A scene's knock.", "scope": "scene" },
                    { "name": "anywhere", "text": "A chat's knock.", "scope": "chat" }
                ] }),
            ),
            sure(
                "move",
                "event",
                json!({ "effects": { "scene_change": true } }),
            ),
        ]);
        let mut state = chat();
        let record = play_turn(
            &mut state,
            &mut pool,
            Dial::TotalChaos,
            &mut wins(),
            &[],
            true,
        );
        assert_eq!(fired(&record), ["seed", "move"]);
        assert_eq!(names(&pool), ["anywhere"]);
    }

    #[test]
    fn a_firing_is_noted_as_happened_and_makes_the_director_due() {
        let mut pool = pool(vec![sure(
            "slam",
            "event",
            json!({ "rest": 2, "text": "A door slams." }),
        )]);
        let (mut state, mut dice) = (chat(), wins());
        play(&mut state, &mut pool, &mut dice);
        assert_eq!(state.happened(), ["A door slams."]);
        assert_eq!(state.due(), Some(Due::NodeFired));
        // Resting: nothing fires.
        play(&mut state, &mut pool, &mut dice);
        assert_eq!(state.happened(), ["A door slams."]);
        assert_eq!(state.due(), None);
    }

    #[test]
    fn a_winner_changes_the_state_rests_lasts_and_seeds_its_follow_ups() {
        let follow_up = written(json!({ "name": "after", "wait": 2, "condition": "" }));
        let mut pool = pool(vec![sure(
            "a",
            "character",
            json!({
                "rest": 2,
                "effects": { "values": [ { "path": "character.3.user.trust", "change": 0.25 } ] },
                "follow_ups": [ follow_up ]
            }),
        )]);
        let (mut state, mut dice) = (chat(), wins());
        let record = play(&mut state, &mut pool, &mut dice);
        assert_eq!(record.follow_ups, ["after"]);
        let trust = Target::Toward(Toward::Trust);
        assert_eq!(
            state.character("3").map(|three| three.value(trust)),
            Some(0.25)
        );
        assert_eq!(texts(&pool), ["a"]);
        assert_eq!(names(&pool), ["a", "after"]);
        // Resting, and the follow-up waiting its turn.
        assert!(play(&mut state, &mut pool, &mut dice).roll.ready.is_empty());
    }

    #[test]
    fn a_follow_up_whose_name_is_taken_enters_under_a_new_one() {
        let follow_up = written(json!({ "name": "after", "wait": 5, "scope": "chat" }));
        let mut pool = pool(vec![sure(
            "a",
            "character",
            json!({ "rest": 2, "follow_ups": [ follow_up ] }),
        )]);
        let (mut state, mut dice) = (chat(), wins());
        assert_eq!(play(&mut state, &mut pool, &mut dice).follow_ups, ["after"]);
        for _ in 0..2 {
            play(&mut state, &mut pool, &mut dice);
        }
        let again = play(&mut state, &mut pool, &mut dice);
        assert_eq!(fired(&again), ["a"]);
        assert_eq!(again.follow_ups, ["node_1"]);
        assert_eq!(names(&pool), ["a", "after", "node_1"]);
    }

    #[test]
    fn a_change_of_phase_is_recorded_and_takes_no_node() {
        let mut pool = pool(vec![
            sure("idle", "pause", json!({ "scope": "scene", "wait": 5 })),
            sure(
                "turn",
                "event",
                json!({ "rest": 2, "effects": { "phase": "aftermath" } }),
            ),
        ]);
        let mut state = chat();
        let record = play(&mut state, &mut pool, &mut wins());
        assert_eq!(fired(&record), ["turn"]);
        assert!(record.phase_ended);
        assert_eq!(state.phase(), Phase::Aftermath);
        assert_eq!(names(&pool), ["idle", "turn"]);
        assert_eq!(texts(&pool), ["turn"]);
    }

    #[test]
    fn a_change_of_scene_removes_the_scenes_nodes_and_awaits_its_description() {
        let mut pool = pool(vec![
            sure("idle", "pause", json!({ "scope": "scene", "wait": 5 })),
            sure(
                "move",
                "event",
                json!({ "rest": 2, "effects": { "scene_change": true } }),
            ),
        ]);
        let mut state = chat();
        let scene = Scene::new(
            "the kitchen",
            Some(TimeOfDay::Night),
            vec!["3".into()],
            vec![],
        );
        state.set_scene(scene.clone());
        let record = play(&mut state, &mut pool, &mut wins());
        assert!(record.scene_ended);
        assert_eq!(names(&pool), ["move"]);
        assert!(state.scene_awaits());
        assert_eq!(state.scene(), &scene);
        state.set_scene(Scene::new(
            "the street",
            Some(TimeOfDay::Night),
            vec![],
            vec![],
        ));
        assert!(!state.scene_awaits());
    }

    #[test]
    fn at_a_scenes_end_this_turns_fired_texts_and_follow_ups_stay() {
        let follow_up = written(json!({ "name": "after", "scope": "scene", "condition": "" }));
        let mut pool = pool(vec![
            sure("also", "character", json!({ "scope": "scene" })),
            sure(
                "turn",
                "event",
                json!({ "scope": "scene", "effects": { "scene_change": true }, "follow_ups": [ follow_up ] }),
            ),
        ]);
        let mut state = chat();
        let record = play_turn(
            &mut state,
            &mut pool,
            Dial::TotalChaos,
            &mut wins(),
            &[],
            true,
        );
        assert_eq!(fired(&record), ["also", "turn"]);
        assert!(record.scene_ended);
        assert_eq!(names(&pool), ["after"]);
        assert_eq!(texts(&pool), ["also", "turn"]);
    }

    #[test]
    fn five_turns_with_fixed_dice() {
        let smile = sure(
            "smile",
            "character",
            json!({ "rest": 2, "lasting": 0, "text": "She smiles.",
                    "effects": { "values": [ { "path": "character.3.user.trust", "change": 0.25 } ] } }),
        );
        let rain = sure(
            "rain",
            "environment",
            json!({ "wait": 5, "lifetime": 9, "text": "It starts to rain.",
                    "effects": {
                        "values": [ { "path": "character.3.emotion.fear", "change": 0.5 } ],
                        "flags": [ { "path": "chat.flag.wet", "value": true } ],
                        "event": { "text": "It rained.", "weight": 0.5 } } }),
        );
        let mut pool = pool(vec![smile.clone(), rain.clone()]);
        // Turn 1 draws smile, 2 and 3 lose with smile resting, 4 draws the
        // second of two, rain, and 5 loses.
        let throws = [0.0, 0.0, 0.9, 0.9, 0.0, 0.9, 0.99];
        let (mut state, mut dice) = (chat(), Dice::fixed(&throws));
        let records: Vec<Record> = (0..5)
            .map(|_| play(&mut state, &mut pool, &mut dice))
            .collect();

        let mut want = chat();
        want.turn = 5;
        want.set("3", Target::Toward(Toward::Trust), 0.25);
        want.set(
            "3",
            Target::Emotion(Emotion::Fear),
            0.5 - EMOTION_FADE[Emotion::Fear as usize],
        );
        if let Some(three) = want.characters.get_mut("3") {
            three.locked_through[Emotion::Anger as usize] = 4 + LOCK_TURNS;
        }
        want.flags.insert("wet".into(), Value::YesNo(true));
        log(&mut want.events, "It rained.", 4, 0.5);
        want.happen("She smiles.");
        want.happen("It starts to rain.");
        want.set_pressure(0.05);
        assert_eq!(state, want);

        let turn = |turn: u64, pressure: f64, ready: &[&str], drawn: Option<&Node>| Record {
            turn,
            roll: Draw::new(
                (Dial::Balanced.rate(), pressure),
                drawn.is_some(),
                strings(ready),
                drawn.map(|node| node.name().to_string()),
            ),
            fired: drawn
                .iter()
                .map(|node| Fired {
                    name: node.name().into(),
                    kind: node.kind(),
                    effects: node.effects().clone(),
                })
                .collect(),
            ..Record::default()
        };
        assert_eq!(
            records,
            [
                turn(1, 0.0, &["smile"], Some(&smile)),
                turn(2, 0.0, &[], None),
                turn(3, 0.05, &[], None),
                turn(4, 0.05 + 0.05, &["smile", "rain"], Some(&rain)),
                turn(5, 0.0, &["smile"], None),
            ]
        );
        assert_eq!(names(&pool), ["smile"]);
        assert_eq!(texts(&pool), ["rain"]);
    }

    #[test]
    fn the_turns_record_is_read_back_from_json_as_it_was() {
        let follow_up = written(json!({ "name": "after" }));
        let mut pool = pool(vec![named(
            "a",
            json!({ "kind": "event", "chance": 1, "follow_ups": [ follow_up ] }),
        )]);
        let mut state = chat();
        let record = play(&mut state, &mut pool, &mut wins());
        assert_eq!(record.fired.len(), 1);
        let json = serde_json::to_string(&record).unwrap();
        assert_eq!(serde_json::from_str::<Record>(&json).unwrap(), record);
    }
}
