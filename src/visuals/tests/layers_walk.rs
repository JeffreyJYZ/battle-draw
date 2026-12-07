//! The walk: two phases of the shader's `footStep` cycle, chosen by the unit's own phase.
//!
//! The shader animates a continuous cycle (`c3e6031.pretty.js:22213`); a frozen silhouette carries
//! two of its states. These tests hold that the two states are reachable, that they differ for a
//! brush with legs, that they do not for a brush without, and that the pass stays in budget.

use super::layers_fixture::{fills, same};
use crate::test_alloc;
use crate::types::Vec2;
use crate::visuals::*;

#[test]
fn two_walk_phases_draw_different_geometry_for_the_same_brush() {
    let feet = Vec2 { x: 400.0, y: 400.0 };
    let left = super::layers_fixture::draw(0, feet, Step::Left);
    let right = super::layers_fixture::draw(0, feet, Step::Right);
    let (lf, rf) = (fills(&left), fills(&right));
    assert_eq!(lf.len(), rf.len(), "the phases drew different part counts");
    assert!(
        lf.iter().zip(&rf).any(|(a, b)| a.1 != b.1),
        "the two walk phases drew identical geometry"
    );

    // The step is the feet, not the body: the body fill is the same in both.
    let body_of = |f: &[(rune::Color, Vec<[f32; 2]>)]| -> Vec<[f32; 2]> {
        f.iter()
            .find(|(c, _)| same((c.r, c.g, c.b), (0.5, 0.5, 0.5)))
            .map(|x| x.1.clone())
            .expect("a body")
    };
    assert_eq!(
        body_of(&lf),
        body_of(&rf),
        "the walk moved the body, not the feet"
    );

    // Each foot is its own layer with its own limb index: that is what lets it step on its own.
    let desc = self::desc(BrushId(0));
    let limbs: Vec<i8> = desc
        .layers
        .iter()
        .filter(|l| l.limb >= 0)
        .map(|l| l.limb)
        .collect();
    assert_eq!(
        limbs,
        vec![0, 1],
        "the soldier's two feet are not two limbs"
    );

    // Both phases move, and each limb moves between them: neither phase is the rest pose.
    let w = walk_of(BrushId(0));
    assert!(w.has, "the soldier has no walk");
    assert_ne!(w.offsets[0], w.offsets[1], "both phases are the same step");
    for limb in 0..2 {
        assert_ne!(
            w.offsets[0][limb], w.offsets[1][limb],
            "limb {limb} does not move between the phases"
        );
    }

    // A brush the shader gives no legs to draws the same body in both: a slime does not step.
    let spot = Vec2 { x: 400.0, y: 400.0 };
    let sl = fills(&super::layers_fixture::draw(17, spot, Step::Left));
    let sr = fills(&super::layers_fixture::draw(17, spot, Step::Right));
    assert_eq!(sl, sr, "a slime stepped");
}

#[test]
fn the_draw_path_allocates_nothing_after_parse() {
    // The parse is once. After it, the draw itself allocates nothing: every lookup returns a static
    // slice, and the only memory a unit costs is the receiving `Shape`'s own op list, which the
    // field builds for the frame.
    let feet = Vec2 { x: 400.0, y: 400.0 };
    let _ = super::layers_fixture::draw(0, feet, Step::Left); // force the parse
    let before = test_alloc::count();
    test_alloc::arm(true);
    let mut n = 0usize;
    for i in 0..10_000u32 {
        let layers = layers_pose(BrushId(i % 29), Pose::Rest);
        n += layers.len();
        for l in layers {
            n += l.loops.len();
            let _ = l.shade((0.5, 0.5, 0.5));
        }
        let _ = walk_of(BrushId(i % 29));
        let _ = Step::of_phase(i as f32 * 0.1, 1.0);
    }
    test_alloc::arm(false);
    assert_eq!(test_alloc::count() - before, 0, "a layer lookup allocated");
    assert!(n > 0, "nothing was walked");
}

#[test]
fn the_shape_count_is_bounded() {
    // One op per layer, and no layer is ever empty: a brush over the budget is a generator bug.
    for i in 0..29usize {
        let layers = self::desc(BrushId(i as u32)).layers;
        assert!(!layers.is_empty(), "brush {i} has no layers");
        assert!(
            layers.len() <= MAX_LAYERS,
            "brush {i} draws {} layers, over the budget",
            layers.len()
        );
        for l in layers {
            assert!(
                l.loops.iter().any(|lp| lp.pts.len() >= 3),
                "brush {i} layer '{}' has no fillable loop",
                l.tag
            );
        }
    }
}
