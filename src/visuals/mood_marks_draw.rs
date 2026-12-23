//! The `moodMarks` overlay itself: the sweat drop, the throbbing anger mark and the circling
//! stars.
//!
//! Every position, colour, threshold and rate is the shader's own (`c3e6031.pretty.js:22213`):
//! `moodMarks(acc, g, at, mood, daze, aa)`, where `at` is [`super::head_offset`] (zero for a bean).
//! A daze above 0.2 draws the stars *instead of* the sweat drop (the shader's `if/else`); the
//! anger mark is a separate `if`, so a dazed unit that is also angry draws both.

use super::super::frame::{Frame, MIN_INK_PX};
use super::super::motion::Motion;
use super::super::shade::{INK, rim_points};
use super::{
    ANGER_AT, ANGER_COLOR, ANGER_INNER, ANGER_OUTER, ANGER_RATE, ANGER_SWELL, ANGER_THICK, MARK_AT,
    MARK_INK, SWEAT_AT, SWEAT_COLOR, SWEAT_FALL, SWEAT_RATE,
};
use crate::types::BrushId;
use rune::Color;
use rune::shape::{FillRule, LineCap, Path};
use std::sync::OnceLock;

fn fract(x: f32) -> f32 {
    x - x.floor()
}

fn colour(c: (f32, f32, f32)) -> Color {
    Color {
        r: c.0,
        g: c.1,
        b: c.2,
        a: 1.0,
    }
}

fn fill(shape: &mut rune::Shape, pts: Vec<[f32; 2]>, c: (f32, f32, f32)) {
    if pts.len() < 3 {
        return;
    }
    // The compound path the layer paints use, so the marks sit in the same op stream.
    let path = Path::new().polygon(pts);
    *shape = std::mem::take(shape).fill_path_with(&path, FillRule::EvenOdd, colour(c));
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - 0.25 * k * h * h
}

/// The sweat drop's SDF: `smin(sdCircle(d - (0, 0.05), 0.14), sdEllipse(d - (0, -0.12),
/// vec2(0.05, 0.17)), 0.08)` (`:22213`).
fn drop_sdf(p: [f32; 2]) -> f32 {
    let circle = (p[0] * p[0] + (p[1] - 0.05) * (p[1] - 0.05)).sqrt() - 0.14;
    let q = [p[0], p[1] + 0.12];
    let k0 = ((q[0] / 0.05).powi(2) + (q[1] / 0.17).powi(2)).sqrt();
    let k1 = ((q[0] / 0.0025).powi(2) + (q[1] / 0.0289).powi(2)).sqrt();
    // The shader's cheap ellipse distance is 0/0 at its exact centre; the limit is -min(r).
    let ellipse = if k1 < 1e-6 {
        -0.05
    } else {
        k0 * (k0 - 1.0) / k1
    };
    smin(circle, ellipse, 0.08)
}

/// The drop's outline, traced once by bisection along rays from a point inside it.
fn drop_contour() -> &'static [[f32; 2]] {
    static DROP: OnceLock<Vec<[f32; 2]>> = OnceLock::new();
    DROP.get_or_init(|| {
        // Nudged off the ellipse's own centre so no ray evaluates the 0/0 point.
        let c = [0.013, -0.03];
        let n = 32;
        (0..n)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / n as f32;
                let dir = [a.cos(), a.sin()];
                let (mut lo, mut hi) = (0.0f32, 0.42f32);
                for _ in 0..24 {
                    let mid = 0.5 * (lo + hi);
                    if drop_sdf([c[0] + dir[0] * mid, c[1] + dir[1] * mid]) < 0.0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let r = 0.5 * (lo + hi);
                [c[0] + dir[0] * r, c[1] + dir[1] * r]
            })
            .collect()
    })
}

/// A capsule from `a` to `b`, `r` thick: two half-circles joined by their tangents.
fn capsule(a: [f32; 2], b: [f32; 2], r: f32, n: usize) -> Vec<[f32; 2]> {
    let th = (b[1] - a[1]).atan2(b[0] - a[0]);
    let mut out = Vec::with_capacity(2 * n + 2);
    for k in 0..=n {
        let t = th + std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / n as f32;
        out.push([a[0] + r * t.cos(), a[1] + r * t.sin()]);
    }
    for k in 0..=n {
        let t = th - std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / n as f32;
        out.push([b[0] + r * t.cos(), b[1] + r * t.sin()]);
    }
    out
}

/// The mood overlay, drawn after the body: the shader's `moodMarks` for a bean (`:22213`), at the
/// brush's own `at` head offset.
pub fn draw(shape: &mut rune::Shape, f: &Frame, m: &Motion, brush: BrushId) {
    // The weapon branch paints before `moodMarks`, and `staff.orb` is the Mage's last layer,
    // so its glow and flare go first. `more.w` (the orb's spell tint) has no producer here: 0.
    if brush.0 == super::super::mage_orb::BRUSH_MAGE {
        super::super::mage_orb::draw(shape, f, m, 0);
    }
    let at = super::head_offset(brush);
    // The Snake head branch calls `moodMarks` only inside `dazed > 0.2`, with mood `0.0`
    // (`:22213`), so it never draws the sweat drop or the anger mark and its stars take the
    // hq-frame scale.
    let snake = brush.0 == super::super::snake_eye::BRUSH_SNAKE;
    let mood = if snake { 0.0 } else { m.mood };
    if m.daze > super::super::daze_face::DAZE_AT {
        if snake {
            super::super::daze_star::stars_scaled(shape, f, m, at, super::SNAKE_MARK_SCALE);
        } else {
            super::super::daze_star::stars(shape, f, m, at);
        }
    } else if mood > MARK_AT {
        let y = SWEAT_AT[1] + fract(m.time * SWEAT_RATE) * SWEAT_FALL;
        let pts: Vec<[f32; 2]> = drop_contour()
            .iter()
            .map(|p| f.at(at[0] + SWEAT_AT[0] + p[0], at[1] + y + p[1]))
            .collect();
        let rim = rim_points(MARK_INK, f.body_radius());
        if rim >= MIN_INK_PX {
            *shape = std::mem::take(shape).stroke_path(
                &Path::new().polygon(pts.clone()),
                rim,
                LineCap::Round,
                colour(INK),
            );
        }
        fill(shape, pts, SWEAT_COLOR);
    }
    if mood < -MARK_AT {
        let s = 1.0 + ANGER_SWELL * (m.time * ANGER_RATE).sin();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                let a = [
                    at[0] + ANGER_AT[0] + sx * ANGER_INNER[0] * s,
                    at[1] + ANGER_AT[1] + sy * ANGER_INNER[1] * s,
                ];
                let b = [
                    at[0] + ANGER_AT[0] + sx * ANGER_OUTER[0] * s,
                    at[1] + ANGER_AT[1] + sy * ANGER_OUTER[1] * s,
                ];
                let pts: Vec<[f32; 2]> = capsule(a, b, ANGER_THICK, 8)
                    .into_iter()
                    .map(|p| f.at(p[0], p[1]))
                    .collect();
                fill(shape, pts, ANGER_COLOR);
            }
        }
    }
}
