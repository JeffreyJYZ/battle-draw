//! Production-path pins for the 2026-12-16 Grenadier fix.
//! Every test here fails on the pre-fix behaviour it names.

use super::defs::index_of;
use super::specials::GRENADE_DAMAGE_JITTER;
use super::specials_blast::{grenadier_death_drop, warn_dodge};
use super::world::{World, mk_unit};
use crate::types::Vec2;

fn grenadier(w: &mut World) {
    w.units.push(mk_unit(
        0,
        0,
        index_of("Grenadier"),
        Vec2 { x: 200.0, y: 200.0 },
    ));
}

#[test]
fn the_grenade_death_gate_needs_ammo_and_a_resting_attack_pose() {
    for seed in 0..100 {
        // A spent magazine never drops, whatever the 25 percent roll says.
        let mut w = World::new(400.0, 400.0, seed);
        grenadier(&mut w);
        w.units[0].ammo = 0.0;
        grenadier_death_drop(&mut w, 0);
        assert!(w.projectiles.is_empty(), "empty magazine still dropped");

        // A live attack pose never drops either.
        let mut w = World::new(400.0, 400.0, seed);
        grenadier(&mut w);
        w.units[0].stance.attack = 1.0;
        grenadier_death_drop(&mut w, 0);
        assert!(w.projectiles.is_empty(), "a live attack pose still dropped");
    }
    // With both gates open, some seeds do drop: the assertion is not vacuous.
    let mut dropped = false;
    for seed in 0..100 {
        let mut w = World::new(400.0, 400.0, seed);
        grenadier(&mut w);
        grenadier_death_drop(&mut w, 0);
        dropped |= !w.projectiles.is_empty();
    }
    assert!(dropped, "no seed ever dropped with a loaded magazine");
}

#[test]
fn an_infected_grenadier_still_runs_on_death_before_the_raise() {
    // Bundle `onDeath` at `c3:6622-6624` fires before the raise at `:6639`.
    // The old `continue` at battle.rs skipped the drop for an infected corpse.
    let mut dropped = false;
    for seed in 0..100 {
        let drawing = crate::types::Drawing {
            strokes: Vec::new(),
        };
        let mut b = super::battle::Battle::new_normal(&drawing, &drawing, seed);
        let mut u = mk_unit(0, 0, index_of("Grenadier"), Vec2 { x: 200.0, y: 200.0 });
        u.alive = false;
        u.hp = 0.0;
        u.infection = f32::INFINITY;
        u.hit_at = b.world.time;
        b.world.units.push(u);
        b.tick_force(1.0 / 60.0);
        if b.world.projectiles.iter().any(|p| p.blast > 0.0) {
            dropped = true;
            break;
        }
    }
    assert!(dropped, "an infected corpse never dropped its grenade");
}

#[test]
fn a_dropped_grenade_damage_is_125_plus_12_signed() {
    let mut damages = Vec::new();
    for seed in 0..100 {
        let mut w = World::new(400.0, 400.0, seed);
        grenadier(&mut w);
        grenadier_death_drop(&mut w, 0);
        if let Some(p) = w.projectiles.first() {
            damages.push(p.damage);
        }
    }
    assert!(damages.len() > 10, "too few drops to see the jitter");
    assert!(
        damages.iter().any(|d| (*d - 125.0).abs() > 1e-3),
        "no damage jitter: the blast was the fixed 125"
    );
    assert!(
        damages
            .iter()
            .all(|d| (*d - 125.0).abs() <= GRENADE_DAMAGE_JITTER + 1e-3),
        "damage outside 113..137"
    );
}

#[test]
fn a_dropped_grenade_carries_apex_five_and_no_relights() {
    // `c3:5115-5117`: `apex = 5`, `bounces = 0`.
    let mut seen = 0;
    for seed in 0..100 {
        let mut w = World::new(400.0, 400.0, seed);
        grenadier(&mut w);
        grenadier_death_drop(&mut w, 0);
        if let Some(p) = w.projectiles.first() {
            assert_eq!(p.apex, 5.0, "death drop apex");
            assert_eq!(p.bounces, 0, "death drop relights");
            seen += 1;
        }
    }
    assert!(seen > 10, "too few drops to prove the values");
}

#[test]
fn a_grenade_warns_bodies_that_react_before_it_lands() {
    // The warning uses the predicted landing point; a body at the drop point is
    // inside the radius for every yaw the seeded throw can pick.
    for seed in 0..40 {
        let mut w = World::new(400.0, 400.0, seed);
        grenadier(&mut w);
        w.units.push(mk_unit(
            1,
            1,
            index_of("Soldier"),
            Vec2 { x: 200.0, y: 200.0 },
        ));
        w.units[1].react_time = 0.1;
        w.units[1].dodge_time = 0.0;
        grenadier_death_drop(&mut w, 0);
        if w.projectiles.is_empty() {
            continue;
        }
        let fuse = w.projectiles[0].life;
        assert!(w.units[1].dodge_time > 0.0, "no dodge warning");
        assert!((w.units[1].dodge_delay - 0.1).abs() < 1e-6);
        assert!((w.units[1].dodge_time - (fuse - 0.1 + 0.25)).abs() < 1e-4);
    }
    // A body that reacts later than the fuse is not warned.
    let mut w = World::new(400.0, 400.0, 1);
    warn_dodge(&mut w, Vec2 { x: 100.0, y: 100.0 }, 50.0, 0.9);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units[0].react_time = 1.0;
    warn_dodge(&mut w, Vec2 { x: 100.0, y: 100.0 }, 50.0, 0.9);
    assert_eq!(w.units[0].dodge_time, 0.0, "a slow reactor was warned");
}
