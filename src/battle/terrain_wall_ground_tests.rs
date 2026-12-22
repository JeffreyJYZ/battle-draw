//! The wall at the ground: its ink reaches the field line and its shadow sits under the base.

use super::*;
use crate::battle::terrain_detail::{bbox, mask};
use crate::sim::snapshot::Snapshot;
use rune::shape::Op;

fn rendered() -> Shape {
    let snap = Snapshot {
        terrains: vec![SnapTerrain {
            kind: 0,
            pos: Vec2 { x: 400.0, y: 400.0 },
            radius: 40.0,
            ..SnapTerrain::default()
        }],
        ..Snapshot::default()
    };
    crate::battle::field::shape(&snap, &[], 1280.0, 720.0)
}

fn face_rgb() -> (f32, f32, f32) {
    (
        WALL_FILL.0 * FACE_DARK,
        WALL_FILL.1 * FACE_DARK,
        WALL_FILL.2 * FACE_DARK,
    )
}

fn near(a: rune::Color, b: (f32, f32, f32)) -> bool {
    (a.r - b.0).abs() < 0.02 && (a.g - b.1).abs() < 0.02 && (a.b - b.2).abs() < 0.02
}

fn fill_bbox(sh: &Shape, hit: impl Fn(rune::Color) -> bool) -> (f32, f32, f32, f32) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for op in &sh.ops {
        // The face is a gradient fill now; its head stop is the tone the other ops compare with.
        let (contours, color) = match op {
            Op::FillCompound {
                contours, color, ..
            } => (contours, *color),
            Op::FillCompoundGradient {
                contours, gradient, ..
            } => (
                contours,
                sh.gradient(*gradient)
                    .stops()
                    .first()
                    .map_or(rune::Color::TRANSPARENT, |s| s.1),
            ),
            _ => continue,
        };
        if hit(color) {
            for p in contours.iter().flatten() {
                x0 = x0.min(p[0]);
                y0 = y0.min(p[1]);
                x1 = x1.max(p[0]);
                y1 = y1.max(p[1]);
            }
        }
    }
    (x0, y0, x1, y1)
}

#[test]
fn wall_ink_reaches_the_ground_line() {
    let sh = rendered();
    let face = face_rgb();
    let fb = fill_bbox(&sh, |c| near(c, face)).3;
    let mb = bbox(&mask(BrushId(22), Vec2 { x: 400.0, y: 400.0 }, 240.0)).3;
    assert!(
        (fb - (mb + WALL_FACE_PX)).abs() <= 1.5,
        "foot {fb:.1} off ground {:.1}",
        mb + WALL_FACE_PX
    );
    let ink = (face.0 * 0.55, face.1 * 0.55, face.2 * 0.55);
    let foot = sh.ops.iter().any(|op| {
        matches!(op, Op::Stroke { points, color, .. } if near(*color, ink)
            && points.iter().any(|p| (p[1] - fb).abs() <= 1.0))
    });
    assert!(foot, "no inked foot line at the ground line");
}

#[test]
fn wall_shadow_sits_under_the_base() {
    let sh = rendered();
    let (fx0, _, fx1, fb) = fill_bbox(&sh, |c| near(c, face_rgb()));
    let is_shadow = |c: rune::Color| c.r < 0.01 && c.g < 0.01 && c.b < 0.01 && c.a < 0.5;
    let (sx0, _, sx1, sb) = fill_bbox(&sh, is_shadow);
    // Allowed offset: 0 px sideways (centred on the base) and at most `WALL_SHADOW_PX` of shadow
    // depth below the foot, the ground the shadow falls on; a sideways poke reads as a second slab.
    assert!(
        sb - fb >= -0.5 && sb - fb <= WALL_SHADOW_PX + 0.5,
        "shadow sits {:.1} from foot",
        sb - fb
    );
    assert!(
        sx0 >= fx0 - 0.5 && sx1 <= fx1 + 0.5,
        "shadow x {sx0:.1}..{sx1:.1} beside base x {fx0:.1}..{fx1:.1}"
    );
}
