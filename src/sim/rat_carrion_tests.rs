//! Rat carrion search, orbit and bite through the production `step` dispatch
//! (`c3e6031.pretty.js:13918-13990`), on this port's dead-unit corpse model.

use crate::sim::defs::index_of;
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

fn corpse(w: &mut World, x: f32, y: f32) -> usize {
    let i = spawn(w, "Rat", 1, x, y);
    w.units[i].alive = false;
    w.units[i].hp = 0.0;
    i
}

#[test]
fn carrion_within_250_is_orbited_at_1_4_walk() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = rat(&mut w, 300.0, 300.0);
    corpse(&mut w, 450.0, 300.0);
    step(&mut w, i, None, None, DT);
    assert_eq!(w.units[i].state, state::ADVANCE);
    let g = w.units[i].anim.fx.goal_vel;
    assert!((g.x - 84.0).abs() < 1e-3, "{g:?}");
    assert!(g.y.abs() < 1e-3, "{g:?}");
}

#[test]
fn the_orbit_angle_carries_the_wander_offset() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = rat(&mut w, 300.0, 300.0);
    corpse(&mut w, 450.0, 300.0);
    w.units[i].wander = std::f32::consts::FRAC_PI_2;
    step(&mut w, i, None, None, DT);
    let g = w.units[i].anim.fx.goal_vel;
    assert!(g.y < -1.0, "the offset turns the orbit off the axis: {g:?}");
    assert!(g.x > 80.0, "{g:?}");
}

#[test]
fn carrion_past_250_is_not_seen() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = rat(&mut w, 300.0, 300.0);
    let c = corpse(&mut w, 600.0, 300.0);
    step(&mut w, i, None, None, DT);
    assert_ne!(w.units[i].state, state::ENGAGE);
    assert_eq!(w.units[c].corpse.meat, 1.0);
}

#[test]
fn the_carrion_filter_rejects_every_ineligible_corpse() {
    type Spoil = fn(&mut crate::sim::world::Unit);
    let cases: [(&str, Spoil); 6] = [
        ("eaten", |u| u.corpse.eaten = true),
        ("gone", |u| u.corpse.gone = true),
        ("raised", |u| u.corpse.raised = true),
        ("claimed", |u| u.corpse.claimed_by = 1),
        ("airborne", |u| u.z = 5.0),
        ("no meat", |u| u.corpse.meat = 0.0),
    ];
    for (label, spoil) in cases {
        let mut w = World::new(800.0, 800.0, 3);
        let i = rat(&mut w, 300.0, 300.0);
        let c = corpse(&mut w, 306.0, 300.0);
        spoil(&mut w.units[c]);
        let meat = w.units[c].corpse.meat;
        step(&mut w, i, None, None, DT);
        assert_ne!(w.units[i].state, state::ENGAGE, "{label}");
        assert_eq!(w.units[c].corpse.meat, meat, "{label}");
    }
}

#[test]
fn a_bite_takes_meat_heals_and_arms_the_cooldown() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = rat(&mut w, 300.0, 300.0);
    let c = corpse(&mut w, 306.0, 300.0);
    w.units[i].hp = 10.0;
    w.units[i].cooldown = 0.0;
    let mut rng = w.rng.clone();
    let cd = 0.35 * rng.range(0.8, 1.25);
    let _roll = rng.next_f32();
    step(&mut w, i, None, None, DT);
    assert_eq!(w.units[i].state, state::ENGAGE);
    assert!((w.units[i].hp - 11.5).abs() < 1e-5);
    let bite = 1.0 / (0.3 * w.units[c].radius * w.units[c].radius);
    assert!((w.units[c].corpse.meat - (1.0 - bite)).abs() < 1e-5);
    assert!(
        (w.units[i].cooldown - (cd - DT)).abs() < 1e-5,
        "{} vs {}",
        w.units[i].cooldown,
        cd - DT
    );
}

#[test]
fn a_bite_caps_the_heal_at_max_hp() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = rat(&mut w, 300.0, 300.0);
    corpse(&mut w, 306.0, 300.0);
    w.units[i].hp = w.units[i].max_hp - 0.5;
    step(&mut w, i, None, None, DT);
    assert_eq!(w.units[i].hp, w.units[i].max_hp);
}

#[test]
fn bites_eat_a_corpse_and_it_stops_being_carrion() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = rat(&mut w, 300.0, 300.0);
    let c = corpse(&mut w, 306.0, 300.0);
    w.units[c].corpse.meat = 0.05;
    step(&mut w, i, None, None, DT);
    assert!(w.units[c].corpse.eaten);
    assert_eq!(w.units[c].corpse.meat, 0.0);
}

#[test]
fn a_quarter_roll_emits_the_bite_strike() {
    let mut seen = [false; 2];
    for seed in 0..50u64 {
        let mut w = World::new(800.0, 800.0, seed);
        let i = rat(&mut w, 300.0, 300.0);
        corpse(&mut w, 306.0, 300.0);
        w.units[i].cooldown = 0.0;
        let mut rng = w.rng.clone();
        let _ = rng.range(0.8, 1.25);
        let roll = rng.next_f32();
        step(&mut w, i, None, None, DT);
        if roll < 0.25 {
            seen[0] = true;
            assert_eq!(w.sounds.written(), 1, "seed {seed}");
        } else {
            seen[1] = true;
            assert_eq!(w.sounds.written(), 0, "seed {seed}");
        }
    }
    assert!(seen[0] && seen[1], "both strike branches measured");
}

#[test]
fn a_running_cooldown_holds_the_bite() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = rat(&mut w, 300.0, 300.0);
    let c = corpse(&mut w, 306.0, 300.0);
    w.units[i].cooldown = 1.0;
    step(&mut w, i, None, None, DT);
    assert_eq!(w.units[i].state, state::ENGAGE);
    assert_eq!(w.units[c].corpse.meat, 1.0);
}

#[test]
fn the_nearest_corpse_is_the_one_bitten() {
    let mut w = World::new(800.0, 800.0, 3);
    let i = rat(&mut w, 300.0, 300.0);
    let near = corpse(&mut w, 306.0, 300.0);
    let far = corpse(&mut w, 312.0, 300.0);
    step(&mut w, i, None, None, DT);
    assert!(w.units[near].corpse.meat < 1.0);
    assert_eq!(w.units[far].corpse.meat, 1.0);
}
