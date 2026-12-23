//! Production pins for the 2026-12-16 eye-shot blind arm (`c3:3885-3894`,
//! `:6056-6059`, `:21611-21623`, `:21847-21853`). Every assertion fails against
//! the old code, which had no `blind` field and no consumer branch here. The
//! sight, projectile, wander and damage-hook pins share this one file.

use super::blind_wander_speed;
use crate::sim::ai::sight_for;
use crate::sim::damage;
use crate::sim::defs::index_of;
use crate::sim::kill_log::CAUSE_BLOW;
use crate::sim::projectile::Projectile;
use crate::sim::projectile_step::projectile_hits;
use crate::sim::state;
use crate::sim::step::blind_reaim;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn unit(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

fn blind_giant(w: &mut World) {
    w.units.push(mk_unit(
        0,
        0,
        index_of("Giant"),
        Vec2 { x: 200.0, y: 200.0 },
    ));
    w.units[0].blind = true;
}

/// Re-recorded 2026-12-16 with the eye-shot blind arm (`c3e6031:6056-6059`):
/// `R = blind ? 55 : alert ? alertSightRange : sightRange`. The old code had no
/// blind flag and returned the alert radius 340 for this Giant.
#[test]
fn a_blind_alert_giant_sees_fifty_five_pixels() {
    let mut w = World::new(600.0, 600.0, 1);
    let i = unit(&mut w, "Giant", 0, 100.0, 100.0);
    w.units[i].state = state::ADVANCE;
    assert_eq!(sight_for(&w, i), 340.0, "Giant alert sight is 340");
    w.units[i].blind = true;
    assert_eq!(
        sight_for(&w, i),
        55.0,
        "the blind unit kept its alert range"
    );
    w.units[i].stance.climb = 1.0;
    assert_eq!(sight_for(&w, i), 66.0, "climb must scale the 55 px too");
}

/// Re-recorded 2026-12-16 with the eye-shot blind arm (`c3:3885-3894`). Seed
/// 689 makes the first `next_f32()` draw 0.0015, under the Giant's `eyeShot` 0.015.
/// The old `target.is_none()` gate refused this shot because the Giant had a
/// live target; the bundle only asks that it not already be blind.
#[test]
fn an_eye_shot_arrow_blinds_a_giant_that_already_has_a_target() {
    let mut w = World::new(800.0, 600.0, 689);
    let archer = unit(&mut w, "Archer", 0, 250.0, 100.0);
    let giant = unit(&mut w, "Giant", 1, 200.0, 100.0);
    w.units[giant].target = Some(archer); // a live target, which used to block the gate
    let p = Projectile {
        pos: Vec2 { x: 250.0, y: 100.0 },
        vel: Vec2 { x: -200.0, y: 0.0 }, // against the Giant's facing
        damage: 2.0,
        team: 0,
        alive: true,
        life: 0.25, // resolves at x = 200, on the Giant
        max_life: 0.25,
        blast: 0.0,
        min_falloff: 0.0,
        push: 0.0,
        stun: 0.0,
        noise_radius: 0.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: archer as i32,
        alight: false,
        apex: 0.0,
        shuriken: false,
    };
    w.projectiles.push(p);
    projectile_hits(&mut w, 0.25);
    assert!(
        w.units[giant].blind,
        "a shot from behind did not blind the Giant"
    );
    assert!(w.units[giant].target.is_none(), "the blind target was kept");
    assert!(
        w.projectiles.is_empty(),
        "the blinding shot was not removed"
    );
}

/// Re-recorded 2026-12-16 with the blind arm: the bundle's `onDamaged`
/// (`c3e6031.pretty.js:21847-21853`) re-aims a blind, idle body at the attacker
/// with a `0.35 * rng.signed()` jitter and arms `timer = time + 2.5`.
#[test]
fn a_blind_idle_body_reaims_its_wander_at_the_attacker() {
    let mut w = World::new(600.0, 600.0, 1);
    let victim = unit(&mut w, "Giant", 0, 100.0, 100.0);
    let attacker = unit(&mut w, "Soldier", 1, 200.0, 200.0);
    w.units[victim].blind = true;
    w.units[victim].wander = 3.0; // deliberately not pointing at the attacker
    damage::apply_cause(&mut w, victim, 10.0, attacker as i32, CAUSE_BLOW);
    blind_reaim(&mut w, victim);
    let base = std::f32::consts::FRAC_PI_4; // attacker sits at +100,+100
    assert!(
        (w.units[victim].wander - base).abs() <= 0.351,
        "wander {} is not at {base} plus the 0.35 jitter",
        w.units[victim].wander
    );
    assert_eq!(
        w.units[victim].timer,
        w.time + 2.5,
        "the charge timer is unarmed"
    );
}

#[test]
fn the_no_target_law_is_run_speed_charging_and_sixty_percent_walk_elsewhere() {
    let mut w = World::new(800.0, 600.0, 1);
    blind_giant(&mut w);
    // Giant: walk 46, run 75, max 90 (assets/data/unit-stats.json).
    assert_eq!(blind_wander_speed(&w.units[0], false), 46.0 * 0.6);
    assert_eq!(blind_wander_speed(&w.units[0], true), 75.0);
}

#[test]
fn the_timer_picks_charge_over_advance_and_the_angle_drives_the_goal() {
    let mut w = World::new(800.0, 600.0, 1);
    blind_giant(&mut w);
    w.units[0].wander = 0.0; // along +x
    super::blind_wander(&mut w, 0, 1.0 / 60.0);
    assert_eq!(
        w.units[0].state,
        state::ADVANCE,
        "untimed branch did not advance"
    );
    assert!(w.units[0].vel.x > 0.0, "the wander angle was not the goal");
    assert_eq!(w.units[0].vel.y, 0.0, "a zero angle strayed off the x axis");

    // The fired re-aim arms the timer, so the same body now charges at run speed.
    w.units[0].timer = w.time + 2.5;
    super::blind_wander(&mut w, 0, 1.0 / 60.0);
    assert_eq!(
        w.units[0].state,
        state::CHARGE,
        "the timer branch did not charge"
    );
}
