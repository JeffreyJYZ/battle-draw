//! The whole-unit perception -> morale -> brain split (`c3e6031.pretty.js`
//! `:6008-6187`): morale only on think ticks, break before the brain, rally after
//! `minFleeTime`, cached perception fields between thinks, and the holdsNerve guard.

use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::sim::state;
use crate::sim::world::{World, mk_unit};
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;

fn battle_with(brush: &str, at: Vec2) -> Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, 1);
    b.started = true;
    let u = mk_unit(0, 0, index_of(brush), at);
    b.world.units.push(u);
    b
}

fn foe(b: &mut Battle, at: Vec2) {
    let mut f = mk_unit(1, 1, index_of("Soldier"), at);
    f.next_think = u64::MAX;
    b.world.units.push(f);
}

#[test]
fn morale_moves_only_on_a_think_tick() {
    let mut b = battle_with("Soldier", Vec2 { x: 200.0, y: 300.0 });
    b.world.units[0].morale = 0.5;
    b.tick(DT);
    assert_eq!(b.world.units[0].last_think, 1, "did not think on tick 1");
    let after_think = b.world.units[0].morale;
    assert!(after_think > 0.5, "morale did not integrate: {after_think}");
    b.tick(DT);
    assert_ne!(b.world.units[0].last_think, 2, "thought again too soon");
    assert_eq!(
        b.world.units[0].morale, after_think,
        "morale moved on a non-think tick"
    );
}

#[test]
fn perception_rethink_is_the_bundle_cadence() {
    let mut b = battle_with("Soldier", Vec2 { x: 200.0, y: 300.0 });
    b.tick(DT);
    let next = b.world.units[0].next_think;
    assert!(
        (5..=9).contains(&next),
        "nextThink {next} is not tick + 4 + rng.int(5)"
    );
}

#[test]
fn cached_perception_fields_survive_non_think_ticks() {
    let mut b = battle_with("Soldier", Vec2 { x: 200.0, y: 300.0 });
    foe(&mut b, Vec2 { x: 260.0, y: 300.0 });
    b.world.records.fear.splat_noise(200.0, 300.0, 0.8, 200.0);
    b.tick(DT);
    let u = &b.world.units[0];
    assert!(
        u.fear > 0.0 || u.threat > 0.0 || u.noise > 0.0,
        "nothing cached"
    );
    let (fear, noise, tx, ty, total, odds) =
        (u.fear, u.noise, u.threat_x, u.threat_y, u.threat, u.odds);
    assert!(noise > 0.0, "noise never sampled");
    assert!(odds > 0.0, "odds never sampled");
    // Move the foe on top of it and add more fear: a non-think tick must not resample.
    b.world.units[1].pos = Vec2 { x: 201.0, y: 300.0 };
    b.world.records.fear.splat_noise(200.0, 300.0, 10.0, 200.0);
    b.tick(DT);
    let u = &b.world.units[0];
    assert_eq!(
        (u.fear, u.noise, u.threat_x, u.threat_y, u.threat, u.odds),
        (fear, noise, tx, ty, total, odds),
        "a non-think tick resampled perception"
    );
    // Forcing a think updates them.
    b.world.units[0].next_think = 0;
    b.tick(DT);
    assert_ne!(b.world.units[0].noise, noise, "forced think kept the cache");
}

#[test]
fn a_break_writes_flee_before_the_brain_moves() {
    let mut b = battle_with("Soldier", Vec2 { x: 200.0, y: 300.0 });
    foe(&mut b, Vec2 { x: 260.0, y: 300.0 });
    b.world.units[0].morale = 0.0;
    let x0 = b.world.units[0].pos.x;
    b.tick(DT);
    assert_eq!(b.world.units[0].state, state::FLEE, "did not break");
    assert!(
        b.world.units[0].pos.x < x0,
        "the brain did not run the flee branch: {} -> {}",
        x0,
        b.world.units[0].pos.x
    );
    assert!(
        b.world.units[0].target.is_some(),
        "the foe was never perceived"
    );
}

#[test]
fn a_break_splats_exactly_panic_fear_over_seventy() {
    // On a fear cell centre, so bilinear sampling reads the splat at falloff 1.
    let mut b = battle_with("Soldier", Vec2 { x: 220.0, y: 300.0 });
    b.world.units[0].morale = 0.0;
    b.world.units[0].bravery = 1.0;
    b.tick(0.0);
    assert_eq!(b.world.units[0].state, state::FLEE);
    let got = b.world.records.fear.sample(0, 220.0, 300.0);
    let want = crate::sim::morale::for_unit("Soldier").panic_fear;
    assert!((got - want).abs() < 1e-6, "panic splat {got}, want {want}");
    let out = b.world.records.fear.sample(0, 220.0 + 70.0 + 20.0, 300.0);
    assert_eq!(out, 0.0, "the splat reached past 70 px");
}

fn rallied(state: u8, state_time: f32, morale: f32) -> u8 {
    let mut w = World::new(600.0, 600.0, 1);
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 200.0, y: 300.0 });
    u.state = state;
    u.state_time = state_time;
    u.morale = morale;
    u.bravery = 1.0;
    w.units.push(u);
    w.tick = 5;
    w.units[0].last_think = 5;
    super::pass(&mut w, DT);
    w.units[0].state
}

#[test]
fn rally_waits_for_min_flee_time() {
    assert_eq!(
        rallied(state::FLEE, 1.0, 1.0),
        state::FLEE,
        "rallied too early"
    );
    assert_eq!(
        rallied(state::FLEE, 3.0, 1.0),
        state::IDLE,
        "did not rally past minFleeTime"
    );
}

#[test]
fn a_fleeing_unit_never_splats_again() {
    let mut w = World::new(600.0, 600.0, 1);
    let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 200.0, y: 300.0 });
    u.state = state::FLEE;
    u.morale = 0.0;
    u.state_time = 0.0;
    w.units.push(u);
    w.tick = 1;
    w.units[0].last_think = 1;
    super::pass(&mut w, DT);
    assert_eq!(w.units[0].state, state::FLEE);
    assert_eq!(
        w.records.fear.sample(0, 200.0, 300.0),
        0.0,
        "a fleeing unit splatted a second panic"
    );
}

#[test]
fn cheetah_holds_nerve_while_pouncing_and_the_giant_now_breaks() {
    let mut w = World::new(600.0, 600.0, 1);
    let mut cheetah = mk_unit(0, 0, index_of("Cheetah"), Vec2 { x: 200.0, y: 300.0 });
    cheetah.morale = 0.0;
    cheetah.cheetah.sub_state = crate::sim::cheetah::SUB_CHARGE;
    let mut giant = mk_unit(1, 0, index_of("Giant"), Vec2 { x: 400.0, y: 300.0 });
    giant.morale = 0.0;
    w.units.push(cheetah);
    w.units.push(giant);
    w.tick = 1;
    w.units[0].last_think = 1;
    w.units[1].last_think = 1;
    super::pass(&mut w, DT);
    assert_ne!(w.units[0].state, state::FLEE, "a pouncing Cheetah broke");
    assert_eq!(
        w.units[1].state,
        state::FLEE,
        "the Giant still held its nerve"
    );
}

#[test]
fn a_released_cheetah_breaks() {
    let mut w = World::new(600.0, 600.0, 1);
    let mut cheetah = mk_unit(0, 0, index_of("Cheetah"), Vec2 { x: 200.0, y: 300.0 });
    cheetah.morale = 0.0;
    cheetah.cheetah.sub_state = crate::sim::cheetah::SUB_NONE;
    w.units.push(cheetah);
    w.tick = 1;
    w.units[0].last_think = 1;
    super::pass(&mut w, DT);
    assert_eq!(
        w.units[0].state,
        state::FLEE,
        "a released Cheetah never broke"
    );
}
