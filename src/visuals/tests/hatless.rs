//! Production pin for the 2026-12-16 hat knock-off: the sim publishes
//! `hatless` as `v_shape & 64` (`c3e6031.pretty.js:22209`), and the layered
//! draw must then skip the headgear while keeping the body and the eyes.

use super::layers_fixture::{IVORY, draw_moved, fills, same};
use crate::types::Vec2;
use crate::visuals::{Motion, Step};

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
/// `SOLDIER_HELMET` from `render/accents.ts`, pinned in `cavalry_coat.rs`.
const HELMET: (f32, f32, f32) = (0.18, 0.256, 0.331);

fn painted(m: Motion) -> Vec<(rune::Color, Vec<[f32; 2]>)> {
    fills(&draw_moved(0, AT, 26.0, Step::Left, m))
}

#[test]
fn a_hatless_unit_drops_its_headgear_but_keeps_body_and_eyes() {
    let hatted = painted(Motion::REST);
    let bare = painted(Motion {
        hatless: true,
        ..Motion::REST
    });
    assert!(
        hatted.iter().any(|(c, _)| same((c.r, c.g, c.b), HELMET)),
        "the rest Soldier drew no helmet to remove"
    );
    assert!(
        bare.iter().all(|(c, _)| !same((c.r, c.g, c.b), HELMET)),
        "a hatless Soldier still drew its helmet"
    );
    assert!(
        bare.iter()
            .any(|(c, _)| same((c.r, c.g, c.b), (0.5, 0.5, 0.5))),
        "the body fill disappeared with the hat"
    );
    assert!(
        bare.iter().any(|(c, _)| same((c.r, c.g, c.b), IVORY)),
        "the eye fill disappeared with the hat"
    );
    assert!(bare.len() < hatted.len(), "no layer was removed at all");
}
