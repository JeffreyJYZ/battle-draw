//! Production pins for the Flamethrower's wet launch gate
//! (`c3e6031.pretty.js:4843`).
//!
//! The bundle's flame brain still seeks, enters Engage, faces its target and
//! runs every movement helper, then short-circuits on `t.water.wetAt(u, i)`
//! before the launch closure. So wetness may never spend ammo, cooldown, RNG,
//! a projectile, a sound or the attack pose.

use super::attack_ctx;
use super::damage;
use crate::sim::attack_fire_flame::{EMPTY_RELOAD, FLAME_COOLDOWN};
use crate::sim::defs::index_of;
use crate::sim::rng::Rng;
use crate::sim::state;
use crate::sim::step::step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

/// A Flamethrower and a Dragon 134 px away, both dry, or the Flamethrower
/// standing in a pond when `wet`.
fn duel(wet: bool) -> (World, usize, usize) {
    let mut w = World::new(600.0, 400.0, 5);
    if wet {
        w.terrains.push(mk_terrain(
            TerrainKind::Water,
            Vec2 { x: 120.0, y: 200.0 },
            80.0,
        ));
    }
    w.rebuild_water();
    w.units.push(mk_unit(
        0,
        0,
        index_of("Flamethrower"),
        Vec2 { x: 120.0, y: 200.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Dragon"),
        Vec2 { x: 240.0, y: 200.0 },
    ));
    (w, 0, 1)
}

/// The next four raw draws of a cloned stream, for an exact no-draw check.
fn probe(r: &Rng) -> [u64; 4] {
    let mut c = r.clone();
    [c.next_u64(), c.next_u64(), c.next_u64(), c.next_u64()]
}

#[test]
fn a_wet_flame_draws_no_rng_and_spends_nothing() {
    let (mut w, a, t) = duel(true);
    assert!(damage::wet(&w, a), "fixture Flamethrower is dry");
    let before = probe(&w.rng);
    attack_ctx(&mut w, a, Some(t), DT, true);
    assert!(w.projectiles.is_empty(), "a wet flame launched");
    assert_eq!(w.units[a].ammo, 90.0, "a wet flame spent ammo");
    assert_eq!(w.units[a].cooldown, 0.0, "a wet flame spent cooldown");
    assert_eq!(w.sounds.written(), 0, "a wet flame emitted a sound");
    assert_eq!(w.units[a].stance.attack, 0.0, "a wet flame struck a pose");
    assert_eq!(probe(&w.rng), before, "a wet flame drew RNG");
}

#[test]
fn the_dry_control_fires_the_exact_extracted_flame() {
    let (mut w, a, t) = duel(false);
    assert!(!damage::wet(&w, a), "fixture Flamethrower is wet");
    attack_ctx(&mut w, a, Some(t), DT, true);
    assert_eq!(w.projectiles.len(), 1, "the dry control did not fire");
    let p = &w.projectiles[0];
    assert_eq!(p.damage, 2.0, "c3:4860");
    // 2026-12-23: the spawn default is 0 (`c3:12708`) and this closure never
    // sets it; `c3:1986` belongs to the Dragon's fireball.
    assert!(!p.alight, "the dry flame spawned alight");
    assert_eq!(p.owner, a as i32);
    let speed = (p.vel.x * p.vel.x + p.vel.y * p.vel.y).sqrt();
    assert!((255.0..330.0).contains(&speed), "flame speed {speed}");
    assert!((0.425..0.55).contains(&p.life), "flame life {}", p.life);
    assert_eq!(w.units[a].ammo, 89.0, "one round spent");
    assert_eq!(w.units[a].cooldown, FLAME_COOLDOWN, "Ae = 1/30");
    assert_eq!(w.sounds.written(), 1, "Flame only: no Shot for this brush");
    assert_eq!(w.units[a].stance.attack, 1.0);
}

#[test]
fn a_wet_empty_magazine_takes_no_launch_reload() {
    let (mut w, a, t) = duel(true);
    w.units[a].ammo = 0.0;
    let before = probe(&w.rng);
    attack_ctx(&mut w, a, Some(t), DT, true);
    assert_eq!(w.units[a].reload, 0.0, "the launch path started a reload");
    assert!(w.projectiles.is_empty());
    assert_eq!(probe(&w.rng), before, "the empty branch drew RNG");

    let (mut d, a, t) = duel(false);
    d.units[a].ammo = 0.0;
    attack_ctx(&mut d, a, Some(t), DT, true);
    assert_eq!(d.units[a].reload, EMPTY_RELOAD, "dry empty reload c3:4847");
    assert!(d.projectiles.is_empty());
}

#[test]
fn a_wet_flame_engages_faces_and_moves_without_firing() {
    let (mut w, a, t) = duel(true);
    // 87 px away: inside the 94 px disengage band but outside the 80 px weapon
    // reach, so Engage is kept and the movement helper still has a goal.
    w.units[t].pos = Vec2 { x: 205.0, y: 220.0 };
    w.units[a].state = state::ENGAGE;
    w.units[a].state_time = 1.0;
    // Already reacted to this target, so the pause does not hold the brain.
    w.units[a].react_target = Some(t);
    w.units[a].react = 0.0;
    let facing = w.units[a].facing;
    step(&mut w, a, Some(t), None, DT);
    assert_eq!(
        w.units[a].state,
        state::ENGAGE,
        "a wet flame skipped Engage"
    );
    assert!(w.units[a].facing != facing, "a wet flame did not face");
    assert!(
        w.units[a].vel.x.abs() + w.units[a].vel.y.abs() > 0.0,
        "a wet flame did not move"
    );
    assert!(w.projectiles.is_empty());
    assert_eq!(w.units[a].ammo, 90.0);
    assert_eq!(w.sounds.written(), 0);
}

#[test]
fn a_wet_flame_with_no_target_still_idles_and_runs_the_reload_gate() {
    let (mut w, a, _) = duel(true);
    w.units[a].ammo = 89.0;
    w.units[a].state = state::IDLE;
    step(&mut w, a, None, None, DT);
    assert_eq!(w.units[a].state, state::IDLE);
    assert_eq!(w.units[a].reload, 2.2, "false branch c3:4875-4877");

    // A running reload ticks at the top of the brain, wet or not (:4814-4816).
    let (mut w, a, _) = duel(true);
    w.units[a].ammo = 40.0;
    w.units[a].reload = 0.5;
    w.units[a].state = state::IDLE;
    step(&mut w, a, None, None, DT);
    assert!(
        (w.units[a].reload - (0.5 - DT)).abs() < 1e-6,
        "no reload tick"
    );
}

#[test]
fn a_wet_non_flame_ranged_body_still_fires() {
    let mut w = World::new(600.0, 400.0, 5);
    w.terrains.push(mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 120.0, y: 200.0 },
        80.0,
    ));
    w.rebuild_water();
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 120.0, y: 200.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Dragon"),
        Vec2 { x: 240.0, y: 200.0 },
    ));
    assert!(damage::wet(&w, 0), "fixture Soldier is dry");
    attack_ctx(&mut w, 0, Some(1), DT, true);
    assert_eq!(w.projectiles.len(), 1, "the wet gate hit another brush");
    assert_eq!(w.units[0].ammo, 7.0, "one of eight rounds spent");
}
