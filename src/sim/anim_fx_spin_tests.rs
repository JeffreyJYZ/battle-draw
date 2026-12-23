//! Throw spin arm/clear and snapshot lean publication.

use crate::sim::anim::fx::{Env, step_unit};
use crate::sim::defs::index_of;
use crate::sim::rng::Rng;
use crate::sim::snapshot::Snapshot;
use crate::sim::toss;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn unit(name: &str, x: f32) -> crate::sim::world::Unit {
    mk_unit(0, 0, index_of(name), Vec2 { x, y: 100.0 })
}

#[test]
fn toss_arms_spin_and_thrown_at_and_landing_clears_spin() {
    let mut w = World::new(600.0, 600.0, 7);
    w.units.push(unit("Soldier", 300.0));
    w.time = 2.0;
    let air = toss::toss(&mut w, 0, 1.0, 0.0, 170.0, 450.0);
    assert!((air - 1.0).abs() < 1e-4);
    let want = 2.0 * std::f32::consts::PI / 0.5f32;
    assert_eq!(w.units[0].anim.fx.thrown_at, 2.0);
    assert!(
        (w.units[0].anim.fx.spin - want).abs() < 1e-4,
        "spin {}",
        w.units[0].anim.fx.spin
    );
    assert_eq!(
        crate::sim::anim::fx::spin_turn(&w.units[0], 2.5),
        0.0,
        "not airborne yet"
    );
    toss::integrate(&mut w, 0, DT);
    assert!(w.units[0].z > 0.0);
    assert!((crate::sim::anim::fx::spin_turn(&w.units[0], 2.5) - want * 0.5).abs() < 1e-4);
    // Negative dir flips the spin sign.
    let mut w2 = World::new(600.0, 600.0, 7);
    w2.units.push(unit("Soldier", 300.0));
    toss::toss(&mut w2, 0, -1.0, 0.0, 170.0, 450.0);
    assert!(w2.units[0].anim.fx.spin < 0.0);
    // Small |dirX| draws the RNG sign (`rng.next() < 0.5 ? -1 : 1`).
    let mut w3 = World::new(600.0, 600.0, 11);
    w3.units.push(unit("Soldier", 300.0));
    let mut probe = Rng::new(11);
    let m = if probe.next_f32() < 0.5 { -1.0 } else { 1.0 };
    toss::toss(&mut w3, 0, 0.1, 0.0, 170.0, 450.0);
    let want = 2.0 * m * std::f32::consts::PI / 0.5f32;
    assert!((w3.units[0].anim.fx.spin - want).abs() < 1e-4);
    // Landing clears spin and spin_turn is zero on the ground.
    let mut w4 = World::new(600.0, 600.0, 7);
    w4.units.push(unit("Soldier", 300.0));
    toss::toss(&mut w4, 0, 1.0, 0.0, 170.0, 450.0);
    for _ in 0..1000 {
        if toss::integrate(&mut w4, 0, 1.0 / 600.0) > 0.0 {
            break;
        }
    }
    assert_eq!(w4.units[0].anim.fx.spin, 0.0);
    assert_eq!(crate::sim::anim::fx::spin_turn(&w4.units[0], 10.0), 0.0);
}

#[test]
fn giant_hurl_spin_and_snapshot_lean_include_spin() {
    let mut u = unit("Soldier", 300.0);
    crate::sim::anim::fx::arm_throw(&mut u, 5.0, 0.45, 3.0);
    let want = 2.0 * std::f32::consts::PI / 0.45;
    assert!((u.anim.fx.spin - want).abs() < 1e-4);
    assert_eq!(u.anim.fx.thrown_at, 3.0);
    crate::sim::anim::fx::arm_throw(&mut u, -5.0, 0.5, 1.0);
    assert!((u.anim.fx.spin + 4.0 * std::f32::consts::PI).abs() < 1e-4);

    let mut w = World::new(400.0, 400.0, 1);
    let mut fly = unit("Soldier", 200.0);
    fly.z = 10.0;
    fly.anim.fx.spin = 2.0;
    fly.anim.fx.thrown_at = 1.0;
    fly.anim.fx.lean = 0.25;
    w.units.push(fly);
    w.time = 2.5;
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert!(
        (s.motion[0].lean - 3.25).abs() < 1e-5,
        "{}",
        s.motion[0].lean
    );
    w.units[0].z = 0.0;
    s.rebuild(&w);
    assert!((s.motion[0].lean - 0.25).abs() < 1e-5);
}

#[test]
fn hit_squash_and_lean_publish_on_the_motion_row() {
    let mut w = World::new(400.0, 400.0, 1);
    let mut u = unit("Soldier", 200.0);
    u.anim.fx.lean = -0.3;
    u.anim.fx.squash_a = 0.2;
    w.units.push(u);
    w.time = 1.0;
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert!((s.motion[0].lean + 0.3).abs() < 1e-6);
    assert!((s.motion[0].squash_a - 0.2).abs() < 1e-6);
    let m = crate::visuals::Motion::from_snap(&s.motion[0], 0.0, 1.0, 0.0, (0.5, 0.5, 0.5));
    assert_eq!(m.lean, -0.3);
    assert_eq!(m.squash_a, 0.2);
    step_unit(&mut w.units[0], DT, Env::default());
}
