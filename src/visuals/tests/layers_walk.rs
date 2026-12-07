//! The walk: the shader's continuous `footStep` cycle, read at the unit's own phase.
//!
//! The shader animates a continuous cycle (`c3e6031.pretty.js:22213`); these tests hold that the
//! curve is read continuously (three consecutive phases, three geometries), that a brush with no
//! legs never steps, and that a still unit keeps its feet where the geometry put them.

use super::layers_fixture::{draw, draw_moved, fills, same};
use crate::test_alloc;
use crate::types::Vec2;
use crate::visuals::*;

/// A walking motion at `phase`: full stride, so the foot curve is the only thing that moves.
fn walking(phase: f32) -> Motion {
    Motion {
        walk_phase: phase,
        stride: 1.0,
        ..Motion::REST
    }
}

/// The boot-coloured fills: a bean's two feet.
fn feet(sh: &rune::Shape) -> Vec<Vec<[f32; 2]>> {
    fills(sh)
        .into_iter()
        .filter(|(c, _)| same((c.r, c.g, c.b), (0.165, 0.153, 0.188)))
        .map(|(_, p)| p)
        .collect()
}

/// The mean of a point list, one coordinate.
fn mean(pts: &[[f32; 2]], axis: usize) -> f32 {
    pts.iter().map(|p| p[axis]).sum::<f32>() / pts.len() as f32
}

#[test]
fn three_consecutive_phases_draw_three_different_walks() {
    let feet_at = Vec2 { x: 400.0, y: 400.0 };
    let draw_at = |p: f32| draw_moved(0, feet_at, 26.0, Step::of_phase(p), walking(p));
    // The planted half of the cycle: the foot slides back under the body, monotonically.
    let phases = [0.2f32, 0.4, 0.6];
    let draws: Vec<_> = phases.iter().map(|p| feet(&draw_at(*p))).collect();
    for (i, d) in draws.iter().enumerate() {
        assert_eq!(d.len(), 2, "phase {} drew {} feet", phases[i], d.len());
    }
    for w in draws.windows(2) {
        assert_ne!(w[0], w[1], "two consecutive phases drew the same feet");
    }
    // The ankle (a foot's centre) moves one way each phase, not back and forth.
    let xs: Vec<f32> = draws.iter().map(|d| mean(&d[0], 0)).collect();
    assert!(
        (xs[0] - xs[1]) * (xs[1] - xs[2]) > 0.0 && xs[0] != xs[1] && xs[1] != xs[2],
        "the ankle is not moving monotonically: {xs:?}"
    );
    // And it moves by the curve itself, not by a table's two states: the drawn travel is
    // `footStep`'s, in points (the fixture's quad is 26 across, so one body radius is 26/6).
    let walk = walk_of(BrushId(0));
    let want = |p: f32| {
        let (x, _) = foot_step(p);
        x * walk.reach
    };
    let scale = 26.0 / 6.0;
    assert!(
        ((xs[0] - xs[1]) - (want(phases[0]) - want(phases[1])) * scale).abs() < 1e-2,
        "the ankle moved {} but the curve says {}",
        xs[0] - xs[1],
        (want(phases[0]) - want(phases[1])) * scale
    );
}

#[test]
fn a_still_unit_keeps_its_feet() {
    let feet_at = Vec2 { x: 400.0, y: 400.0 };
    // `amp = clamp(walk.y, 0, 1)`: with no stride the phase draws nothing.
    let left = fills(&draw(0, feet_at, Step::Left));
    let right = fills(&draw(0, feet_at, Step::Right));
    assert_eq!(left, right, "a still unit stepped");
    // A brush the shader gives no legs to draws the same body at every phase: a slime does not step.
    let sl = fills(&draw(17, feet_at, Step::Left));
    let sr = fills(&draw(17, feet_at, Step::Right));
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
        let _ = Step::of_phase(i as f32 * 0.1);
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
