//! The Slime's leap through `Battle::tick`: the idle trigger, the airtime, the
//! single landing Hop and the brushes that never enter the state.

use super::*;
use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;

fn battle(brush: &str) -> (Battle, usize) {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, 9);
    let i = b.world.units.len();
    b.world.units.push(mk_unit(
        i as u32,
        0,
        index_of(brush),
        Vec2 { x: 400.0, y: 300.0 },
    ));
    b.started = true;
    (b, i)
}

fn run(b: &mut Battle, ticks: usize) {
    for _ in 0..ticks {
        b.tick_force(DT);
    }
}

fn count_hops(b: &Battle, start: u64) -> usize {
    (start..b.world.sounds.written())
        .filter(|&s| b.world.sounds.kind_name(s).as_deref() == Some("Hop"))
        .count()
}

/// The extracted `init` waits 0..0.38 s (`:18752`); the leap starts on the first
/// tick at or past that deadline.
#[test]
fn a_slime_leaps_after_the_extracted_idle_period() {
    let (mut b, i) = battle("Slime");
    b.tick_force(DT);
    let due = b.world.units[i].slime.next_hop;
    assert!((DT..=DT + 0.38).contains(&due), "first deadline {due}");
    assert!(!b.world.units[i].slime.leaping, "leapt on the seed tick");
    let mut t = b.world.time;
    while !b.world.units[i].slime.leaping {
        b.tick_force(DT);
        t += DT;
        assert!(t < 1.0, "never leapt");
    }
    assert!(
        t >= due && t < due + DT + 1e-4,
        "took off at {t}, due {due}"
    );
}

/// `O = 0.32` (`:18698`): the leap is airborne for 0.32 s, lands on the first tick
/// at or past it, and the lift follows `4 * 0.9 * r * n * (1 - n)` (`:24304`).
#[test]
fn a_leap_is_airborne_for_the_extracted_duration() {
    let (mut b, i) = battle("Slime");
    b.world.units[i].slime.next_hop = 0.0;
    b.tick_force(DT);
    assert!(b.world.units[i].slime.leaping, "no takeoff");
    let start = b.world.time;
    let mut airborne = 0;
    let mut peak = 0.0f32;
    while b.world.units[i].slime.leaping {
        peak = peak.max(b.world.units[i].slime.lift);
        b.tick_force(DT);
        airborne += 1;
        assert!(airborne < 60, "never landed");
    }
    let elapsed = b.world.time - start;
    assert!((0.32..0.32 + DT).contains(&elapsed), "airborne {elapsed} s");
    assert!(airborne >= 19, "only {airborne} airborne ticks");
    let r = b.world.units[i].radius;
    assert!(
        peak <= HOP_LIFT * r + 1e-4 && peak > 0.89 * r,
        "peak {peak}"
    );
}

/// Landing emits `Hop` exactly once (`:18760-18766`), and the extracted rest
/// (`:18924`) keeps the next one away.
#[test]
fn landing_emits_hop_exactly_once() {
    let (mut b, i) = battle("Slime");
    b.world.units[i].slime.next_hop = 0.0;
    let start = b.world.sounds.written();
    b.tick_force(DT);
    assert!(b.world.units[i].slime.leaping, "no takeoff");
    let mut guard = 0;
    while b.world.units[i].slime.leaping {
        b.tick_force(DT);
        guard += 1;
        assert!(guard < 60, "never landed");
    }
    assert_eq!(count_hops(&b, start), 1, "landing Hop count");
    let rest = b.world.units[i].slime.next_hop - b.world.time;
    assert!((0.38..=0.73).contains(&rest), "rest {rest}");
    run(&mut b, 20);
    assert_eq!(count_hops(&b, start), 1, "a second Hop inside the rest");
}

/// Only the Slime runs the leap: a Soldier never seeds it, enters it or Hops.
#[test]
fn a_non_slime_never_enters_the_state() {
    let (mut b, i) = battle("Soldier");
    let start = b.world.sounds.written();
    run(&mut b, 120);
    assert!(!b.world.units[i].slime.leaping, "a soldier leapt");
    assert_eq!(b.world.units[i].slime.next_hop, -1.0, "a soldier seeded");
    assert_eq!(count_hops(&b, start), 0, "a soldier hopped");
}

/// The arc is zero at both ends and peaks at `0.9 * radius` mid-leap.
#[test]
fn the_lift_arc_peaks_mid_leap() {
    let r = 13.0;
    assert_eq!(lift_at(r, -0.01), 0.0);
    assert_eq!(lift_at(r, HOP_TIME), 0.0);
    let mid = lift_at(r, HOP_TIME / 2.0);
    assert!((mid - HOP_LIFT * r).abs() < 1e-4, "mid {mid}");
    assert!((lift_at(r, 0.1) - lift_at(r, HOP_TIME - 0.1)).abs() < 1e-4);
}

/// The leap draws only from the world rng: the same seed hops at the same times.
#[test]
fn the_leap_is_deterministic() {
    let (mut a, i) = battle("Slime");
    let (mut b, j) = battle("Slime");
    run(&mut a, 180);
    run(&mut b, 180);
    assert_eq!(
        a.world.units[i].slime.hop_start,
        b.world.units[j].slime.hop_start
    );
    assert_eq!(
        a.world.units[i].slime.next_hop,
        b.world.units[j].slime.next_hop
    );
    assert_eq!(a.world.sounds.written(), b.world.sounds.written());
}

/// The renderer's row carries the leap height while the body is off the ground.
#[test]
fn the_snapshot_publishes_the_leap_lift() {
    let (mut b, i) = battle("Slime");
    b.world.units[i].slime.next_hop = 0.0;
    b.tick_force(DT);
    run(&mut b, 8);
    let mut snap = crate::sim::snapshot::Snapshot::default();
    snap.rebuild(&b.world);
    assert!(
        snap.motion.iter().any(|m| m.hop_lift > 0.0),
        "no leap lift published"
    );
}
