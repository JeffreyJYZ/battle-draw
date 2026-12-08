//! The Dragon's landing blast, rear kick and published pose through a real
//! `Battle::tick` (`c3e6031.pretty.js:1656-1696`, `:1705-1752`,
//! `:2035-2070`).

use super::*;
use crate::sim::dragon::{self, PHASE_KICK, PHASE_NONE};
use crate::sim::snapshot::Snapshot;
use crate::sim::terrain::TerrainKind;

#[test]
fn the_landing_blasts_and_tramples_every_victim_in_reach() {
    let mut b = dragon_fight("Dragon", "Rat", 400.0, 7);
    b.tick(DRAGON_DT);
    let at = b.world.units[0].pos;
    b.world.units[0].dragon.role = 0;
    b.world.units[0].aim = at;
    // Two enemies in reach, one enemy out of it, one ally in it.
    dragon_bystander(&mut b, 2, 30.0, 0.0, 1);
    dragon_bystander(&mut b, 3, -30.0, 10.0, 1);
    dragon_bystander(&mut b, 4, 90.0, 0.0, 1);
    dragon_bystander(&mut b, 5, 20.0, 0.0, 0);
    let blasts = b.world.blasts.written();
    let sounds = b.world.sounds.written();
    let dust = b.world.dust.written();
    while b.world.units[0].dragon.phase != PHASE_NONE {
        b.tick(DRAGON_DT);
    }
    // The kind-3 ring at 1.6 radii (`:1685`), which the ripple reads as -5.
    assert_eq!(
        b.world.blasts.written(),
        blasts + 1,
        "one blast per landing"
    );
    let e = b.world.blasts.get(blasts).expect("no blast request");
    assert_eq!(e.kind, 3);
    assert!((e.radius - dragon::LAND_BLAST * b.world.units[0].radius).abs() < 1e-4);
    assert!((e.x - at.x).abs() < 2.0 && (e.y - at.y).abs() < 2.0);
    // Every grounded enemy in reach takes it; the far body and the ally do not.
    assert!(b.world.units[2].hp < 1e6, "near enemy missed");
    assert!(b.world.units[3].hp < 1e6, "second near enemy missed");
    assert_eq!(b.world.units[4].hp, 1e6, "the far enemy was hit");
    assert_eq!(b.world.units[5].hp, 1e6, "the ally was hit");
    // One Trample at 3 (`:1695`), and six dust puffs (`:1686-1694`).
    assert_eq!(
        dragon_tramples(&b, sounds),
        vec![dragon::LAND_TRAMPLE],
        "landing Trample"
    );
    assert_eq!(b.world.dust.written(), dust + 6, "landing puffs");
}

#[test]
fn the_rear_kick_fires_at_two_point_five() {
    let mut b = dragon_fight("Dragon", "Rat", 30.0, 7);
    // The leap must not win the same tick: this is the kick's fight.
    b.world.units[0].dragon.leap_ready = 1e9;
    b.world.units[0].facing = 0.0;
    dragon_bystander(&mut b, 2, -30.0, 10.0, 1);
    dragon_bystander(&mut b, 3, -20.0, -10.0, 1);
    b.tick(DRAGON_DT);
    assert_eq!(
        b.world.units[0].dragon.phase, PHASE_KICK,
        "three in reach with two behind did not kick"
    );
    let t0 = b.world.time;
    let sounds = b.world.sounds.written();
    let mut fired = None;
    for _ in 0..60 {
        b.tick(DRAGON_DT);
        if b.world.units[2].hp < 1e6 {
            fired = Some(b.world.time - t0);
            break;
        }
    }
    let at = fired.expect("the kick never landed");
    assert!((0.43..0.48).contains(&at), "kick landed at {at} s");
    assert!(b.world.units[3].hp < 1e6, "the second rear body missed");
    assert_eq!(b.world.units[1].hp, 1e6, "the body in front was kicked");
    assert_eq!(
        dragon_tramples(&b, sounds),
        vec![dragon::KICK_TRAMPLE],
        "kick Trample"
    );
    // The kick clears at its own timer and hits only once.
    while b.world.units[0].dragon.phase != PHASE_NONE {
        b.tick(DRAGON_DT);
    }
    assert_eq!(
        dragon_tramples(&b, sounds),
        vec![dragon::KICK_TRAMPLE],
        "the kick repeated"
    );
}

#[test]
fn a_non_dragon_never_kicks() {
    let mut b = dragon_fight("Soldier", "Rat", 30.0, 7);
    dragon_bystander(&mut b, 2, -30.0, 10.0, 1);
    dragon_bystander(&mut b, 3, -20.0, -10.0, 1);
    for _ in 0..120 {
        b.tick(DRAGON_DT);
    }
    assert_eq!(
        b.world.units[0].dragon.phase, PHASE_NONE,
        "a soldier kicked"
    );
}

#[test]
fn the_landing_posts_its_ripple_over_water() {
    // The landing's kind-3 blast is also the ripple request (`:28016-28026`),
    // so a landing over deep water must move the surface.
    let mut b = dragon_fight("Dragon", "Rat", 400.0, 7);
    b.world.terrains.push(world::mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 300.0, y: 300.0 },
        120.0,
    ));
    b.world.rebuild_water();
    b.tick(DRAGON_DT);
    b.world.units[0].dragon.role = 0;
    b.world.units[0].aim = b.world.units[0].pos;
    while b.world.units[0].dragon.phase != PHASE_NONE {
        b.tick(DRAGON_DT);
    }
    let ripple = b.world.water.ripple().expect("the battle runs no ripple");
    assert!(ripple.peak() > 0.0, "the landing raised no ripple");
}

#[test]
fn the_snapshot_publishes_the_leap_pose() {
    let mut b = dragon_fight("Dragon", "Rat", 400.0, 7);
    b.tick(DRAGON_DT);
    let mut snap = Snapshot::default();
    snap.rebuild(&b.world);
    let m = &snap.motion[0];
    // The extracted `at()` sets wings 1 and flap 1 through every leap phase
    // (`c3e6031.pretty.js:2041`, `:2061`).
    assert_eq!(m.dragon_wings, 1.0, "wings");
    assert_eq!(m.dragon_flap, 1.0, "flap");
    // A grounded Soldier publishes none of it.
    let mut b = dragon_fight("Soldier", "Rat", 400.0, 7);
    b.tick(DRAGON_DT);
    let mut snap = Snapshot::default();
    snap.rebuild(&b.world);
    assert_eq!(snap.motion[0].dragon_wings, 0.0);
    assert_eq!(snap.motion[0].dragon_flap, 0.0);
}
