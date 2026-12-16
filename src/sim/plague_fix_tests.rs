//! Production tests for the extracted plague rules the audit found missing
//! (`c3:12457`, `:12508`, `:12520`). Old code had no carrier rate, drained
//! every victim's morale, and never spread on a cough.

use super::defs::index_of;
use super::plague;
use super::plague_cough::{CHANCE, SPREAD_CHANCE, SPREAD_RADIUS, maybe};
use super::rng::Rng;
use super::stance::hash01;
use super::world::{World, mk_unit};
use crate::types::Vec2;

fn add(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let i = w.units.len();
    w.units
        .push(mk_unit(i as u32, team, index_of(name), Vec2 { x, y }));
    i
}

#[test]
fn declared_carriers_use_the_extracted_zero_point_fifteen_rate() {
    assert_eq!(plague::CARRIER_SPREAD, 0.15); // c3:12457
    assert_eq!(plague::carrier_spread_rate(), 0.15);
    assert_eq!(plague::spread_rate(true, false), 0.15);
    assert_eq!(plague::spread_rate(false, false), 0.125); // k*A
    assert_eq!(plague::spread_rate(false, true), 0.25); // k
    let mut w = World::new(400.0, 400.0, 3);
    let rat = add(&mut w, "Rat", 0, 100.0, 100.0);
    // The Rat is a declared carrier in `unit-stats.json` (`c3:13861`), so its
    // `tick` rate is the carrier rate even before any onset.
    assert!(crate::sim::defs::UNIT_DEFS[w.units[rat].def].plague_carrier);
}

#[test]
fn morale_drain_is_gated_by_the_victims_own_can_break() {
    for (name, expect_drop) in [("Dragon", false), ("Giant", true)] {
        let mut w = World::new(400.0, 400.0, 3);
        let i = add(&mut w, name, 0, 100.0, 100.0);
        assert!(plague::infect(&mut w, i));
        w.time = plague::ONSET;
        w.units[i].morale = 1.0;
        for _ in 0..60 {
            w.time += 1.0 / 60.0;
            plague::tick(&mut w, 1.0 / 60.0);
        }
        let drop = 1.0 - w.units[i].morale;
        if expect_drop {
            assert!((drop - plague::MORALE_DRAIN).abs() < 0.01, "{name}: {drop}");
        } else {
            assert!(drop < 1e-6, "{name} is STEADY but lost {drop} morale");
        }
    }
}

#[test]
fn a_cough_infects_a_neighbour_inside_sixteen_px() {
    let dt = 1.0 / 60.0;
    let tick = (0..100_000)
        .find(|t| hash01(0, *t) < CHANCE * dt)
        .expect("no cough roll in 100k ticks");
    let seed = (0..1000)
        .find(|s| Rng::new(*s).next_f32() < SPREAD_CHANCE)
        .expect("no infection roll in 1000 seeds");
    let mut w = World::new(400.0, 400.0, seed);
    let sick = add(&mut w, "Soldier", 0, 100.0, 100.0);
    // 30 px away: both radii plus 3 px still miss; only the cough's 16 px
    // burst reaches it (old radius 3.0 left it uninfected).
    let neighbour = add(&mut w, "Soldier", 0, 130.0, 100.0);
    w.units[sick].hp = 1000.0;
    w.units[sick].max_hp = 1000.0;
    w.units[sick].plague = 200.0;
    w.units[sick].plague_at = -10.0;
    w.units[sick].cough_at = -10.0;
    w.tick = tick;
    w.time = 10.0;
    maybe(&mut w, sick, dt);
    assert!(w.sounds.written() > 0, "no cough was emitted");
    assert!(
        w.units[neighbour].plague > 0.0,
        "the neighbour missed the burst"
    );
}

#[test]
fn the_cough_burst_uses_the_bundle_radius_and_chance() {
    assert_eq!(SPREAD_RADIUS, 16.0); // c3:12461, :12520
    assert_eq!(SPREAD_CHANCE, 0.25); // c3:12462
    let mut w = World::new(400.0, 400.0, 3);
    let i = add(&mut w, "Soldier", 0, 100.0, 100.0);
    let far = add(&mut w, "Soldier", 0, 140.0, 100.0);
    plague::spread(&mut w, i, SPREAD_RADIUS, 1.0); // chance 1: geometry only
    assert_eq!(
        w.units[far].plague, 0.0,
        "a 40 px neighbour was inside 16 px"
    );
}
