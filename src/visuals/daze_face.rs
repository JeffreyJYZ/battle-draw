//! The dazed bean face: `beanFace`'s daze branches (`c3e6031.pretty.js:22213`).
//!
//! `daze` is `v_pose.z`, `clamp((stun - 0.15) / 0.35, 0, 1)` (`:26169`, `:26291`). Above
//! [`DAZE_AT`] the shader overrides a closed eye open (`closed = daze > 0.2 ? 0.0 : ...`),
//! spins a ring and a dot in each eye in place of the pupil, and draws the scared mouth
//! `sdEllipse(g - m, vec2(0.1, 0.13) * s)`. Everything here is filled ink or flat colour in
//! that paint order; the circling stars are [`super::daze_star`].

use super::frame::{Frame, Part};
use super::motion::Motion;
use super::shade::{INK, ink_weight};
use super::{BrushId, LayerDesc, Step, WalkDesc};
use rune::Color;
use rune::shape::{FillRule, Path};

/// The daze above which every branch switches on, `daze > 0.2` (`:22213`).
pub const DAZE_AT: f32 = 0.2;

/// The mouth's colour, `vec3(0.23, 0.12, 0.12)` (`:22213`).
pub const MOUTH_COLOR: (f32, f32, f32) = (0.23, 0.12, 0.12);

/// One drawn eye white, in body radii from the feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub centre: [f32; 2],
    pub white: [f32; 2],
}

fn colour(c: (f32, f32, f32)) -> Color {
    Color {
        r: c.0,
        g: c.1,
        b: c.2,
        a: 1.0,
    }
}

fn fill(shape: &mut rune::Shape, loops: &[Vec<[f32; 2]>], c: (f32, f32, f32)) {
    if loops.iter().any(|l| l.len() < 3) {
        return;
    }
    let mut path = Path::new();
    for l in loops {
        path = path.polygon(l.clone());
    }
    *shape = std::mem::take(shape).fill_path_with(&path, FillRule::EvenOdd, colour(c));
}

fn centre_half(pts: &[(f32, f32)]) -> Option<([f32; 2], [f32; 2])> {
    let (mut x0, mut x1) = (f32::MAX, f32::MIN);
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for &(x, y) in pts {
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let c = [0.5 * (x0 + x1), 0.5 * (y0 + y1)];
    Some((c, [0.5 * (x1 - x0), 0.5 * (y1 - y0)]))
}

fn placed(c: [f32; 2], h: [f32; 2], part: Part, shift: (f32, f32)) -> ([f32; 2], [f32; 2]) {
    let (mut c, mut h) = (c, h);
    if let Some((p, k)) = part.scale {
        c = [p[0] + (c[0] - p[0]) * k[0], p[1] + (c[1] - p[1]) * k[1]];
        h = [h[0] * k[0].abs(), h[1] * k[1].abs()];
    }
    c = [c[0] + shift.0, c[1] + shift.1];
    (c, h)
}

/// The `closed` a bean eye takes: `daze > 0.2 ? 0.0 : shut` (`beanFace`, `c3e6031.pretty.js:22213`),
/// limited to the tags `beanFace` draws.
pub fn closed(tag: &str, dazed: bool, shut: f32) -> f32 {
    if dazed && matches!(tag, "eye" | "rider.eye") {
        0.0
    } else {
        shut
    }
}

/// Every eye white the face draws, in the layer's own order, after the eye layer's
/// `beanFace` scale (`face_part`) is applied about its pivot.
pub fn eyes(
    brush: BrushId,
    layers: &[LayerDesc],
    m: &Motion,
    walk: &WalkDesc,
    step: Step,
) -> Vec<Eye> {
    let mut out = Vec::new();
    for layer in layers {
        if !matches!(layer.tag, "eye" | "rider.eye") {
            continue;
        }
        let part = super::layer_rules::part_of(brush, layer, m);
        let shift = super::walk::limb_shift(layer, walk, step, m);
        for l in layer.loops {
            let Some((c, h)) = centre_half(l.pts) else {
                continue;
            };
            let (c, h) = placed(c, h, part, shift);
            out.push(Eye {
                centre: c,
                white: h,
            });
        }
    }
    out
}

/// The `s` of the `beanFace` call, read back from the drawn eye spacing: the two eye
/// centres are `0.76 * s` apart (`c.x = ex +- 0.38 * s`, `:22213`). One eye reads 1.
fn face_scale(eyes: &[Eye]) -> f32 {
    if eyes.len() < 2 {
        return 1.0;
    }
    ((eyes[1].centre[0] - eyes[0].centre[0]).abs() / 0.76).max(1e-3)
}

/// Map a point of `beanFace`'s eye space back to body radii: `q = rot((g - c) * (1, rr / h), a)`
/// (`:22213`), inverted as `g = c + rot(q, -a) * (1, h / rr)`.
fn eye_space(eye: Eye, ratio: f32, angle: f32, q: [f32; 2]) -> [f32; 2] {
    let (s, c) = angle.sin_cos();
    let x = c * q[0] - s * q[1];
    let y = s * q[0] + c * q[1];
    [eye.centre[0] + x, eye.centre[1] + y * ratio]
}

fn ring(eye: Eye, ratio: f32, angle: f32, radius: f32, steps: usize) -> Vec<[f32; 2]> {
    (0..steps)
        .map(|i| {
            let t = std::f32::consts::TAU * i as f32 / steps as f32;
            eye_space(eye, ratio, angle, [radius * t.cos(), radius * t.sin()])
        })
        .collect()
}

/// The daze face: spinning eye rings and dots in place of the pupils, then the mouth.
pub fn face(shape: &mut rune::Shape, brush: BrushId, layers: &[LayerDesc], f: &Frame, m: &Motion) {
    let walk = super::walk_of(brush);
    let step = Step::of_phase(m.walk_phase);
    let eyes = eyes(brush, layers, m, &walk, step);
    if eyes.is_empty() {
        return;
    }
    let s = face_scale(&eyes);
    let inkw = ink_weight(f.body_radius());
    for (i, eye) in eyes.iter().enumerate() {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let angle = m.time * 6.0 + side;
        let rr = eye.white[0] + 0.09 * inkw;
        let h = (eye.white[1] + 0.09 * inkw).max(1e-3);
        let ratio = h / rr;
        let outer: Vec<[f32; 2]> = ring(*eye, ratio, angle, rr * 0.5 + 0.05 * s, 28)
            .into_iter()
            .map(|p| f.at(p[0], p[1]))
            .collect();
        let inner: Vec<[f32; 2]> = ring(*eye, ratio, angle, (rr * 0.5 - 0.05 * s).max(0.0), 28)
            .into_iter()
            .map(|p| f.at(p[0], p[1]))
            .collect();
        fill(shape, &[outer, inner], INK);
        let dot: Vec<[f32; 2]> = (0..16)
            .map(|k| {
                let t = std::f32::consts::TAU * k as f32 / 16.0;
                eye_space(
                    *eye,
                    ratio,
                    angle,
                    [rr * 0.2 + 0.07 * s * t.cos(), 0.07 * s * t.sin()],
                )
            })
            .map(|p| f.at(p[0], p[1]))
            .collect();
        fill(shape, &[dot], INK);
    }
    let mid = 0.5 * (eyes[0].centre[0] + eyes[eyes.len() - 1].centre[0]);
    let at = [mid + 0.05 * s, eyes[0].centre[1] + 0.55 * s];
    let mouth: Vec<[f32; 2]> = (0..20)
        .map(|k| {
            let t = std::f32::consts::TAU * k as f32 / 20.0;
            [at[0] + 0.1 * s * t.cos(), at[1] + 0.13 * s * t.sin()]
        })
        .map(|p| f.at(p[0], p[1]))
        .collect();
    fill(shape, &[mouth], MOUTH_COLOR);
}
