//! The three dizzy stars `moodMarks` circles above a dazed head (`c3e6031.pretty.js:22213`).
//!
//! `for (k = 0; k < 3; k++) { a = u_time * 4.0 + k * 2.094; star = sdStar5(q -
//! vec2(cos(a) * 0.8, -2.74 + sin(a) * 0.25), 0.26, 0.45); inked(acc, star,
//! vec3(1.0, 0.82, 0.25), 0.06, aa); }` The star glyph itself does not turn: only its
//! orbit angle moves.

use super::frame::{Frame, MIN_INK_PX};
use super::motion::Motion;
use super::shade::{INK, rim_points};
use rune::Color;
use rune::shape::{LineCap, Path};
use std::sync::OnceLock;

/// A star's colour, `vec3(1.0, 0.82, 0.25)` (`:22213`).
pub const STAR_COLOR: (f32, f32, f32) = (1.0, 0.82, 0.25);
/// The star's ink width, `0.06` body radii (`:22213`).
pub const STAR_INK: f32 = 0.06;
/// Its outer radius, `0.26` (`:22213`).
pub const STAR_R: f32 = 0.26;
/// Its inner radius as a share of the outer, `0.45` (`:22213`).
pub const STAR_INNER: f32 = 0.45;
/// How fast the three stars circle, `u_time * 4.0` radians (`:22213`).
pub const STAR_RATE: f32 = 4.0;
/// The angle between them, `2.094` radians, a third of a turn (`:22213`).
pub const STAR_SPREAD: f32 = 2.094;
/// The orbit's across radius and its up radius, `vec2(0.8, 0.25)` (`:22213`).
pub const STAR_ORBIT: [f32; 2] = [0.8, 0.25];
/// The orbit's centre height, `-2.74` body radii (`:22213`).
pub const STAR_Y: f32 = -2.74;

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
    let path = Path::new().polygon(pts);
    *shape = std::mem::take(shape).fill_path_with(&path, rune::shape::FillRule::EvenOdd, colour(c));
}

/// A five-pointed star of radius `r` (inner radius `r * rf`), the shader's `sdStar5`
/// (`:22213`): upside down, as y points down.
fn sd_star5(p: [f32; 2], r: f32, rf: f32) -> f32 {
    // The bundle's own digits, kept exact as written and narrowed once to f32.
    const K1: [f32; 2] = [0.809016994375_f64 as f32, -0.587785252292_f64 as f32];
    const K2: [f32; 2] = [-0.809016994375_f64 as f32, -0.587785252292_f64 as f32];
    let mut p = p;
    p[0] = p[0].abs();
    let d1 = (K1[0] * p[0] + K1[1] * p[1]).max(0.0);
    p[0] -= 2.0 * d1 * K1[0];
    p[1] -= 2.0 * d1 * K1[1];
    let d2 = (K2[0] * p[0] + K2[1] * p[1]).max(0.0);
    p[0] -= 2.0 * d2 * K2[0];
    p[1] -= 2.0 * d2 * K2[1];
    p[0] = p[0].abs();
    p[1] -= r;
    let ba = [rf * (-K1[1]), rf * K1[0] - 1.0];
    let h = ((p[0] * ba[0] + p[1] * ba[1]) / (ba[0] * ba[0] + ba[1] * ba[1])).clamp(0.0, r);
    let q = [p[0] - ba[0] * h, p[1] - ba[1] * h];
    let side = if p[1] * ba[0] - p[0] * ba[1] < 0.0 {
        -1.0
    } else {
        1.0
    };
    q[0].hypot(q[1]) * side
}

/// The star's outline, traced once by bisection along rays from its centre.
fn star_contour() -> &'static [[f32; 2]] {
    static STAR: OnceLock<Vec<[f32; 2]>> = OnceLock::new();
    STAR.get_or_init(|| {
        let n = 40;
        (0..n)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / n as f32;
                let dir = [a.cos(), a.sin()];
                let (mut lo, mut hi) = (0.0f32, 0.4f32);
                for _ in 0..24 {
                    let mid = 0.5 * (lo + hi);
                    if sd_star5([dir[0] * mid, dir[1] * mid], STAR_R, STAR_INNER) < 0.0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let r = 0.5 * (lo + hi);
                [dir[0] * r, dir[1] * r]
            })
            .collect()
    })
}

/// The three circling stars `moodMarks` draws above a dazed head (`:22213`), scaled by `scale`
/// in the drawn layer frame (1 for a bean or beast, [`super::SNAKE_MARK_SCALE`] for Snake).
pub fn stars_scaled(shape: &mut rune::Shape, f: &Frame, m: &Motion, at: [f32; 2], scale: f32) {
    let rim = rim_points(STAR_INK * scale, f.body_radius());
    for k in 0..3 {
        let a = m.time * STAR_RATE + k as f32 * STAR_SPREAD;
        let c = [
            at[0] + a.cos() * STAR_ORBIT[0] * scale,
            at[1] + STAR_Y * scale + a.sin() * STAR_ORBIT[1] * scale,
        ];
        let pts: Vec<[f32; 2]> = star_contour()
            .iter()
            .map(|p| f.at(c[0] + p[0] * scale, c[1] + p[1] * scale))
            .collect();
        if rim >= MIN_INK_PX {
            *shape = std::mem::take(shape).stroke_path(
                &Path::new().polygon(pts.clone()),
                rim,
                LineCap::Round,
                colour(INK),
            );
        }
        fill(shape, pts, STAR_COLOR);
    }
}

/// The three circling stars `moodMarks` draws above a dazed head (`:22213`).
pub fn stars(shape: &mut rune::Shape, f: &Frame, m: &Motion, at: [f32; 2]) {
    stars_scaled(shape, f, m, at, 1.0);
}
