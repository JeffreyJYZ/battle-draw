//! Cavalry strike and integration tests: the trample-armed hold, the slow
//! contact strike, the Soldier control and a two-line battle.

use super::tests::{no_pause, world_with};
use super::*;
use crate::sim::battle::Battle;
use crate::sim::defs;
use crate::sim::state;
use crate::sim::step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain, mk_unit};
use crate::types::{Drawing, Vec2};

/// A water pool centred on `at`, big enough to make a body there wet.
fn wet_at(w: &mut World, at: Vec2) {
    w.terrains.push(mk_terrain(TerrainKind::Water, at, 200.0));
    w.rebuild_water();
}

fn two_foe_world(me: &str) -> World {
    let mut w = world_with(
        me,
        "Rat",
        Vec2 { x: 100.0, y: 100.0 },
        Vec2 { x: 112.0, y: 100.0 },
    );
    w.units.push(mk_unit(
        2,
        1,
        defs::index_of("Rat"),
        Vec2 { x: 112.0, y: 112.0 },
    ));
    w.units[2].hp = 1e6;
    w.units[2].max_hp = 1e6;
    w
}

#[test]
fn wet_engage_lands_one_melee_blow_and_never_tramples() {
    let mut w = two_foe_world("Cavalry");
    let at = w.units[0].pos;
    wet_at(&mut w, at);
    no_pause(&mut w);
    w.units[0].state = state::ENGAGE;
    w.units[0].vel = Vec2 { x: 290.0, y: 0.0 };
    w.units[0].facing = 0.0;
    let hp0 = w.units[1].hp;
    let hp1 = w.units[2].hp;
    let impacts = w.stats.impacts;
    step::step(&mut w, 0, Some(1), None, 1.0 / 60.0);
    assert!(w.units[1].hp < hp0, "wet Engage landed no blow");
    assert_eq!(w.units[2].hp, hp1, "wet Engage hit a second victim");
    assert_eq!(w.stats.impacts, impacts, "wet Engage trampled");
}

#[test]
fn wet_engage_walks_at_walk_speed_not_run_speed() {
    let mut w = world_with(
        "Cavalry",
        "Rat",
        Vec2 { x: 100.0, y: 100.0 },
        Vec2 { x: 400.0, y: 100.0 },
    );
    let at = w.units[0].pos;
    wet_at(&mut w, at);
    no_pause(&mut w);
    for _ in 0..60 {
        step::step(&mut w, 0, Some(1), None, 1.0 / 60.0);
    }
    let speed = w.units[0].vel.x.det_hypot(w.units[0].vel.y);
    assert!((50.0..100.0).contains(&speed), "wet Engage speed {speed}");
}

#[test]
fn dry_charge_and_the_boar_still_trample() {
    let mut w = two_foe_world("Cavalry");
    w.units[0].state = state::CHARGE;
    w.units[0].vel = Vec2 { x: 290.0, y: 0.0 };
    w.units[0].facing = 0.0;
    let impacts = w.stats.impacts;
    strike(&mut w, 0, Some(1));
    assert_eq!(w.stats.impacts, impacts + 2, "dry Charge stopped trampling");

    let mut b = two_foe_world("Boar");
    b.units[0].state = state::ENGAGE;
    b.units[0].vel = Vec2 { x: 200.0, y: 0.0 };
    b.units[0].facing = 0.0;
    let boar = b.stats.impacts;
    crate::sim::attack::attack(&mut b, 0, Some(1));
    assert!(b.stats.impacts > boar, "the Boar's Engage trample changed");
}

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
    // 2026-12-23: join each line to its team cohort so hunt intel feeds `m`; an
    // ungrouped targetless Cavalry now follows the bundle's Idle false branch.
    b.world.join_cohort(0, 0);
    b.world.join_cohort(1, 1);
    for k in 0..3u32 {
        let y = 300.0 + k as f32 * 30.0;
        let mut a = mk_unit(k, 0, defs::index_of("Cavalry"), Vec2 { x: 300.0, y });
        a.cohort = 0;
        b.world.units.push(a);
        let mut c = mk_unit(k + 3, 1, defs::index_of("Cavalry"), Vec2 { x: 700.0, y });
        c.cohort = 1;
        b.world.units.push(c);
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
