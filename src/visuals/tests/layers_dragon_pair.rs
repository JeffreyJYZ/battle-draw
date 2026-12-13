//! Two resting Dragons in one frame: the folded wing must not vary between units.
//!
//! The bestiary capture showed two folded patches and two torso-covering diamonds in one paused
//! frame. The diamonds are leaping Dragons (pose wings 1, flap 1; their beat sweeps the spread
//! wing down and back), the patches resting ones (wings 0, flap 0). What must never vary is the
//! resting wing between two resting units, so these tests hold two Dragons in one drawn frame —
//! opposite facings, different clock, seed and stride, as the field presents them — and read the
//! near wing's membrane back out of the shared shape.

use super::layers_fixture::{bbox, fills, same};
use crate::types::Vec2;
use crate::visuals::{BrushId, Motion};

const DRAGON: u32 = 20;
/// One body radius in points at the pair's quad: the field's 6 * radius at radius 19.
const RADIUS: f32 = 19.0;
const QUAD: f32 = 6.0 * RADIUS;
/// The near wing's membrane: `mix(base, vec3(0.35, 0.08, 0.1), 0.45)` at the fixture's 0.5 grey.
const WING_SKIN: (f32, f32, f32) = (0.4325, 0.311, 0.32);
/// The back band's lower edge, in body radii: the torso's centre is at -1.2 and the folded wing
/// lies along the back above it, so its ink belongs at or above -1.35.
const BACK_BAND: f32 = -1.35;
/// The share of the resting wing's painted area that must lie inside the back band.
const BACK_AREA_MIN: f32 = 0.95;
/// How far two resting wings' extents may differ, in body radii.
const EXTENT_TOL: f32 = 0.01;

fn resting(time: f32, seed: f32, phase: f32) -> Motion {
    Motion {
        time,
        dart_seed: seed,
        walk_phase: phase,
        stride: 1.0,
        ..Motion::REST
    }
}

/// Both Dragons drawn into one shape, as the field draws its units: the first facing right on a
/// still clock, the second facing left three tenths of a second later on its own seed and stride.
fn pair() -> Vec<Vec<[f32; 2]>> {
    let mut sh = rune::Shape::new();
    let draw =
        |sh: &mut rune::Shape, feet: Vec2, facing: f32, step: crate::visuals::Step, m: Motion| {
            crate::visuals::draw_unit_pose(
                sh,
                BrushId(DRAGON),
                crate::visuals::Pose::Rest,
                feet,
                facing,
                QUAD,
                (0.5, 0.5, 0.5),
                step,
                m,
            );
        };
    draw(
        &mut sh,
        Vec2 { x: 300.0, y: 400.0 },
        0.0,
        crate::visuals::Step::Left,
        resting(3.0, 0.0, 0.0),
    );
    draw(
        &mut sh,
        Vec2 { x: 700.0, y: 400.0 },
        std::f32::consts::PI,
        crate::visuals::Step::Right,
        resting(3.37, 0.618034, 2.1),
    );
    fills(&sh)
        .into_iter()
        .filter(|(c, _)| same((c.r, c.g, c.b), WING_SKIN))
        .map(|(_, p)| p)
        .collect()
}

/// Wing points in canonical body radii: relative to the feet, with the facing mirror undone, so
/// a right-facing and a left-facing wing compare point for point.
fn canonical(pts: &[[f32; 2]], feet: Vec2, facing: f32) -> Vec<[f32; 2]> {
    let mx = if facing.cos() >= 0.0 { 1.0 } else { -1.0 };
    pts.iter()
        .map(|p| [(p[0] - feet.x) / (RADIUS * mx), (p[1] - feet.y) / RADIUS])
        .collect()
}

fn inside(x: f32, y: f32, poly: &[[f32; 2]]) -> bool {
    let mut c = false;
    for i in 0..poly.len() {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (
            poly[(i + poly.len() - 1) % poly.len()][0],
            poly[(i + poly.len() - 1) % poly.len()][1],
        );
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            c = !c;
        }
    }
    c
}

#[test]
fn two_resting_dragons_in_one_frame_draw_equal_wings() {
    let wings = pair();
    assert_eq!(wings.len(), 2, "expected one near wing per Dragon");
    let feet = [Vec2 { x: 300.0, y: 400.0 }, Vec2 { x: 700.0, y: 400.0 }];
    let facing = [0.0, std::f32::consts::PI];
    let boxes: Vec<(f32, f32, f32, f32)> = wings
        .iter()
        .zip(feet)
        .zip(facing)
        .map(|((pts, f), a)| bbox(&canonical(pts, f, a)))
        .collect();
    let (a, b) = (boxes[0], boxes[1]);
    for (name, x, y) in [
        ("left", a.0, b.0),
        ("top", a.1, b.1),
        ("right", a.2, b.2),
        ("bottom", a.3, b.3),
    ] {
        assert!(
            (x - y).abs() <= EXTENT_TOL,
            "resting wing {name} extents differ between the two Dragons: {a:?} vs {b:?}"
        );
    }
}

#[test]
fn the_resting_wing_lies_over_the_back_not_the_torso() {
    let wings = pair();
    assert_eq!(wings.len(), 2, "expected one near wing per Dragon");
    let feet = [Vec2 { x: 300.0, y: 400.0 }, Vec2 { x: 700.0, y: 400.0 }];
    let facing = [0.0, std::f32::consts::PI];
    for ((pts, f), a) in wings.iter().zip(feet).zip(facing) {
        let poly = canonical(pts, f, a);
        let (x0, y0, x1, y1) = bbox(&poly);
        let (mut total, mut in_band) = (0u32, 0u32);
        let mut gy = y0;
        while gy <= y1 {
            let mut gx = x0;
            while gx <= x1 {
                if inside(gx, gy, &poly) {
                    total += 1;
                    if gy <= BACK_BAND {
                        in_band += 1;
                    }
                }
                gx += 0.05;
            }
            gy += 0.05;
        }
        assert!(total > 0, "the resting wing painted no area");
        let frac = in_band as f32 / total as f32;
        assert!(
            frac >= BACK_AREA_MIN,
            "only {frac:.3} of the resting wing lies in the back band (y <= {BACK_BAND}), \
             under the {BACK_AREA_MIN} floor: the folded wing must sit over the back, not \
             drape across the torso"
        );
    }
}
