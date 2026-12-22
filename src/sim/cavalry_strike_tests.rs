//! Cavalry strike and integration tests: the trample-armed hold, the slow
//! contact strike, the Soldier control and a two-line battle.

use super::tests::{no_pause, world_with};
use super::*;
use crate::sim::battle::Battle;
use crate::sim::defs;
use crate::sim::state;
use crate::sim::step;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

#[test]
fn a_trample_hit_arms_the_hold_timer() {
    let mut w = world_with(
        "Cavalry",
        "Rat",
        Vec2 { x: 300.0, y: 300.0 },
        Vec2 { x: 312.0, y: 300.0 },
    );
    w.units[0].state = state::CHARGE;
    w.units[0].vel = Vec2 { x: 290.0, y: 0.0 };
    w.units[0].facing = 0.0;
    let before = w.stats.impacts;
    strike(&mut w, 0, Some(1));
    assert_eq!(w.stats.impacts, before + 1, "the charge trampled nothing");
    assert_eq!(
        w.units[0].sub_state, 1,
        "a trample must arm the hold subState"
    );
    // `timer = time + 0.8 * rng.range(0.8, 1.25)` (`:15766`), so the hold is
    // inside [0.64, 1.0] s; the exact draw is pinned by the determinism golden.
    let hold = w.units[0].timer - w.time;
    assert!(
        (0.64..=1.0).contains(&hold),
        "hold {hold} is not in the extracted band"
    );
}

#[test]
fn a_slow_cavalry_at_contact_still_strikes() {
    let mut w = world_with(
        "Cavalry",
        "Rat",
        Vec2 { x: 300.0, y: 300.0 },
        Vec2 { x: 312.0, y: 300.0 },
    );
    w.units[0].state = state::CHARGE;
    w.units[0].vel = Vec2 { x: 20.0, y: 0.0 };
    let hp0 = w.units[1].hp;
    strike(&mut w, 0, Some(1));
    // Below minSpeed the trample is skipped, but `d <= r+r+10` lands `X` (`:15767-15769`).
    assert!(w.units[1].hp < hp0, "a slow Cavalry at contact did nothing");
    assert!(w.units[0].cooldown > 0.0, "the strike set no cooldown");
}

#[test]
fn a_soldier_in_alert_still_holds_and_brakes() {
    // 300 px: outside the ranged Soldier's 230 engage range, inside sight, so
    // the generic machine keeps it in Alert until its hold expires.
    let mut w = world_with(
        "Soldier",
        "Rat",
        Vec2 { x: 300.0, y: 300.0 },
        Vec2 { x: 600.0, y: 300.0 },
    );
    no_pause(&mut w);
    w.units[0].state = state::ALERT;
    w.units[0].timer = 0.4;
    w.units[0].vel = Vec2 { x: 100.0, y: 0.0 };
    step::step(&mut w, 0, Some(1), None, 1.0 / 60.0);
    let speed = w.units[0].vel.x.det_hypot(w.units[0].vel.y);
    assert_eq!(
        w.units[0].state,
        state::ALERT,
        "the Cavalry mapping leaked onto a Soldier"
    );
    assert!(
        speed < 100.0,
        "a non-holds Alert did not brake (speed {speed})"
    );
}

#[test]
fn two_cavalry_lines_close_and_trample() {
    // The user symptom: Cavalry standing still. Two three-unit lines must close
    // the gap and land trample impacts inside 240 ticks.
    let empty = Drawing::default();
    let mut b = Battle::new_normal(&empty, &empty, 7);
    b.started = true;
    for k in 0..3u32 {
        let y = 300.0 + k as f32 * 30.0;
        b.world.units.push(mk_unit(
            k,
            0,
            defs::index_of("Cavalry"),
            Vec2 { x: 300.0, y },
        ));
        b.world.units.push(mk_unit(
            k + 3,
            1,
            defs::index_of("Cavalry"),
            Vec2 { x: 700.0, y },
        ));
    }
    b.start_counts = [3, 3];
    let x0: Vec<f32> = b.world.units.iter().map(|u| u.pos.x).collect();
    for _ in 0..240 {
        b.tick(1.0 / 60.0);
    }
    let moved = b
        .world
        .units
        .iter()
        .zip(&x0)
        .any(|(u, x)| (u.pos.x - x).abs() > 1.0);
    assert!(moved, "no Cavalry left its start position");
    assert!(b.world.stats.impacts > 0, "the lines met without a trample");
}
