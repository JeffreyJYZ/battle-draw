//! The field's ant hills: the scenery `Snapshot::hills` carries is actually drawn, and only while
//! it is alive.
//!
//! The hill is not a unit and has no brush, so a renderer that only walks `snap.units` silently
//! drops it. Each test reads the built `Shape` back, so it holds the drawn mound rather than the
//! snapshot that fed it.

use super::field_fixture::{H, W, bbox, fills, render};
use crate::sim::snapshot::{SnapHill, SnapHillGrowth, Snapshot};
use crate::types::Vec2;
use crate::visuals::HOLE_DARK;

fn hill(alive: bool, burning: bool) -> SnapHill {
    SnapHill {
        pos: Vec2 {
            x: W * 0.5,
            y: H * 0.5,
        },
        radius: 7.0,
        hp_ratio: 1.0,
        team: 0,
        alive,
        burning,
    }
}

fn render_hill(h: SnapHill) -> rune::Shape {
    let s = Snapshot {
        hills: vec![h],
        ..Snapshot::default()
    };
    render(&s)
}

#[test]
fn a_live_hill_is_drawn_and_a_dead_one_is_not() {
    let live = fills(&render_hill(hill(true, false)));
    // The mound, its hole's ring, the dark inside it and the cap.
    assert!(
        live.len() >= 4,
        "a live hill drew {} parts, not a mound with its hole",
        live.len()
    );
    let dead = fills(&render_hill(hill(false, false)));
    assert!(
        dead.is_empty(),
        "a dead hill still drew {} parts",
        dead.len()
    );
}

#[test]
fn a_burning_hill_draws_charred() {
    let sum = |sh: &rune::Shape| -> f32 {
        fills(sh)
            .iter()
            .map(|(c, _)| c.r + c.g + c.b)
            .fold(0.0, f32::max)
    };
    let plain = sum(&render_hill(hill(true, false)));
    let burnt = sum(&render_hill(hill(true, true)));
    assert!(
        burnt < plain,
        "a burning hill's brightest part ({burnt}) is not darker than a calm one's ({plain})"
    );
}

/// The dark fills of a shape: the hole on top of the hill and one per entrance.
fn dark_holes(sh: &rune::Shape) -> usize {
    let dark = |c: &rune::Color| {
        (c.r - HOLE_DARK.0).abs() < 1e-4
            && (c.g - HOLE_DARK.1).abs() < 1e-4
            && (c.b - HOLE_DARK.2).abs() < 1e-4
    };
    fills(sh).iter().filter(|(c, _)| dark(c)).count()
}

/// The centres of a shape's dark fills, in paint order: the top eye, then one per entrance.
fn dark_centres(sh: &rune::Shape) -> Vec<[f32; 2]> {
    fills(sh)
        .into_iter()
        .filter(|(c, _)| {
            (c.r - HOLE_DARK.0).abs() < 1e-4
                && (c.g - HOLE_DARK.1).abs() < 1e-4
                && (c.b - HOLE_DARK.2).abs() < 1e-4
        })
        .map(|(_, p)| {
            let n = p.len().max(1) as f32;
            let (x, y) = p.iter().fold((0.0, 0.0), |a, q| (a.0 + q[0], a.1 + q[1]));
            [x / n, y / n]
        })
        .collect()
}

#[test]
fn the_growth_rows_wander_turns_the_entrances() {
    // `SnapHillGrowth::wander` is the hill unit's own `more.z`: changing it must turn the holes
    // the field draws, and leave the one on top where it is.
    let holes = |wander: f32| {
        let s = Snapshot {
            hills: vec![hill(true, false)],
            hill_growth: vec![SnapHillGrowth {
                size: 0.5,
                entrances: 3,
                wander,
            }],
            ..Snapshot::default()
        };
        dark_centres(&render(&s))
    };
    let still = holes(0.0);
    let turned = holes(0.6);
    assert_eq!(still.len(), 4, "not the top eye and three entrances");
    assert_eq!(still.len(), turned.len());
    assert!(
        (still[0][0] - turned[0][0]).abs() < 1e-3 && (still[0][1] - turned[0][1]).abs() < 1e-3,
        "the top hole moved with the wander"
    );
    assert!(
        still
            .iter()
            .zip(&turned)
            .skip(1)
            .any(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) > 1.0),
        "the wander never reached the entrances"
    );
}

#[test]
fn the_hills_growth_row_sets_its_entrances_and_size() {
    let with = |size: f32, entrances: u8| Snapshot {
        hills: vec![hill(true, false)],
        hill_growth: vec![SnapHillGrowth {
            size,
            entrances,
            wander: 0.0,
        }],
        ..Snapshot::default()
    };
    for n in 1..=4u8 {
        assert_eq!(
            dark_holes(&render(&with(0.5, n))),
            1 + n as usize,
            "the hill drew the wrong number of holes for {n} entrances"
        );
    }
    // The growth row's size, not the hill's remaining life (1.0 here), sets the mound: a size-0
    // row draws the low ring, a size-1 row the tall heap.
    let height = |size: f32| bbox(&fills(&render(&with(size, 0)))[0].1).3;
    assert!(
        height(1.0) > height(0.0) + 1.0,
        "the mound did not grow with its growth row: {} against {}",
        height(1.0),
        height(0.0)
    );
}
