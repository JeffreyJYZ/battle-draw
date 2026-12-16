//! The haul itself, beside the play-through tests in `battle_tests_corpse.rs`.

use super::*;
use crate::sim::colony::Colony;
use crate::sim::colony_pour;
use crate::sim::defs;
use crate::sim::state;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn world() -> World {
    World::new(1280.0, 720.0, 3)
}

/// A dead body of `name` at `(x, y)`.
fn corpse(w: &mut World, name: &str, x: f32, y: f32) -> usize {
    let i = w.units.len();
    let mut u = mk_unit(i as u32, 1, defs::index_of(name), Vec2 { x, y });
    u.alive = false;
    u.hp = 0.0;
    w.units.push(u);
    i
}

#[test]
fn a_claim_marks_the_corpse_and_pours_a_carrying_ant() {
    let mut w = world();
    let body = corpse(&mut w, "Soldier", 300.0, 300.0);
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.workers = 4;
    assert!(colony_pour::pour_corpse_claim(&mut w, &mut c));
    assert_eq!(w.units[body].corpse.claimed_by, c.spawning);
    // The poured ant is `Carrying`, aimed at the body, holding its index.
    let ant = w
        .units
        .iter()
        .position(|u| u.haul == Some(body))
        .expect("no carrying ant");
    assert_eq!(w.units[ant].sub_state, state::ANT_CARRYING);
    assert_eq!(c.hauls, vec![(body, ant)]);
}

/// The falling body's `H` (`c3:27633`) derived from food banked against the corpse's worth:
/// fresh 1, half-eaten 0.5, fully banked 0, clamped at both ends.
#[test]
fn the_remaining_meat_falls_with_the_banked_food() {
    assert_eq!(remaining_meat(0.0, 3.0), 1.0, "a fresh body lost meat");
    assert_eq!(
        remaining_meat(1.5, 3.0),
        0.5,
        "a half-eaten body is not 0.5"
    );
    assert_eq!(remaining_meat(3.0, 3.0), 0.0, "a banked body kept meat");
    assert_eq!(
        remaining_meat(6.0, 3.0),
        0.0,
        "the fraction was not clamped low"
    );
    assert_eq!(
        remaining_meat(0.0, 0.0),
        1.0,
        "a worthless body read as eaten"
    );
}

#[test]
fn a_claim_never_takes_a_hill_body() {
    let mut w = world();
    let h = crate::sim::hill::spawn_hill(&mut w, Vec2 { x: 210.0, y: 300.0 }, 1, 2);
    w.units[h].alive = false;
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.workers = 4;
    assert!(
        colony_pour::claim_target(&mut w, &mut c).is_none(),
        "a dead hill must not be eaten"
    );
}

#[test]
fn the_haul_walks_the_ant_onto_the_body_and_banks_it() {
    let mut w = world();
    let body = corpse(&mut w, "Soldier", 260.0, 300.0);
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.workers = 0;
    // Two carrying ants 60 and 50 px out, the Soldier body's whole crew
    // (`hauler_count(1) = 2`): the bank waits for both.
    let mut ants = Vec::new();
    for (k, x) in [200.0f32, 210.0].into_iter().enumerate() {
        let mut ant = mk_unit(9 + k as u32, 0, defs::index_of("Ant"), Vec2 { x, y: 300.0 });
        ant.id = 9 + k as u32;
        ant.colony = c.spawning;
        ant.sub_state = state::ANT_CARRYING;
        ant.haul = Some(body);
        let ai = w.units.len();
        w.units.push(ant);
        c.hauls.push((body, ai));
        ants.push(ai);
    }
    w.units[body].corpse.claimed_by = c.spawning;

    for _ in 0..600 {
        w.time += 1.0 / 60.0;
        step(&mut w, &mut c);
        if w.units[body].corpse.eaten {
            break;
        }
    }
    assert!(
        w.units[body].corpse.eaten,
        "the crew never reached the body"
    );
    // A Soldier's mass is 1, so the extracted `Yt.g * mass` bank is 3. The whole worth was banked,
    // so the body publishes `H = 1 - banked/worth = 0` to the falling-body fade.
    assert!((c.food - 3.0).abs() < 1e-4, "banked {}", c.food);
    assert_eq!(
        w.units[body].corpse.meat, 0.0,
        "a banked body kept its meat"
    );
    assert_eq!(w.units[body].corpse.meat_fraction(), 0.0);
    // And every ant goes back to `Home`, the extracted `u.subState = O.Home`.
    for ai in ants {
        assert_eq!(w.units[ai].sub_state, state::ANT_HOME);
        assert_eq!(w.units[ai].haul, None);
    }
    assert!(c.hauls.is_empty(), "the claim was never released");
}

#[test]
fn a_haul_whose_corpse_is_eaten_is_dropped() {
    let mut w = world();
    let body = corpse(&mut w, "Soldier", 260.0, 300.0);
    let mut ant = mk_unit(9, 0, defs::index_of("Ant"), Vec2 { x: 200.0, y: 300.0 });
    ant.colony = 1;
    ant.haul = Some(body);
    ant.sub_state = state::ANT_CARRYING;
    let ai = w.units.len();
    w.units.push(ant);
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.hauls.push((body, ai));
    w.units[body].corpse.eaten = true;
    step(&mut w, &mut c);
    assert!(c.hauls.is_empty(), "a stale haul was kept");
    assert_eq!(c.food, 0.0, "an eaten corpse was banked twice");
}

#[test]
fn the_yield_is_the_extracted_three_per_mass() {
    // `Yt.g = 3` (`module527.txt:74`), times the body's mass, halved when burning.
    assert_eq!(worth(1.0, false), 3.0);
    assert_eq!(worth(1.0, true), 1.5);
    assert!((worth(0.6, false) - 1.8).abs() < 1e-5);
    assert!((worth(1.3, false) - 3.9).abs() < 1e-5);
}

#[test]
fn a_stale_claim_is_released() {
    let mut w = world();
    let body = corpse(&mut w, "Soldier", 260.0, 300.0);
    let mut c = Colony::new(0, Vec2 { x: 200.0, y: 300.0 });
    c.workers = 4;
    w.units[body].corpse.claimed_by = 9;
    w.units[body].corpse.claimed_at = 0.0;
    w.time = super::super::colony_consts::CLAIM_DROP + 1.0;
    // The scan drops the stale claim and re-claims it for this colony.
    assert!(colony_pour::claim_target(&mut w, &mut c).is_some());
    assert_eq!(w.units[body].corpse.claimed_by, c.spawning);
}
