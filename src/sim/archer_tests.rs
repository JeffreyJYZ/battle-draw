//! The Archer brain's state branches through the production step, plus the
//! spawn init draw and the shared-shot guard.

use super::test_util::{ticks, world};
use crate::sim::battle::Battle;
use crate::sim::rng::Rng;
use crate::sim::state;
use crate::types::{Drawing, Stroke, Vec2};

fn at(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

#[test]
fn out_of_range_with_a_closing_target_goes_alert_and_faces_it() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(600.0, 100.0));
    w.units[1].vel = at(-100.0, 0.0);
    w.units[0].archer.draw = 4.0;
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.units[0].state, state::ALERT, "closing target not Alert");
    assert!(w.units[0].facing.abs() < 1e-6, "not facing the target");
    assert_eq!(w.units[0].archer.draw, 0.0, "Alert kept the draw");
}

#[test]
fn out_of_range_with_a_slow_target_advances_toward_it() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(600.0, 100.0));
    let x0 = w.units[0].pos.x;
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.units[0].state, state::ADVANCE, "slow target not advanced");
    assert!(w.units[0].pos.x > x0, "did not walk toward the target");
    assert!(
        w.units[0].facing.abs() < 1e-6,
        "not facing with line of sight"
    );
}

#[test]
fn in_range_engages_and_arms_the_draw() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.units[0].state, state::ENGAGE, "not Engage at 200 px");
    let aim = w.units[0].archer.aim;
    assert!((aim.x - 300.0).abs() < 1e-4 && (aim.y - 100.0).abs() < 1e-4);
    assert!(w.units[0].archer.draw > w.time, "draw not armed");
    assert!(w.sounds.written() > 0, "no BowDraw sound");
}

#[test]
fn the_draw_timer_looses_exactly_one_arrow() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
    ticks(&mut w, i, Some(1), 120);
    assert_eq!(w.stats.shots, 1, "shots {}", w.stats.shots);
    assert_eq!(
        w.projectiles.len(),
        1,
        "projectiles {}",
        w.projectiles.len()
    );
    assert_eq!(w.units[0].archer.draw, 0.0, "draw not cleared by the shot");
}

#[test]
fn a_stunned_archer_clears_its_draw_and_keeps_heading() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
    w.units[0].archer.draw = 5.0;
    w.units[0].facing = 0.7;
    w.units[0].stun = 0.1;
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.units[0].archer.draw, 0.0);
    assert!((w.units[0].facing - 0.7).abs() < 1e-6, "heading moved");
}

#[test]
fn a_fleeing_archer_clears_its_draw_and_runs_away() {
    let (mut w, i, _) = world("Archer", at(300.0, 300.0), at(320.0, 300.0));
    w.units[0].state = state::FLEE;
    w.units[0].archer.draw = 5.0;
    w.units[0].threat_x = 10.0;
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.units[0].archer.draw, 0.0);
    assert!(w.units[0].vel.x < 0.0, "fled toward {}", w.units[0].vel.x);
}

#[test]
fn a_targetless_archer_clears_its_draw_and_idles() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
    w.units[0].state = state::ADVANCE;
    w.units[0].archer.draw = 5.0;
    ticks(&mut w, i, None, 1);
    assert_eq!(w.units[0].archer.draw, 0.0);
    assert_eq!(w.units[0].state, state::IDLE);
}

#[test]
fn the_shared_shot_no_longer_runs_for_an_archer() {
    let (mut w, i, t) = world("Archer", at(100.0, 100.0), at(200.0, 100.0));
    w.units[i].cooldown = 0.0;
    w.units[i].ammo = 10.0;
    crate::sim::attack::attack(&mut w, i, Some(t));
    assert!(w.projectiles.is_empty(), "the shared shot fired for Archer");
}

fn archer_battle(seed: u64) -> Battle {
    let stroke = Stroke {
        points: vec![at(100.0, 100.0), at(300.0, 100.0)],
        width: 8.0,
        brush: crate::sim::defs::index_of("Archer") as u32,
    };
    let d = Drawing {
        strokes: vec![stroke],
    };
    Battle::new_normal(&d, &Drawing::default(), seed)
}

#[test]
fn a_new_cohort_starts_with_no_volley() {
    // Extracted `create` (`c3e6031.pretty.js:2836-2837`): `volleyAt = -Infinity`,
    // `volleyReady = 0`, and no later group pass resets them.
    let b = archer_battle(1);
    let c = &b.world.cohorts[0];
    assert_eq!(c.volley_at, f32::NEG_INFINITY);
    assert_eq!(c.volley_ready, 0.0);
}

#[test]
fn an_archers_init_draw_is_appended_after_the_existing_spawn_draws() {
    const SEED: u64 = 0x1234;
    let b = archer_battle(SEED);
    let n = b.world.units.len();
    assert!(n > 2, "only {n} archers");
    // Replicate setup: every body's bravery then reactTime, then the appended
    // Archer init draws (`spawnUnit` order minus the unported speedMul).
    let mut rng = Rng::new(SEED);
    let mut base = Vec::new();
    for _ in 0..n {
        let bravery = rng.range(0.85, 1.15);
        let react = 0.35 * rng.range(0.4, 2.0);
        base.push((bravery, react));
    }
    for (i, (bravery, react)) in base.iter().enumerate() {
        let u = &b.world.units[i];
        assert_eq!(u.bravery.to_bits(), bravery.to_bits(), "unit {i} bravery");
        assert_eq!(u.react_time.to_bits(), react.to_bits(), "unit {i} react");
        let init = 0.5 * rng.next_f32();
        assert_eq!(u.cooldown.to_bits(), init.to_bits(), "unit {i} init");
    }
}
