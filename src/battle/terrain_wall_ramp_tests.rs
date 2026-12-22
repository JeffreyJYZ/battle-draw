//! The wall face's `FOOT_DARK` ramp (`walls.frag:154`, `c3e6031.pretty.js:22228`): its colours and
//! the gradient actually painted on the drawn wall.

use super::{FACE_DARK, FOOT_DARK, STONE_TONE, WALL_FILL, WALL_HEIGHT, face_colour};
use crate::sim::snapshot::{SnapTerrain, Snapshot};
use crate::types::Vec2;
use rune::shape::Op;
use rune::{Color, Shape};

fn wall() -> SnapTerrain {
    SnapTerrain {
        kind: 0,
        pos: Vec2 { x: 400.0, y: 400.0 },
        radius: 40.0,
        ..SnapTerrain::default()
    }
}

fn rendered() -> Shape {
    let snap = Snapshot {
        terrains: vec![wall()],
        ..Snapshot::default()
    };
    crate::battle::field::shape(&snap, &[], 1280.0, 720.0)
}

fn near(a: Color, b: (f32, f32, f32)) -> bool {
    (a.r - b.0).abs() < 0.02 && (a.g - b.1).abs() < 0.02 && (a.b - b.2).abs() < 0.02
}

/// The face is `u_fill * FACE_DARK * mix(1, FOOT_DARK, depth/WALL_HEIGHT) * (1 + STONE_TONE *
/// (block*2 - 1))` (`walls.frag:154`). The head is the old flat colour, the foot 18% darker, and a
/// block's own roll moves it by ±`STONE_TONE` about that neutral ramp.
#[test]
fn the_face_ramp_reaches_foot_dark_over_wall_height() {
    let triple = |c: (f32, f32, f32)| [c.0, c.1, c.2];
    let head = triple(face_colour(0.0, 0.5));
    let foot = triple(face_colour(WALL_HEIGHT, 0.5));
    let flat = [
        WALL_FILL.0 * FACE_DARK,
        WALL_FILL.1 * FACE_DARK,
        WALL_FILL.2 * FACE_DARK,
    ];
    for i in 0..3 {
        assert!((head[i] - flat[i]).abs() < 1e-6, "the head is not flat");
        assert!(
            (foot[i] - flat[i] * FOOT_DARK).abs() < 1e-6,
            "the foot missed FOOT_DARK"
        );
        let mid = triple(face_colour(WALL_HEIGHT / 2.0, 0.5));
        assert!(
            (mid[i] - flat[i] * (1.0 + FOOT_DARK) / 2.0).abs() < 1e-6,
            "the ramp is not linear in depth"
        );
        let dark = triple(face_colour(0.0, 0.0))[i];
        let light = triple(face_colour(0.0, 1.0))[i];
        assert!(
            (dark - flat[i] * (1.0 - STONE_TONE)).abs() < 1e-6
                && (light - flat[i] * (1.0 + STONE_TONE)).abs() < 1e-6,
            "STONE_TONE is not +/-5% about the neutral block"
        );
    }
}

/// The gradient is laid on the drawn shape, spanning the visible face strip: its stops are the
/// head and foot tones, so the ramp cannot silently fall back to one flat fill.
#[test]
fn the_drawn_wall_carries_the_face_gradient() {
    let sh = rendered();
    let grad = sh.ops.iter().find_map(|op| match op {
        Op::FillCompoundGradient { gradient, .. } => Some(*gradient),
        _ => None,
    });
    let grad = sh.gradient(grad.expect("the wall drew no face gradient"));
    let stops = grad.stops();
    assert_eq!(stops.len(), 2, "the face ramp has {} stops", stops.len());
    let head = face_colour(0.0, 0.5);
    let foot = face_colour(WALL_HEIGHT, 0.5);
    for (stop, want) in stops.iter().zip([head, foot]) {
        assert!(
            near(stop.1, want),
            "a ramp stop is {} instead of the head/foot tone",
            stop.0
        );
    }
}
