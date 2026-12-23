//! The whole `Jt` non-daze rotation and the hit squash reach the painted unit.

use super::layers_fixture::{draw_moved, fills};
use crate::sim::snapshot::SnapMotion;
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

fn moved(m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(0, AT, 26.0, Step::Left, m))
}

#[test]
fn lean_turns_the_unit_and_zero_lean_is_the_untouched_draw() {
    let rest = moved(Motion::REST);
    assert_eq!(
        rest,
        moved(Motion {
            lean: 0.0,
            ..Motion::REST
        }),
        "zero lean changed the neutral draw"
    );
    let leaned = moved(Motion {
        lean: 0.35,
        ..Motion::REST
    });
    assert!(
        rest.iter().zip(&leaned).any(|(a, b)| a.1 != b.1),
        "lean moved no part"
    );
    assert_eq!(
        rest.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
        leaned.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
        "lean repainted a part"
    );
}

#[test]
fn hit_squash_changes_the_body_extent_and_zero_is_identity() {
    let rest = moved(Motion::REST);
    assert_eq!(
        rest,
        moved(Motion {
            squash_a: 0.0,
            ..Motion::REST
        }),
        "zero squash changed the neutral draw"
    );
    let squashed = moved(Motion {
        squash_a: 0.3,
        ..Motion::REST
    });
    assert!(
        rest.iter().zip(&squashed).any(|(a, b)| a.1 != b.1),
        "hit squash moved no part"
    );
}

#[test]
fn from_snap_maps_lean_and_squash_and_unit_turn_adds_daze() {
    let row = SnapMotion {
        lean: -0.25,
        squash_a: 0.2,
        daze: 0.5,
        time: 0.1,
        index: 2.0,
        ..SnapMotion::default()
    };
    let m = Motion::from_snap(&row, 0.0, 1.0, 0.0, (0.5, 0.5, 0.5));
    assert_eq!(m.lean, -0.25);
    assert_eq!(m.squash_a, 0.2);
    let want = -0.25 + m.daze_turn();
    assert!((m.unit_turn() - want).abs() < 1e-6);
}
