//! The field's ant hills: the scenery `Snapshot::hills` carries is actually drawn, and only while
//! it is alive.
//!
//! The hill is not a unit and has no brush, so a renderer that only walks `snap.units` silently
//! drops it. Each test reads the built `Shape` back, so it holds the drawn mound rather than the
//! snapshot that fed it.

use super::field_fixture::{H, W, fills, render};
use crate::sim::snapshot::{SnapHill, Snapshot};
use crate::types::Vec2;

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
