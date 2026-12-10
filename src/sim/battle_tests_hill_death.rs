//! The hill's death through `Battle::tick`: its reserve spills out as live
//! ants, soldiers first, and its `onDeath` adds four dust puffs
//! (`c3e6031.pretty.js:4520-4562`, `module527.txt:455-466`).

use crate::sim::battle;
use crate::sim::defs::{self, HILL_HP};
use crate::sim::dust::DustKind;
use crate::sim::fmath::Det;
use crate::sim::hill_death::{DEATH_PUFF_SIZE, DEATH_PUFFS, SPILL_SPEED, spill_radius};
use crate::sim::world::UnitKind;
use crate::types::{Drawing, Stroke, Vec2};

/// A drawing with ants along a short stroke, the way a player draws a hill.
fn ants(x0: f32, x1: f32, y: f32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
            width: 14.0,
            brush: defs::index_of("Ant") as u32,
        }],
    }
}

fn battle_with_hill(seed: u64) -> battle::Battle {
    let mut b = battle::Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), seed);
    b.started = true;
    b
}

#[test]
fn a_killed_hill_spills_its_reserve_soldiers_first_and_puffs_dust() {
    let mut b = battle_with_hill(9);
    let hill = b.colonies[0].hill_unit.expect("the colony emitted a hill");
    let first_new = b.world.units.len();
    let dust0 = b.world.dust.written();
    // A reserve of two workers and three soldiers (`col.indoors` is their sum).
    b.colonies[0].workers = 2;
    b.colonies[0].soldiers = 3;
    crate::sim::damage::apply(&mut b.world, hill, HILL_HP, -1);
    b.tick(1.0 / 60.0);

    let spilled: Vec<&crate::sim::world::Unit> = b.world.units[first_new..]
        .iter()
        .filter(|u| u.alive && u.colony == 0)
        .collect();
    assert_eq!(spilled.len(), 5, "the reserve did not spill");
    let kinds: Vec<UnitKind> = spilled.iter().map(|u| u.kind).collect();
    assert_eq!(
        kinds,
        vec![
            UnitKind::SoldierAnt,
            UnitKind::SoldierAnt,
            UnitKind::SoldierAnt,
            UnitKind::Ant,
            UnitKind::Ant
        ],
        "the spill is not soldiers first"
    );
    for u in spilled {
        let speed = u.vel.x.det_hypot(u.vel.y);
        assert!((speed - SPILL_SPEED).abs() < 1e-4, "speed {speed}");
        let mut diff = u.vel.y.det_atan2(u.vel.x) - u.facing;
        while diff > std::f32::consts::PI {
            diff -= std::f32::consts::TAU;
        }
        while diff < -std::f32::consts::PI {
            diff += std::f32::consts::TAU;
        }
        assert!(diff.abs() < 1e-4, "the spill is not radial");
    }

    assert_eq!(
        b.world.dust.written() - dust0,
        DEATH_PUFFS as u64,
        "a dead hill adds four dust puffs"
    );
    for k in 0..DEATH_PUFFS as u64 {
        let d = b.world.dust.get(dust0 + k).expect("a death puff was lost");
        assert_eq!(d.kind, DustKind::Dust);
        assert!((d.size - DEATH_PUFF_SIZE).abs() < 1e-6);
    }
}

/// The spill ring is `Yt.n(size) = (7 + 5 * size) * 1.1` (`module527.txt:402-404`,
/// `c3e6031.pretty.js:4531`), not the hill body's raw radius.
#[test]
fn the_spill_ring_follows_the_mound_size() {
    let mut b = battle_with_hill(13);
    let hill = b.colonies[0].hill_unit.expect("hill body");
    b.world.units[hill].aim.x = 3.0;
    b.colonies[0].workers = 60;
    let (hx, hy) = (b.world.units[hill].pos.x, b.world.units[hill].pos.y);
    let first_new = b.world.units.len();
    crate::sim::damage::apply(&mut b.world, hill, HILL_HP, -1);
    b.tick(1.0 / 60.0);

    let r = spill_radius(3.0);
    assert!((r - 24.2).abs() < 1e-4, "(7 + 5 * 3) * 1.1, got {r}");
    assert!(
        spill_radius(3.0) > spill_radius(1.0),
        "not growing with size"
    );
    let spilled: Vec<&crate::sim::world::Unit> = b.world.units[first_new..]
        .iter()
        .filter(|u| u.alive)
        .collect();
    assert_eq!(spilled.len(), 60);
    let mut widest = 0.0f32;
    for u in spilled {
        let dx = (u.pos.x - hx).abs();
        let dy = (u.pos.y - hy).abs();
        assert!(dx <= r * 0.6 + 1e-3, "dx {dx} past {}", r * 0.6);
        assert!(dy <= r * 0.4 + 1e-3, "dy {dy} past {}", r * 0.4);
        widest = widest.max(dx);
    }
    // The raw hill radius (7) would cap x at 7 * 0.6 = 4.2.
    assert!(
        widest > 7.0 * 0.6,
        "the spill used the raw radius: widest {widest}"
    );
}

#[test]
fn the_death_spill_is_deterministic() {
    let run = || {
        let mut b = battle_with_hill(41);
        let hill = b.colonies[0].hill_unit.expect("hill");
        let first_new = b.world.units.len();
        let dust0 = b.world.dust.written();
        b.colonies[0].workers = 4;
        b.colonies[0].soldiers = 2;
        crate::sim::damage::apply(&mut b.world, hill, HILL_HP, -1);
        b.tick(1.0 / 60.0);
        let units: Vec<(UnitKind, Vec2, Vec2)> = b.world.units[first_new..]
            .iter()
            .map(|u| (u.kind, u.pos, u.vel))
            .collect();
        let dust: Vec<crate::sim::dust::DustEvent> = (0..DEATH_PUFFS as u64)
            .filter_map(|k| b.world.dust.get(dust0 + k))
            .collect();
        (units, dust)
    };
    assert_eq!(run(), run());
}
