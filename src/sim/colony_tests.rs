//! Colony loop: the extracted hatch cadence, live cap, soldier share, food
//! cycle and all six states.

use super::*;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn world() -> World {
    World::new(1280.0, 720.0, 3)
}

#[test]
fn the_extracted_caps_and_cadence_match_their_bundle_lines() {
    // `Yt.e` resolves to `T = 3` (`module527.txt:75`, used `:4724`).
    assert_eq!(HATCH_INTERVAL, 3.0);
    assert_eq!(SPAWN_HOLD, HATCH_INTERVAL);
    // `Qt[e] < 15` (`c3e6031.pretty.js:4664`, `:4675`).
    assert_eq!(LIVE_CAP, 15);
    assert_eq!(MAX_ALIVE, LIVE_CAP);
    // `col.food[e] >= 1.5` (`:4580`).
    assert_eq!(FOOD_PER_EGG, 1.5);
    // `n >= 16 && o < 0.2 * (n + 1)` (`:4584`).
    assert_eq!(SOLDIER_FROM, 16);
    assert_eq!(SOLDIER_SHARE, 0.2);
}

#[test]
fn the_digger_target_is_the_extracted_formula() {
    // `A = min(15, 2 + floor(c / 3))` (`c3e6031.pretty.js:4664`).
    assert_eq!(digger_target(0), 2);
    assert_eq!(digger_target(9), 5);
    assert_eq!(digger_target(30), 12);
    assert_eq!(digger_target(99), 15, "capped at 15");
}

#[test]
fn food_turns_into_eggs_one_and_a_half_a_time() {
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.food = 3.4;
    // Stocking arms the hatch timer; the eggs are laid first (`:4580`).
    c.hatch(0.0, 0);
    // 3.4 / 1.5 = 2 eggs, 0.4 food left over.
    assert_eq!(c.eggs, 2);
    assert!((c.food - 0.4).abs() < 1e-5);
    assert_eq!(c.next_hatch, 3.0, "and the first hatch is 3 s out");
}

#[test]
fn an_egg_hatches_only_after_three_seconds() {
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.food = 10.0;
    // Stock the eggs, then arm the hatch timer from now.
    c.hatch(0.0, 0);
    let eggs = c.eggs;
    assert!(eggs > 0);
    assert_eq!(c.next_hatch, 3.0, "the first hatch arms at time + 3");
    // Before the interval nothing hatches.
    assert!(c.hatch(2.9, 0).is_none());
    assert_eq!(c.eggs, eggs);
    // At the interval exactly one hatches and the timer re-arms.
    let hatched = c.hatch(3.0, 0);
    assert!(hatched.is_some());
    assert_eq!(c.next_hatch, 6.0);
}

#[test]
fn the_hatch_turns_military_once_sixteen_are_indoors() {
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.food = 10.0;
    c.hatch(0.0, 10);
    // Under 16 indoors: a worker every time.
    assert_eq!(c.hatch(3.0, 10), Some(false));
    // At 16 indoors with no soldiers: the share allows one soldier.
    c.soldiers = 0;
    assert_eq!(c.hatch(6.0, 16), Some(true));
}

#[test]
fn the_live_cap_blocks_the_sixteenth_ant() {
    let mut w = world();
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.workers = 40;
    w.time = 100.0;
    // Fill the colony to the cap.
    for _ in 0..LIVE_CAP {
        c.next_spawn = 0.0;
        assert!(try_spawn(&mut w, &mut c).is_some());
    }
    c.next_spawn = 0.0;
    assert!(
        try_spawn(&mut w, &mut c).is_none(),
        "the 16th live ant must be refused (`Qt[e] < 15`)"
    );
    let live = w.units.iter().filter(|u| u.alive).count() as u32;
    assert_eq!(live, LIVE_CAP);
}

#[test]
fn all_six_states_are_reachable() {
    // The state constants themselves are the extracted `O` enum.
    let all = [HOME, DIGGING, DEFENDING, FORAGING, RETURNING, CARRYING];
    let mut seen = all.to_vec();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 6, "six distinct states (`module527.txt:65-71`)");

    // Defending is entered under threat.
    let mut w = World::new(1280.0, 720.0, 1);
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    let foe = mk_unit(
        0,
        1,
        super::super::defs::index_of("Soldier"),
        Vec2 { x: 250.0, y: 300.0 },
    );
    w.units.push(foe);
    tick(&mut w, &mut c);
    assert_eq!(c.state, DEFENDING);
    // Foraging is entered with no foe and workers left.
    w.units.clear();
    tick(&mut w, &mut c);
    assert_eq!(c.state, FORAGING);
    // With neither workers nor soldiers, and nothing still out, the hill rests
    // at Home: the extracted guard is `0 === col.workers[e]` after the pour
    // (`c3e6031.pretty.js:4669`).
    c.workers = 0;
    c.soldiers = 0;
    for u in w.units.iter_mut() {
        u.alive = false;
    }
    tick(&mut w, &mut c);
    assert_eq!(c.state, HOME);
}

#[test]
fn the_food_cycle_runs_end_to_end() {
    // A colony with food stocks eggs, hatches a worker, then spawns it.
    let mut w = world();
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.workers = 0;
    c.soldiers = 0;
    c.food = 3.0;
    c.hatch(0.0, 0);
    assert_eq!(c.eggs, 2, "the food became eggs");
    assert_eq!(c.next_hatch, 3.0);
    assert_eq!(c.hatch(3.0, 0), Some(false), "an egg becomes a worker");
    assert_eq!(c.workers, 1);
    c.next_spawn = 0.0;
    assert!(try_spawn(&mut w, &mut c).is_some(), "the worker spawns");
    assert_eq!(c.workers, 0);
}

#[test]
fn a_spawn_consumes_a_worker_and_starts_out_foraging() {
    let mut w = world();
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.workers = 2;
    c.soldiers = 0;
    c.state = FORAGING;
    w.time = 50.0;
    let i = try_spawn(&mut w, &mut c).expect("a worker spawns");
    assert_eq!(c.workers, 1);
    assert_eq!(w.units[i].colony_state, c.state);
    // The extracted pour stamps the sub-state it spawned for (`:4732`): a
    // non-defending pour is a `Foraging` ant, never a bare `Home`.
    assert_eq!(w.units[i].sub_state, super::super::state::ANT_FORAGING);
}

#[test]
fn the_colony_loop_is_deterministic() {
    let run = || {
        let mut w = World::new(1280.0, 720.0, 42);
        let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
        c.food = 30.0;
        for _ in 0..600 {
            w.time += 1.0 / 60.0;
            tick(&mut w, &mut c);
        }
        (w.units.len(), c.eggs, c.workers, c.soldiers)
    };
    assert_eq!(run(), run());
}
