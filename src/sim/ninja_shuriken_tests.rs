//! The Ninja's shuriken fan and its melee, through the production step.

use super::test_util::{at, ticks, world};
use crate::sim::fmath::Det;
use crate::sim::state;

#[test]
fn the_fan_throws_three_shuriken_with_the_exact_angles_and_rng_order() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(550.0, 300.0));
    w.units[0].ninja.aim_y = 0.0;
    let mut rng = w.rng.clone();
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.projectiles.len(), 3, "fan size");
    assert_eq!(w.stats.shots, 3);
    let lead = 150.0 / 520.0;
    let base = (0.0f32 + 0.0 * lead).det_atan2(150.0 + 0.0 * lead);
    for (k, p) in w.projectiles.iter().enumerate() {
        let a = base + 0.12 * (k as f32 - 1.0) + 0.04 * rng.tri();
        assert!(
            (p.vel.x - a.det_cos() * 520.0).abs() < 1e-3,
            "shot {k} vx {}",
            p.vel.x
        );
        assert!((p.vel.y - a.det_sin() * 520.0).abs() < 1e-3, "shot {k} vy");
        assert!((p.life - 228.0 / 520.0).abs() < 1e-6);
        assert!((p.max_life - 228.0 / 520.0).abs() < 1e-6);
        assert_eq!(p.damage, 6.0);
        assert_eq!(p.penetration, 0.0, "shuriken must not penetrate");
        assert_eq!(p.owner, i as i32);
    }
    let ay = w.time + 1.8 + 0.4 * rng.signed();
    assert_eq!(w.units[0].ninja.aim_y.to_bits(), ay.to_bits());
    assert_eq!(w.units[0].ninja.sub_state & 4, 4, "shuriken mark");
    assert_eq!(w.units[0].stance.attack, 1.0);
    assert!((w.units[0].facing - base).abs() < 1e-6);
    assert!(w.sounds.written() > 0, "no throw sound");
    // The aim clock gates the next fan.
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.projectiles.len(), 3, "threw twice inside the cooldown");
}

#[test]
fn a_thrown_shuriken_is_tagged_in_the_snapshot() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(550.0, 300.0));
    w.units[0].ninja.aim_y = 0.0;
    ticks(&mut w, i, Some(1), 1);
    let mut s = crate::sim::snapshot::Snapshot::default();
    s.rebuild(&w);
    assert_eq!(s.projectiles.len(), 3);
    assert!(
        s.projectiles.iter().all(|p| p.kind == 2),
        "a shuriken was not tagged"
    );
}

#[test]
fn a_shuriken_keeps_its_identity_after_its_owner_dies_and_its_penetration_is_spent() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(550.0, 300.0));
    w.units[0].ninja.aim_y = 0.0;
    ticks(&mut w, i, Some(1), 1);
    // A shuriken outlives its thrower, and a deflection can change penetration:
    // neither flight state may retag it.
    w.units[0].alive = false;
    for p in &mut w.projectiles {
        p.penetration = 1.0;
    }
    let mut s = crate::sim::snapshot::Snapshot::default();
    s.rebuild(&w);
    assert_eq!(s.projectiles.len(), 3);
    assert!(
        s.projectiles.iter().all(|p| p.kind == 2),
        "a shuriken lost its tag once its owner died or its penetration changed"
    );
}

#[test]
fn a_target_beyond_190_px_throws_nothing() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(620.0, 300.0));
    w.units[0].ninja.aim_y = 0.0;
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.projectiles.len(), 0);
    assert_eq!(w.stats.shots, 0);
}

#[test]
fn the_fan_leads_a_moving_target() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(550.0, 300.0));
    w.units[1].vel = at(0.0, 200.0);
    w.units[0].ninja.aim_y = 0.0;
    ticks(&mut w, i, Some(1), 1);
    // The lead angle tilts the fan upward, toward where the target will be.
    let mean = w.projectiles.iter().map(|p| p.vel.y).sum::<f32>() / 3.0;
    assert!(mean > 0.0, "fan did not lead: {mean}");
}

#[test]
fn a_close_target_is_engaged_and_struck_with_push_and_stun() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(415.0, 300.0));
    w.units[0].facing = 0.0;
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.units[0].state, state::ENGAGE);
    let drop = w.units[1].max_hp - w.units[1].hp;
    assert!((13.0..=19.0).contains(&drop), "damage {drop}");
    assert!(w.units[1].vel.x > 0.0, "not pushed along the blow");
    assert!(w.units[1].stun >= 0.1 - 1e-6);
    assert_eq!(w.units[0].stance.attack, 1.0);
    assert!(w.units[0].cooldown >= 0.65 - 1e-6);
}

#[test]
fn a_heading_far_from_the_target_blocks_the_strike() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(415.0, 300.0));
    w.units[0].facing = std::f32::consts::PI;
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.units[1].hp, w.units[1].max_hp, "struck off-heading");
    assert!((w.units[0].facing).abs() < 1e-6, "face not written");
}

#[test]
fn a_running_cooldown_blocks_the_strike() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(415.0, 300.0));
    w.units[0].cooldown = 1.0;
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.units[1].hp, w.units[1].max_hp);
}
