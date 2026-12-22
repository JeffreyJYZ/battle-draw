//! The orb's spell tints: the shape-21 branch's `more.w` colours (`c3e6031.pretty.js:22213`,
//! written from the Mage's `subState` at `:24223`), painted through the real orb painter.
//!
//! The sim has no Mage cast state, so production always passes spell 0; these drive the painter
//! with the other three tints to pin the exact branch.

use super::layers_fixture::{draw_moved, fills, same};
use crate::types::Vec2;
use crate::visuals::frame::Frame;
use crate::visuals::mage_orb::{self, ORB_DEFAULT, orb_tint};
use crate::visuals::*;

const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };

fn has(sh: &rune::Shape, c: (f32, f32, f32)) -> bool {
    fills(sh)
        .iter()
        .any(|(col, _)| same((col.r, col.g, col.b), c))
}

#[test]
fn each_spell_tints_the_orb_and_keeps_the_glint_white() {
    let m = Motion::REST;
    let f = Frame::new(AT, 0.0, 26.0);
    for spell in [0u8, 1, 2, 3] {
        let mut sh = rune::Shape::new();
        mage_orb::draw(&mut sh, &f, &m, spell);
        assert!(has(&sh, orb_tint(spell)), "spell {spell} tint missing");
        assert!(has(&sh, (1.0, 1.0, 1.0)), "spell {spell} lost the glint");
    }
}

#[test]
fn no_other_brush_draws_the_orb_ink() {
    let glow = mage_orb::mix_white(ORB_DEFAULT, 0.7);
    for brush in [0u32, 3, 5, 7, 20] {
        let base = draw_moved(brush, AT, 26.0, Step::Left, Motion::REST);
        // `raise` is the Mage's own channel: every other brush must ignore it.
        let moved = draw_moved(
            brush,
            AT,
            26.0,
            Step::Left,
            Motion {
                raise: 1.0,
                ..Motion::REST
            },
        );
        assert!(!has(&base, glow), "brush {brush} drew a Mage glow");
        assert!(
            fills(&base) == fills(&moved),
            "brush {brush} moved with raise"
        );
    }
}
