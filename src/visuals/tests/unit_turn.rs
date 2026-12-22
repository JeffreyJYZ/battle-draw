//! The daze wobble turning a whole unit, drawn: `Jt`'s daze term (`c3e6031.pretty.js:26170`) is
//! added to the unit's own rotation (`:26249`), so every part turns about the feet together.
//!
//! The face branches only from `daze > 0.2` (`:22213`), so a daze of 0.1 isolates the rotation:
//! on the unported code the draw is byte-identical to rest.

use super::layers_fixture::{draw_moved, fills};
use crate::types::Vec2;
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

fn moved(m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(0, AT, 26.0, Step::Left, m))
}

#[test]
fn a_dazed_unit_is_turned_and_a_calm_one_is_not() {
    let rest = moved(Motion::REST);
    // A clock alone is not a turn: the wobble is gated on the dazed weight.
    assert_eq!(
        rest,
        moved(Motion {
            time: 5.0,
            ..Motion::REST
        }),
        "time turned a unit that is not dazed"
    );
    // Under the face's 0.2 branch this can only be the body rotation.
    let dazed = moved(Motion {
        daze: 0.1,
        time: 0.7,
        ..Motion::REST
    });
    assert!(
        rest.iter().zip(&dazed).any(|(a, b)| a.1 != b.1),
        "a dazed unit drew exactly as a calm one"
    );
    // Every fill keeps its colour: the turn moves parts, it does not repaint them.
    assert_eq!(
        rest.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
        dazed.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
        "the turn changed a part's colour"
    );
}

#[test]
fn the_wobble_swings_with_time() {
    let at = |time: f32| {
        moved(Motion {
            daze: 0.1,
            time,
            ..Motion::REST
        })
    };
    assert_ne!(at(0.0), at(0.2), "the wobble held still over time");
}
