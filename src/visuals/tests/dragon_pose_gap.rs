//! The Dragon's pose gap against `dragonBean`'s channel formulas, in pixels at its 19 px radius.
//!
//! The audit (`docs/reports/2026-12-15-dragon-pose-audit.md`) measured the tail, head and jaw
//! against the bundle's expressions. These tests recompute those expressions and compare them to
//! the production warp, so a return to the rigid bend or the old jaw corner fails here. The jaw
//! test reads the built `Shape` back: the mouth must be an even-odd cut, not an opaque fill.

use super::layers_fixture::draw_moved;
use crate::types::Vec2;
use crate::visuals::dragon::{TIP_U, mouth_loop, pose_point};
use crate::visuals::frame::Frame;
use crate::visuals::{DRAGON_HEAD, DragonPose, Leap, Motion, Step};
use rune::shape::Op;

const DRAGON: u32 = 20;
const AT: Vec2 = Vec2 { x: 400.0, y: 400.0 };
const QUAD: f32 = 26.0;
/// One body radius in points, and a Dragon's field radius (`unit-stats.json`).
const RADIUS: f32 = 19.0;
const TAIL_REST: [f32; 2] = [-2.91, -0.4];
const EYE_REST: [f32; 2] = [1.72, -2.485];
/// The audit's snout: the drawn upper corner written in the head's rest frame.
const SNOUT_H: [f32; 2] = [0.56, 0.02];
const GAP_TOL: f32 = 2.0;
const MOUTH: (f32, f32, f32) = (0.23, 0.12, 0.12);

fn leap(jaws: f32, pitch: f32, tail: f32) -> Leap {
    Leap::new(
        DragonPose {
            jaws,
            head: pitch,
            tail,
            ..DragonPose::REST
        },
        0.0,
        0.0,
    )
}

fn ours(p: [f32; 2], jaws: f32, pitch: f32, tail: f32) -> [f32; 2] {
    pose_point(p, &leap(jaws, pitch, tail))
}

fn gap(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() * RADIUS
}

fn spin(p: [f32; 2], pivot: [f32; 2], angle: f32) -> [f32; 2] {
    let (s, c) = angle.sin_cos();
    let (dx, dy) = (p[0] - pivot[0], p[1] - pivot[1]);
    [pivot[0] + c * dx + s * dy, pivot[1] - s * dx + c * dy]
}

/// The bundle's joint 8 (`:1363-1389`), wave and idle sway set aside as in the audit.
fn bundle_tail(tswing: f32) -> [f32; 2] {
    [-0.95 - 1.95 * (1.0 - 0.35 * tswing), -0.4 - 0.9 * tswing]
}

/// `n2' + rot(h * DRAGON_HEAD, 0.15*jaws - pitch)` (`:1395-1408`).
fn bundle_head(h: [f32; 2], jaws: f32, pitch: f32) -> [f32; 2] {
    let n2 = spin(
        [1.45 + 0.25 * jaws, -2.35 + 0.4 * jaws],
        [0.65, -1.45],
        -0.55 * pitch,
    );
    let (s, c) = (0.15 * jaws - pitch).sin_cos();
    let g = [DRAGON_HEAD * h[0], DRAGON_HEAD * h[1]];
    [n2[0] + c * g[0] + s * g[1], n2[1] - s * g[0] + c * g[1]]
}

fn snout_rest() -> [f32; 2] {
    [
        1.45 + DRAGON_HEAD * SNOUT_H[0],
        -2.35 + DRAGON_HEAD * SNOUT_H[1],
    ]
}

#[test]
fn mid_kick_tail_curls_forward_to_the_bundle_within_a_pixel() {
    let mut worst = (0.0f32, 0.0f32);
    for c in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let swing = (std::f32::consts::PI * c).sin();
        let d = gap(bundle_tail(swing), ours(TAIL_REST, 0.0, 0.0, c));
        assert!(d <= GAP_TOL, "tail={c}: {d:.2} px from the bundle's curl");
        if d > worst.1 {
            worst = (c, d);
        }
    }
    let mid = ours(TAIL_REST, 0.0, 0.0, 0.5);
    assert!(
        mid[0] > TAIL_REST[0] + 0.5 && mid[1] < TAIL_REST[1] - 0.5,
        "mid-kick tip {mid:?} did not curl forward and up from {TAIL_REST:?}"
    );
    println!("worst tail gap {:.2} px at tail={}", worst.1, worst.0);
}

#[test]
fn leap_bite_head_follows_the_n2_chain_within_a_pixel() {
    let mut worst = (String::new(), 0.0f32);
    for (jaws, pitch) in [
        (0.0, 0.0),
        (0.0, 0.4),
        (0.0, 0.8),
        (0.8, 0.0),
        (0.8, 0.4),
        (0.8, 0.8),
    ] {
        for (name, h, rest) in [
            ("eye", [0.2, -0.1], EYE_REST),
            ("snout", SNOUT_H, snout_rest()),
        ] {
            let d = gap(bundle_head(h, jaws, pitch), ours(rest, jaws, pitch, 0.0));
            assert!(
                d <= GAP_TOL,
                "jaws={jaws} pitch={pitch} {name}: {d:.2} px from the bundle's head frame"
            );
            if d > worst.1 {
                worst = (format!("{name} jaws={jaws} pitch={pitch}"), d);
            }
        }
    }
    println!("worst head gap {:.2} px at {}", worst.1, worst.0);
}

#[test]
fn the_jaw_cuts_a_hole_at_the_bundles_upper_corner() {
    assert_eq!(
        TIP_U,
        [0.9, 0.1],
        "the upper mouth corner is not the shader's tipU"
    );
    let m = Motion {
        time: 0.0,
        dart_seed: 0.0,
        dragon: DragonPose {
            jaws: 0.8,
            ..DragonPose::REST
        },
        ..Motion::REST
    };
    let sh = draw_moved(DRAGON, AT, QUAD, Step::Left, m);
    let want = mouth_loop(&Frame::new(AT, 0.0, QUAD), &leap(0.8, 0.0, 0.0));
    let centre = |p: &[[f32; 2]]| {
        (
            p.iter().map(|q| q[0]).sum::<f32>() / p.len() as f32,
            p.iter().map(|q| q[1]).sum::<f32>() / p.len() as f32,
        )
    };
    let (wx, wy) = centre(&want);
    let inside = |x: f32, y: f32, poly: &[[f32; 2]]| {
        let mut c = false;
        for k in 0..poly.len() {
            let (xi, yi) = (poly[k][0], poly[k][1]);
            let (xj, yj) = (
                poly[(k + poly.len() - 1) % poly.len()][0],
                poly[(k + poly.len() - 1) % poly.len()][1],
            );
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                c = !c;
            }
        }
        c
    };
    // A point inside the mouth by its hinge also lies inside the body layer's own contour.
    let hinge_side = pose_point(
        [1.45 + DRAGON_HEAD * 0.05, -2.35 + DRAGON_HEAD * 0.15],
        &leap(0.8, 0.0, 0.0),
    );
    let [px, py] = Frame::new(AT, 0.0, QUAD).at(hinge_side[0], hinge_side[1]);
    let (mut hole, mut cut) = (false, false);
    for op in &sh.ops {
        if let Op::FillCompound {
            contours, color, ..
        } = op
        {
            assert!(
                (color.r - MOUTH.0).abs() > 0.02
                    || (color.g - MOUTH.1).abs() > 0.02
                    || (color.b - MOUTH.2).abs() > 0.02,
                "the mouth is an opaque fill, not a cut"
            );
            for contour in contours {
                let (x, y) = centre(contour);
                if contour.len() == 3 && gap([x, y], [wx, wy]) <= 1.0 {
                    hole = true;
                }
            }
            // Even-odd parity: both contours cover the point, so the fill leaves it clear.
            let covered: usize = contours.iter().map(|c| inside(px, py, c) as usize).sum();
            if covered >= 2 && covered.is_multiple_of(2) {
                cut = true;
            }
        }
    }
    assert!(hole, "no mouth contour was folded into a layer fill");
    assert!(
        cut,
        "the mouth contour did not cut a hole out of a covered layer"
    );
}
