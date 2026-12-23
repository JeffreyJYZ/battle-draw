//! Rat brain arms through the production `step` dispatch
//! (`c3e6031.pretty.js:13905-14118`): init draw order, Charge lead pursuit,
//! Engage bite damage, the plague and undead arms, the idle pause, the goal
//! wobble, Flee, stun and a non-Rat control.

use crate::sim::defs::index_of;
use crate::sim::rng::Rng;
use crate::sim::state;
use crate::sim::step::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn spawn(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

fn rat(w: &mut World, x: f32, y: f32) -> usize {
    let i = spawn(w, "Rat", 0, x, y);
    w.units[i].react_time = 0.0;
    i
}

#[test]
fn init_draws_half_cooldown_then_signed_wander() {
    let mut w = World::new(800.0, 800.0, 5);
    let i = spawn(&mut w, "Rat", 0, 300.0, 300.0);
    let mut rng = Rng::new(5);
    let cooldown = 0.5 * rng.next_f32();
    let wander = rng.signed();
    super::init(&mut w, i);
    assert_eq!(w.units[i].cooldown.to_bits(), cooldown.to_bits());
    assert_eq!(w.units[i].wander.to_bits(), wander.to_bits());
    assert_eq!(w.rng.next_u64(), rng.next_u64(), "exactly two draws");
}

#[test]
fn a_non_rat_init_draws_nothing() {
    let mut w = World::new(800.0, 800.0, 5);
    let i = spawn(&mut w, "Soldier", 0, 300.0, 300.0);
    let mut rng = w.rng.clone();
    super::init(&mut w, i);
    assert_eq!(w.rng.next_u64(), rng.next_u64());
}

#[test]
fn a_far_target_charges_straight_at_run_speed() {
    let mut w = World::new(800.0, 800.0, 7);
    let i = rat(&mut w, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 500.0, 300.0);
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[i].state, state::CHARGE);
    assert!((w.units[i].anim.fx.goal_vel.x - 120.0).abs() < 1e-3);
    assert!(w.units[i].anim.fx.goal_vel.y.abs() < 1e-3);
}

#[test]
fn a_close_target_orbits_the_lead_point_with_the_wander_offset() {
    let mut w = World::new(800.0, 800.0, 7);
    let i = rat(&mut w, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 345.0, 300.0);
    w.units[i].wander = std::f32::consts::FRAC_PI_2;
    step(&mut w, i, Some(e), None, DT);
    let g = w.units[i].anim.fx.goal_vel;
    assert_eq!(w.units[i].state, state::CHARGE);
    assert!((g.x.hypot(g.y) - 120.0).abs() < 1e-3, "run speed {g:?}");
    assert!(
        g.y < -5.0,
        "the offset swings the goal off the direct line {g:?}"
    );
}

#[test]
fn the_engage_bite_deals_six_plus_the_signed_jitter() {
    let mut w = World::new(800.0, 800.0, 11);
    let i = rat(&mut w, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 308.0, 300.0);
    w.units[i].cooldown = 0.0;
    let mut rng = w.rng.clone();
    let expected = 6.0 + 1.5 * rng.signed();
    let hp = w.units[e].hp;
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[i].state, state::ENGAGE);
    assert!(
        (hp - w.units[e].hp - expected).abs() < 1e-4,
        "lost {}",
        hp - w.units[e].hp
    );
    assert_eq!(w.units[i].stance.attack, 1.0);
}

#[test]
fn a_rat_carrier_spreads_plague_on_the_roll() {
    let mut seen = [false; 2];
    for seed in 0..300u64 {
        let mut w = World::new(800.0, 800.0, seed);
        let i = rat(&mut w, 300.0, 300.0);
        // A Rat is a declared plague carrier and cannot catch it (`:13861`),
        // so the victim is a Soldier.
        let e = spawn(&mut w, "Soldier", 1, 308.0, 300.0);
        w.units[i].cooldown = 0.0;
        let mut rng = w.rng.clone();
        let _ = rng.signed();
        let roll = rng.next_f32();
        step(&mut w, i, Some(e), None, DT);
        if roll < 0.35 {
            seen[0] = true;
            assert!(
                w.units[e].plague > 0.0,
                "seed {seed}: roll {roll} must infect"
            );
        } else {
            seen[1] = true;
            assert_eq!(w.units[e].plague, 0.0, "seed {seed}: roll {roll} must not");
        }
    }
    assert!(seen[0] && seen[1], "both roll branches measured");
}

#[test]
fn an_undead_rat_attempts_to_infect_its_victim() {
    let mut hit = false;
    for seed in 0..300u64 {
        let mut w = World::new(800.0, 800.0, seed);
        let i = rat(&mut w, 300.0, 300.0);
        let e = spawn(&mut w, "Rat", 1, 308.0, 300.0);
        w.units[i].cooldown = 0.0;
        w.units[i].undead = true;
        let mut rng = w.rng.clone();
        let _ = rng.signed();
        let _ = rng.next_f32();
        let chance = rng.next_f32();
        step(&mut w, i, Some(e), None, DT);
        if chance < 0.3 {
            hit = true;
            assert!(w.units[e].infection > 0.0, "seed {seed}");
        } else {
            assert_eq!(w.units[e].infection, 0.0, "seed {seed}");
        }
    }
    assert!(hit, "no seed reached the 0.3 infection chance");
}

#[test]
fn a_fleeing_rat_runs_away_at_run_speed() {
    let mut w = World::new(800.0, 800.0, 7);
    let i = rat(&mut w, 300.0, 300.0);
    w.units[i].state = state::FLEE;
    w.units[i].threat_x = 10.0;
    w.units[i].threat = 10.0;
    step(&mut w, i, None, None, DT);
    assert_eq!(w.units[i].state, state::FLEE);
    let g = w.units[i].anim.fx.goal_vel;
    assert!(g.x < -50.0, "must run away from +x threat: {g:?}");
}

#[test]
fn a_stunned_rat_neither_moves_nor_bites() {
    let mut w = World::new(800.0, 800.0, 7);
    let i = rat(&mut w, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 308.0, 300.0);
    w.units[i].stun = 1.0;
    let hp = w.units[e].hp;
    let pos = w.units[i].pos;
    step(&mut w, i, Some(e), None, DT);
    assert_eq!(w.units[e].hp, hp);
    assert_eq!(w.units[i].pos, pos);
}
