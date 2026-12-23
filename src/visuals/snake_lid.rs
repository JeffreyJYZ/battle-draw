//! The Snake's heavy lid: `c3e6031.pretty.js:22213`, the `v_shape == 41` head branch.
//!
//! In the shader's head frame (`pu = hq` while calm), `e = pu - SNAKE_EYE_AT`:
//!
//! ```glsl
//! float lid = max(sdEllipse(e - vec2(0.0, -0.22), vec2(0.34, 0.15)), e.y + 0.2 - 0.12 * e.x);
//! inked(hd, max(lid, upper), base * SNAKE_DARK, inkW * 0.5, aq);
//! ```
//!
//! `upper` is `max(snakeSkull(pu), min(pu.x - SNAKE_HINGE.x, pu.y - SNAKE_HINGE.y))`
//! (`:22213`): the intersection of the skull with the top-jaw side of the hinge. The port
//! draws the extracted Snake head in the shader's `hq` units shifted by `SNAKE_HEAD_AT`
//! (`snake_eye.rs`), so `pu = layer - SNAKE_HEAD_AT` and `e = layer - EYE_AT`. The lid is
//! drawn after the eye disc and pupil/glint (or daze ring/dot) and before `moodMarks`.

use super::frame::{Frame, MIN_INK_PX};
use super::shade::{INK, rim_points};
use super::snake_eye::{EYE_AT, SNAKE_HEAD_AT};
use rune::Color;
use rune::shape::{FillRule, LineCap, Path};
use std::sync::OnceLock;

/// `const vec2 SNAKE_HINGE = vec2(-0.22, 0.08);` (`:22213`).
pub const SNAKE_HINGE: [f32; 2] = [-0.22, 0.08];
/// `const float SNAKE_DARK = 0.55;` (`:22213`): the lid's fill is `base * SNAKE_DARK`.
pub const SNAKE_DARK: f32 = 0.55;
/// `const float SNAKE_INK = 0.65;` (`:22213`).
pub const SNAKE_INK: f32 = 0.65;
/// `const float SNAKE_SLIM = 0.551;` (`:22213`).
pub const SNAKE_SLIM: f32 = 0.551;
/// `const float SNAKE_HEAD_SCALE = 2.3;` (`:22213`).
pub const SNAKE_HEAD_SCALE: f32 = 2.3;
/// The shader's `inkW` coefficient before its `u_inkRadius` (the `0.17 * SNAKE_INK /
/// (SNAKE_SLIM * SNAKE_HEAD_SCALE)` factor), in the port's body-radius ink units.
pub const HEAD_INK: f32 = 0.17 * SNAKE_INK / (SNAKE_SLIM * SNAKE_HEAD_SCALE);
/// The lid's ink weight, `inkW * 0.5` (`:22213`).
pub const LID_INK: f32 = 0.5 * HEAD_INK;
/// The lid ellipse's centre offset from `EYE_AT`, `(0.0, -0.22)` (`:22213`).
pub const LID_AT: [f32; 2] = [0.0, -0.22];
/// The lid ellipse's radii, `(0.34, 0.15)` (`:22213`).
pub const LID_R: [f32; 2] = [0.34, 0.15];

/// The port's drawn Eye centre: `SNAKE_EYE_AT + SNAKE_HEAD_AT` (`snake_eye.rs`).
const EYE: [f32; 2] = EYE_AT;

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - 0.25 * k * h * h
}

fn sd_ellipse(p: [f32; 2], r: [f32; 2]) -> f32 {
    let k0 = ((p[0] / r[0]).powi(2) + (p[1] / r[1]).powi(2)).sqrt();
    let k1 = ((p[0] / (r[0] * r[0])).powi(2) + (p[1] / (r[1] * r[1])).powi(2)).sqrt();
    if k1 < 1e-9 {
        -r[0].min(r[1])
    } else {
        k0 * (k0 - 1.0) / k1
    }
}

/// The head-local `pu` point for a drawn layer point while calm/rest (`pu = hq`).
fn head_point(p: [f32; 2]) -> [f32; 2] {
    [p[0] - SNAKE_HEAD_AT[0], p[1] - SNAKE_HEAD_AT[1]]
}

/// `snakeSkull(pu)` (`:22213`): the smin'd two-ellipse head skull in head-local units.
pub fn snake_skull(pu: [f32; 2]) -> f32 {
    let a = sd_ellipse([pu[0] - (-0.08), pu[1]], [0.8, 0.56]);
    let b = sd_ellipse([pu[0] - 0.52, pu[1] - 0.07], [0.6, 0.4]);
    smin(a, b, 0.22)
}

/// The shader's `max(lid, upper)` in drawn layer coordinates (`:22213`).
pub fn lid_sdf(p: [f32; 2]) -> f32 {
    let e = [p[0] - EYE[0], p[1] - EYE[1]];
    let ellipse = sd_ellipse([e[0] - LID_AT[0], e[1] - LID_AT[1]], LID_R);
    let line = e[1] + 0.2 - 0.12 * e[0];
    let lid = ellipse.max(line);
    let pu = head_point(p);
    let hinge = (pu[0] - SNAKE_HINGE[0]).min(pu[1] - SNAKE_HINGE[1]);
    let upper = snake_skull(pu).max(hinge);
    lid.max(upper)
}

/// A point well inside the lid, for radial contour tracing.
const TRACE_C: [f32; 2] = [-1.33, -0.44];
/// Polygon segments in the traced lid contour.
const TRACE_N: usize = 64;

/// The lid's closed outline in drawn layer coordinates, traced once from [`lid_sdf`].
pub(crate) fn lid_outline() -> &'static [[f32; 2]] {
    static LID: OnceLock<Vec<[f32; 2]>> = OnceLock::new();
    LID.get_or_init(|| {
        (0..TRACE_N)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / TRACE_N as f32;
                let dir = [a.cos(), a.sin()];
                let (mut lo, mut hi) = (0.0f32, 0.6f32);
                for _ in 0..28 {
                    let mid = 0.5 * (lo + hi);
                    if lid_sdf([TRACE_C[0] + dir[0] * mid, TRACE_C[1] + dir[1] * mid]) < 0.0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let r = 0.5 * (lo + hi);
                [TRACE_C[0] + dir[0] * r, TRACE_C[1] + dir[1] * r]
            })
            .collect()
    })
}

fn colour(c: (f32, f32, f32), a: f32) -> Color {
    Color {
        r: c.0,
        g: c.1,
        b: c.2,
        a,
    }
}

/// Draw the heavy lid over the eye (`:22213`) in the port's outside-rim convention: INK
/// stroke under a `base * SNAKE_DARK` fill, clipped to `upper` (skull and hinge plane).
pub fn draw(shape: &mut rune::Shape, f: &Frame, base: (f32, f32, f32)) {
    let pts: Vec<[f32; 2]> = lid_outline().iter().map(|p| f.at(p[0], p[1])).collect();
    let path = Path::new().polygon(pts);
    let rim = rim_points(LID_INK, f.body_radius());
    if rim >= MIN_INK_PX {
        *shape = std::mem::take(shape).stroke_path(&path, rim, LineCap::Round, colour(INK, 1.0));
    }
    *shape = std::mem::take(shape).fill_path_with(
        &path,
        FillRule::EvenOdd,
        colour(
            (
                base.0 * SNAKE_DARK,
                base.1 * SNAKE_DARK,
                base.2 * SNAKE_DARK,
            ),
            1.0,
        ),
    );
}
