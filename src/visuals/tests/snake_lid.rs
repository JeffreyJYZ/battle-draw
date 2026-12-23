//! The Snake's heavy lid (`c3e6031.pretty.js:22213`): exact ellipse, sloping line and
//! `upper` skull/hinge clip, its fill and ink, shade order and whole-frame transforms.

use super::daze_fixture::{AT, R, bbox, draw_moved};
use crate::types::BrushId;
use crate::visuals::frame::Frame;
use crate::visuals::snake_lid as lid;
use crate::visuals::*;
use rune::shape::Op;

const SNAKE: u32 = 14;
const INK: (f32, f32, f32) = (0.114, 0.102, 0.133);
const SKIN: (f32, f32, f32) = (0.5, 0.5, 0.5);
const LID_FILL: (f32, f32, f32) = (0.275, 0.275, 0.275);

fn draw(m: Motion) -> rune::Shape {
    draw_moved(SNAKE, AT, 26.0, Step::Left, m)
}

fn exact(c: rune::Color, w: (f32, f32, f32)) -> bool {
    (c.r - w.0).abs() < 1e-5 && (c.g - w.1).abs() < 1e-5 && (c.b - w.2).abs() < 1e-5
}

fn fills_of(sh: &rune::Shape, want: (f32, f32, f32)) -> Vec<(usize, Vec<Vec<[f32; 2]>>)> {
    sh.ops
        .iter()
        .enumerate()
        .filter_map(|(i, op)| match op {
            Op::FillCompound {
                contours, color, ..
            } if exact(*color, want) => Some((i, contours.to_vec())),
            _ => None,
        })
        .collect()
}

fn lid_fill(sh: &rune::Shape) -> (usize, Vec<[f32; 2]>) {
    let f = fills_of(sh, LID_FILL);
    assert_eq!(f.len(), 1, "expected one lid fill, got {}", f.len());
    assert_eq!(f[0].1.len(), 1, "lid must be one closed loop");
    (f[0].0, f[0].1[0].clone())
}

fn lid_stroke(sh: &rune::Shape, fill_idx: usize) {
    let (i, w, c) = sh
        .ops
        .iter()
        .enumerate()
        .find_map(|(i, op)| match op {
            Op::Stroke {
                points,
                width,
                color,
                ..
            } if points.len() == lid::lid_outline().len() => Some((i, *width, *color)),
            _ => None,
        })
        .expect("no lid ink stroke");
    assert_eq!(i + 1, fill_idx, "lid ink stroke is not under its fill");
    assert!(
        (w - rim_points(lid::LID_INK, R)).abs() < 1e-4,
        "rim width {w}"
    );
    assert!(exact(c, INK), "lid ink is not the shader INK: {c:?}");
}

fn inside(poly: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut hit = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > y) != (b[1] > y) {
            let t = (y - a[1]) / (b[1] - a[1]);
            if x < a[0] + t * (b[0] - a[0]) {
                hit = !hit;
            }
        }
    }
    hit
}

#[test]
fn calm_and_dazed_snake_draw_the_exact_lid_in_shader_order() {
    let calm = draw(Motion::REST);
    let (lid_idx, loop_pts) = lid_fill(&calm);
    assert_eq!(loop_pts.len(), 64, "traced outline point count");
    lid_stroke(&calm, lid_idx);
    let (disc, pupil, glint) = (
        fills_of(&calm, (0.98, 0.97, 0.93))[0].0,
        fills_of(&calm, INK)[0].0,
        fills_of(&calm, (1.0, 1.0, 1.0))[0].0,
    );
    assert!(
        disc < pupil && pupil < glint && glint < lid_idx,
        "lid order"
    );

    let at = |p: [f32; 2]| [AT.x + p[0] * R, AT.y + p[1] * R];
    for local in [[-1.30, -0.43], [-1.50, -0.45], [-1.35, -0.45]] {
        assert!(lid::lid_sdf(local) < 0.0, "control {local:?} not inside");
        let w = at(local);
        assert!(inside(&loop_pts, w[0], w[1]), "inside {local:?} missing");
    }
    // Skull clip, line clip, ellipse clip: all are inside lid or outside skull/line.
    for local in [[-1.06, -0.54], [-1.28, -0.36], [-0.90, -0.45]] {
        assert!(lid::lid_sdf(local) > 0.0, "control {local:?} not outside");
        let w = at(local);
        assert!(!inside(&loop_pts, w[0], w[1]), "outside {local:?} drawn");
    }
    for &p in &loop_pts {
        let local = [(p[0] - AT.x) / R, (p[1] - AT.y) / R];
        assert!(
            lid::lid_sdf(local).abs() < 1e-4,
            "point {local:?} off formula"
        );
    }
    let (x0, y0, x1, y1) = bbox(&loop_pts);
    assert!(
        (0.64 * R..0.67 * R).contains(&(x1 - x0)) && (0.17 * R..0.20 * R).contains(&(y1 - y0)),
        "lid bounds {x0},{y0}..{x1},{y1}"
    );
    let dazed = draw(Motion {
        daze: 0.3,
        ..Motion::REST
    });
    let (dazed_lid, dazed_loop) = lid_fill(&dazed);
    assert_eq!(loop_pts, dazed_loop, "daze moved the lid");
    let ink: Vec<usize> = fills_of(&dazed, INK).into_iter().map(|(i, _)| i).collect();
    assert_eq!(ink.len(), 2, "dazed ring and dot ink fills");
    assert!(ink.iter().all(|&i| i < dazed_lid), "lid under daze ink");
    lid_stroke(&dazed, dazed_lid);
}

#[test]
fn lid_follows_mirror_duck_squash_and_turn_and_skips_other_brushes() {
    let (_, right) = lid_fill(&draw(Motion::REST));
    let mut flipped = rune::Shape::new();
    draw_unit_pose(
        &mut flipped,
        BrushId(SNAKE),
        Pose::Rest,
        AT,
        std::f32::consts::PI,
        26.0,
        SKIN,
        Step::Left,
        Motion::REST,
    );
    let (_, flipped) = lid_fill(&flipped);
    for (a, b) in right.iter().zip(flipped) {
        assert!(
            (a[0] + b[0] - 2.0 * AT.x).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3,
            "mirror mismatch {a:?} vs {b:?}"
        );
    }
    let motion = Motion {
        duck: 0.4,
        squash_a: 0.2,
        lean: 0.3,
        ..Motion::REST
    };
    let (_, moved) = lid_fill(&draw(motion));
    let f = Frame::new(AT, 0.0, 26.0)
        .duck(motion.duck)
        .hit_squash(motion.squash_a)
        .turn(motion.unit_turn());
    for (p, &q) in lid::lid_outline().iter().zip(&moved) {
        let want = f.at(p[0], p[1]);
        assert!(
            (want[0] - q[0]).abs() < 1e-3 && (want[1] - q[1]).abs() < 1e-3,
            "frame {want:?} vs {q:?}"
        );
    }
    for brush in [0u32, 2, 16, 45] {
        let sh = draw_moved(brush, AT, 26.0, Step::Left, Motion::REST);
        assert!(fills_of(&sh, LID_FILL).is_empty(), "brush {brush} drew lid");
    }
}

#[test]
fn lid_constants_and_skin_tint_are_the_shader_formula() {
    assert_eq!(lid::SNAKE_DARK, 0.55);
    assert!((lid::LID_INK - 0.5 * 0.17 * 0.65 / (0.551 * 2.3)).abs() < 1e-6);
    assert!((lid::HEAD_INK - 0.17 * 0.65 / (0.551 * 2.3)).abs() < 1e-6);
    let mut sh = rune::Shape::new();
    draw_unit_pose(
        &mut sh,
        BrushId(SNAKE),
        Pose::Rest,
        AT,
        0.0,
        26.0,
        (0.8, 0.4, 0.2),
        Step::Left,
        Motion::REST,
    );
    assert_eq!(fills_of(&sh, (0.8 * 0.55, 0.4 * 0.55, 0.2 * 0.55)).len(), 1);
}
