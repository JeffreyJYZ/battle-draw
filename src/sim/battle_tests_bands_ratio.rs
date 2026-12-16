//! Result bands: the extracted thresholds and the survivor ratio.
//!
//! Split from `battle_tests_bands.rs` to keep each file inside the line cap.

use super::*;
use crate::sim::battle::{Band, DECISIVE_RATIO, PYRRHIC_RATIO};

fn army(brush: u32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: 100.0, y: 360.0 }, Vec2 { x: 200.0, y: 360.0 }],
            width: 10.0,
            brush,
        }],
    }
}

#[test]
fn the_bands_are_the_extracted_thresholds() {
    // `jt()`: `r >= 0.5` Decisive, `r < 0.15` Pyrrhic, else Victory
    // (`c3e6031.pretty.js:9938-9943`).
    assert_eq!(DECISIVE_RATIO, 0.5);
    assert_eq!(PYRRHIC_RATIO, 0.15);
    assert_eq!(Band::of(Some(0), 0.9), Band::Decisive);
    assert_eq!(Band::of(Some(0), 0.5), Band::Decisive, "0.5 is inclusive");
    assert_eq!(Band::of(Some(0), 0.49), Band::Victory);
    assert_eq!(
        Band::of(Some(0), 0.15),
        Band::Victory,
        "0.15 is not pyrrhic"
    );
    assert_eq!(Band::of(Some(0), 0.14), Band::Pyrrhic);
    assert_eq!(Band::of(None, 0.0), Band::Ongoing);
    assert_eq!(Band::Decisive.label(), "Decisive victory");
    assert_eq!(Band::Pyrrhic.label(), "Pyrrhic victory");
    assert_eq!(Band::Victory.label(), "Victory");
}

#[test]
fn the_survivor_ratio_drives_the_band() {
    let d = army(super::defs::index_of("Soldier") as u32);
    let mut b = battle::Battle::new_normal(&d, &d, 8);
    b.started = true;
    b.fielded = [true, true];
    let start = b.start_counts[0];
    assert!(start > 0);
    // Kill all but one of team 0, and every one of team 1.
    let mut kept = 0;
    for u in b.world.units.iter_mut() {
        if u.team == 1 {
            u.alive = false;
            u.hp = 0.0;
        } else if u.team == 0 {
            kept += 1;
            if kept > 1 {
                u.alive = false;
                u.hp = 0.0;
            }
        }
    }
    b.done = true;
    b.winner = Some(0);
    // Leave exactly one survivor so the ratio is `1 / start`, whatever the
    // stroke spawned, then assert the band that ratio must produce.
    for u in b.world.units.iter_mut().filter(|u| u.team == 0) {
        u.alive = false;
    }
    b.world
        .units
        .iter_mut()
        .find(|u| u.team == 0)
        .unwrap()
        .alive = true;
    let got = b.survivor_ratio();
    let want = if got >= crate::sim::battle::DECISIVE_RATIO {
        Band::Decisive
    } else if got < crate::sim::battle::PYRRHIC_RATIO {
        Band::Pyrrhic
    } else {
        Band::Victory
    };
    assert_eq!(b.band(), want, "one of {start} surviving gives ratio {got}");
    // And a lone survivor of a bigger army is genuinely pyrrhic. Re-recorded
    // 2026-12-16 (Grenadier/Zombie/Slime/band fix): the denominator is every
    // unit the side ever fielded, so grow the field with dead late bodies rather
    // than rewriting the setup snapshot. Nothing relaxed.
    let soldier = super::defs::index_of("Soldier");
    for _ in 0..40 {
        let mut u = super::world::mk_unit(b.world.units.len() as u32, 0, soldier, Vec2::default());
        u.alive = false;
        u.hp = 0.0;
        b.world.units.push(u);
    }
    assert!(b.survivor_ratio() < 0.15);
    assert_eq!(b.band(), Band::Pyrrhic);
}

/// The bundle's `total[side]` counts every unit ever fielded (`c3:9888-9894`),
/// so a mid-round split or raise cannot push the ratio above 1. Recorded
/// 2026-12-16 with the band fix; it fails on the old setup-snapshot denominator.
#[test]
fn survivor_ratio_counts_late_births_in_the_denominator() {
    let d = army(super::defs::index_of("Soldier") as u32);
    let mut b = battle::Battle::new_normal(&d, &d, 11);
    b.started = true;
    b.fielded = [true, true];
    let late = super::world::mk_unit(
        b.world.units.len() as u32,
        0,
        super::defs::index_of("Slime"),
        Vec2 { x: 100.0, y: 100.0 },
    );
    b.world.units.push(late);
    b.done = true;
    b.winner = Some(0);
    let alive = b.world.alive_of(0) as f32;
    let born = b.world.units.iter().filter(|u| u.team == 0).count() as f32;
    assert!(
        (b.survivor_ratio() - alive / born).abs() < 1e-6,
        "ratio used the setup snapshot instead of all fielded units"
    );
}

#[test]
fn a_clean_sweep_is_decisive() {
    let d = army(super::defs::index_of("Soldier") as u32);
    let mut b = battle::Battle::new_normal(&d, &d, 11);
    b.started = true;
    b.fielded = [true, true];
    // Team 1 wiped, team 0 untouched.
    for u in b.world.units.iter_mut() {
        if u.team == 1 {
            u.alive = false;
            u.hp = 0.0;
        }
    }
    b.done = true;
    b.winner = Some(0);
    assert!((b.survivor_ratio() - 1.0).abs() < 1e-6);
    assert_eq!(b.band(), Band::Decisive);
}
