//! The Giant's hoist and throw arm: the pose `giantBean` drives from `v_more.z`.
//!
//! `more.z` is the bundle's `D(t, i)` (`c3e6031.pretty.js:21856-21868`): 0..1 hoisting,
//! 1..2 the throw's follow-through, 2..3 the hurl/eating grip, 3..4 stomping. `giantBean`
//! (`:22213`) reads it as `lift` and, while `lift > 0`, draws the back arm from its shoulder to a
//! hand that travels:
//!
//! - 0..1: `mix(vec2(0.2, -1.4), up, smoothstep(0.0, 0.7, lift))`, `up = vec2(0.12, -3.08)`:
//!   the fist rises from the chest to overhead;
//! - 1..1.35: `mix(up, vec2(1.35, -1.75), smoothstep(1.0, 1.35, lift))`: over the top and
//!   forward in the throw;
//! - 1.35..2: `mix(vec2(1.35, -1.75), vec2(0.4, -1.2), smoothstep(1.35, 2.0, lift))`: the
//!   follow-through settles in front;
//! - 2..3: the hurl's grip, `mix(vec2(0.6, -1.2), GIANT_GRIP - vec2(spread, 0.0), eating)`, the
//!   fists closing on the meal as it shrinks;
//! - 3..4: stomping, which is not the arms: the shader zeroes `lift` there.
//!
//! The arm itself is `ogreArm(acc, g, vec2(-0.25, -1.6), hand, 0.3, 0.26, ...)`: a taper from the
//! shoulder to the fist, swelling into a round hand. This port draws it as the same outline.

use super::frame::Frame;
use super::motion::Motion;
use rune::shape::{FillRule, Path};

/// The hoisting arm's shoulder, in body radii from the feet (`:22213`).
pub const SHOULDER: [f32; 2] = [-0.25, -1.6];
/// The fist overhead at the hoist's top, `up` (`:22213`).
pub const UP: [f32; 2] = [0.12, -3.08];
/// Where the two fists clutch the meal, `GIANT_GRIP` (`:22213`).
pub const GIANT_GRIP: [f32; 2] = [0.95, -1.5];
/// How far apart the fists start, `GIANT_GRIP_SPREAD` (`:22213`).
pub const GIANT_GRIP_SPREAD: f32 = 0.48;
/// How close they close as the meal is chewed down, `GIANT_GRIP_SHRINK` (`:22213`).
pub const GIANT_GRIP_SHRINK: f32 = 0.35;
/// The arm's thickness at the shoulder and at the fist (`:22213`, `ogreArm(.., 0.3, 0.26, ..)`).
pub const ARM_THICK: f32 = 0.3;
pub const FIST: f32 = 0.26;

/// The shader's `smoothstep`, with the edges in the order GLSL is given them.
pub(super) fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn mix(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The fist's position at `lift`, or `None` where the shader draws no hoisting arm: at rest
/// (`lift <= 0`) and through the stomp (`more.z >= 3`, where `lift` is zeroed).
pub fn hand(lift: f32) -> Option<[f32; 2]> {
    if lift <= 0.0 || lift >= 3.0 {
        return None;
    }
    if lift <= 1.0 {
        return Some(mix([0.2, -1.4], UP, smoothstep(0.0, 0.7, lift)));
    }
    if lift < 1.35 {
        return Some(mix(UP, [1.35, -1.75], smoothstep(1.0, 1.35, lift)));
    }
    if lift < 2.0 {
        return Some(mix([1.35, -1.75], [0.4, -1.2], smoothstep(1.35, 2.0, lift)));
    }
    // The hurl: `eat = lift - 2`, its opening ramp and chomp, and the fists closing.
    let eat = lift - 2.0;
    let eating = smoothstep(0.0, 0.2, eat);
    let chomp = if eat > 0.2 {
        ((eat - 0.2) * std::f32::consts::PI * 4.0 / 0.8).sin().abs()
    } else {
        0.0
    };
    let close = ((eat - 0.2) / 0.8).clamp(0.0, 1.0);
    let spread = GIANT_GRIP_SPREAD * (1.0 + (GIANT_GRIP_SHRINK - 1.0) * close);
    Some(mix(
        [0.6, -1.2],
        [GIANT_GRIP[0] - (spread - 0.05 * chomp), GIANT_GRIP[1]],
        eating,
    ))
}

/// Points round each cap of a taper, and the points one whole taper emits (two caps).
pub(super) const TAPER_CAP: usize = 8;
pub(super) const TAPER_PTS: usize = 2 * (TAPER_CAP + 1);

/// A capsule from `a` (radius `ra`) to `b` (radius `rb`), as a polygon: the shader's `sdTaper`.
pub(super) fn taper(out: &mut Vec<[f32; 2]>, a: [f32; 2], b: [f32; 2], ra: f32, rb: f32) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let n = d[0].hypot(d[1]).max(1e-4);
    let u = [d[0] / n, d[1] / n];
    let v = [-u[1], u[0]];
    for k in 0..=TAPER_CAP {
        let t = std::f32::consts::PI * k as f32 / TAPER_CAP as f32;
        let (s, c) = t.sin_cos();
        out.push([
            b[0] + (v[0] * c + u[0] * s) * rb,
            b[1] + (v[1] * c + u[1] * s) * rb,
        ]);
    }
    for k in 0..=TAPER_CAP {
        let t = std::f32::consts::PI * k as f32 / TAPER_CAP as f32;
        let (s, c) = t.sin_cos();
        out.push([
            a[0] + (-v[0] * c - u[0] * s) * ra,
            a[1] + (-v[1] * c - u[1] * s) * ra,
        ]);
    }
}

/// A circle as a polygon, the shader's `sdCircle` cap.
pub(super) fn circle(out: &mut Vec<[f32; 2]>, c: [f32; 2], r: f32) {
    const N: usize = 14;
    for i in 0..N {
        let a = i as f32 / N as f32 * std::f32::consts::TAU;
        let (s, co) = a.sin_cos();
        out.push([c[0] + co * r, c[1] + s * r]);
    }
}

/// The hoisting arm, drawn in `skin` over the Giant's body: the taper from the shoulder to the
/// fist, swelling into the hand, while `m.lift` is in the hoist, throw or hurl.
pub(crate) fn arm(shape: &mut rune::Shape, f: &Frame, m: &Motion, skin: (f32, f32, f32)) {
    let Some(h) = hand(m.lift) else {
        return;
    };
    let mut pts = Vec::with_capacity(32);
    taper(&mut pts, SHOULDER, h, ARM_THICK, FIST * 0.9);
    circle(&mut pts, h, FIST);
    let pts: Vec<[f32; 2]> = pts.iter().map(|&p| f.at(p[0], p[1])).collect();
    let path = Path::new().polygon(pts);
    *shape = std::mem::take(shape).fill_path_with(
        &path,
        FillRule::NonZero,
        rune::Color {
            r: skin.0,
            g: skin.1,
            b: skin.2,
            a: 1.0,
        },
    );
}
