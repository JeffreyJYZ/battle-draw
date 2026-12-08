//! One of a Dragon's wings: the shader's `dragonWing` (`c3e6031.pretty.js:22213`).
//!
//! The wing is drawn in its own frame, from the shoulder at 0: a membrane fanned from the wrist
//! to three finger tips and a root, its trailing edge scalloped between them (`max(membrane,
//! -circle)`), the arm and finger bones over it and a claw at the wrist. `open` spreads every
//! point from the folded shape to the wide one; the caller's `beat` turns the whole frame about
//! the shoulder, so a downstroke sweeps it down and back.

use super::{Colour, DRAGON_SHOULDER, Leap, fill, turn_sc};
use crate::visuals::frame::Frame;
use crate::visuals::giant_hoist::{TAPER_PTS, mix, taper};

/// The palette's `IVORY` (`:22213`), the claw.
const IVORY: Colour = (0.984, 0.98, 0.965);

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn mul(a: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] * k, a[1] * k]
}

fn unit(a: [f32; 2]) -> [f32; 2] {
    mul(a, 1.0 / a[0].hypot(a[1]).max(1e-6))
}

/// The edge `a..b` with the disc at `c`, radius `r`, bitten into the membrane: the shader's
/// `max(membrane, -circle)` (`:22213`) leaves the arc on the membrane's side, so `inward` picks
/// which way the arc bulges.
fn bite(out: &mut Vec<[f32; 2]>, a: [f32; 2], b: [f32; 2], c: [f32; 2], r: f32, inward: [f32; 2]) {
    let d = sub(b, a);
    let len = d[0].hypot(d[1]).max(1e-4);
    let dir = mul(d, 1.0 / len);
    let rel = sub(c, a);
    let along = rel[0] * dir[0] + rel[1] * dir[1];
    let off = rel[0] * dir[1] - rel[1] * dir[0];
    let half = (r * r - off * off).max(0.0).sqrt();
    let p0 = add(a, mul(dir, (along - half).max(0.0)));
    let p1 = add(a, mul(dir, (along + half).min(len)));
    out.push(p0);
    let a0 = (p0[1] - c[1]).atan2(p0[0] - c[0]);
    let a1 = (p1[1] - c[1]).atan2(p1[0] - c[0]);
    let mut delta = a1 - a0;
    while delta > std::f32::consts::PI {
        delta -= std::f32::consts::TAU;
    }
    while delta < -std::f32::consts::PI {
        delta += std::f32::consts::TAU;
    }
    let mid = a0 + 0.5 * delta;
    if mid.cos() * inward[0] + mid.sin() * inward[1] < 0.0 {
        delta -= delta.signum() * std::f32::consts::TAU;
    }
    const ARC: usize = 8;
    for k in 1..ARC {
        let a = a0 + delta * (k as f32 / ARC as f32);
        out.push([c[0] + a.cos() * r, c[1] + a.sin() * r]);
    }
    out.push(p1);
}

/// One wing in its own frame: the membrane's outline, the bones and the claw.
struct Wing {
    membrane: Vec<[f32; 2]>,
    bones: Vec<[f32; 2]>,
    claw: Vec<[f32; 2]>,
}

/// The wing at `open`: 0 folded along the back, 1 up and wide (`dragonWing`, `:22213`).
fn wing(open: f32) -> Wing {
    let wrist = mix([-0.55, -0.55], [-0.2, -1.55], open);
    let f1 = mix([-1.35, -0.25], [-1.5, -1.9], open);
    let f2 = mix([-1.2, 0.05], [-2.05, -1.2], open);
    let f3 = mix([-0.9, 0.2], [-1.85, -0.35], open);
    let root = [-0.75, 0.25];
    let mut membrane = Vec::with_capacity(56);
    membrane.push([0.0, 0.0]);
    membrane.push(wrist);
    membrane.push(f1);
    let c1 = add(
        mix(f1, f2, 0.5),
        mul(unit(sub(add(f1, f2), mul(wrist, 2.0))), 0.12),
    );
    bite(
        &mut membrane,
        f1,
        f2,
        c1,
        0.28 * open + 0.06,
        unit(sub(wrist, c1)),
    );
    membrane.push(f2);
    let c2 = add(
        mix(f2, f3, 0.5),
        mul(unit(sub(add(f2, f3), mul(wrist, 2.0))), 0.1),
    );
    bite(
        &mut membrane,
        f2,
        f3,
        c2,
        0.26 * open + 0.05,
        unit(sub(wrist, c2)),
    );
    membrane.push(f3);
    let c3 = add(mix(f3, root, 0.5), [0.0, -0.08]);
    bite(
        &mut membrane,
        f3,
        root,
        c3,
        0.22 * open + 0.05,
        unit(sub(wrist, c3)),
    );
    membrane.push(root);
    let mut bones = Vec::with_capacity(4 * TAPER_PTS);
    taper(&mut bones, [0.0, 0.0], wrist, 0.13, 0.09);
    taper(&mut bones, wrist, f1, 0.07, 0.025);
    taper(&mut bones, wrist, f2, 0.06, 0.02);
    taper(&mut bones, wrist, f3, 0.05, 0.02);
    let mut claw = Vec::with_capacity(TAPER_PTS);
    taper(&mut claw, wrist, add(wrist, [0.12, -0.16]), 0.06, 0.01);
    Wing {
        membrane,
        bones,
        claw,
    }
}

/// The wing drawn into the field: the membrane in the shader's skin, the bones and the claw.
/// `far` is the wing behind the body, drawn darker and turned a little further.
pub(super) fn draw(shape: &mut rune::Shape, f: &Frame, l: &Leap, body: Colour, far: bool) {
    let shoulder = if far {
        add(DRAGON_SHOULDER, [0.2, -0.05])
    } else {
        DRAGON_SHOULDER
    };
    let open = if far { l.spread * 0.95 } else { l.spread };
    let lag = if far { 0.1 } else { 0.05 };
    let beat = l.beat - lag * l.open * (1.0 - l.flap);
    let w = wing(open);
    // The shader lifts `g` before the wing's own turn about its shoulder, so the lift is added
    // here and the body's tail/head bend (which the wing is not part of) is not. One angle for
    // the whole wing: its sine and cosine are taken once, not per point.
    let (s, c) = (-beat).sin_cos();
    let at = |p: [f32; 2]| {
        let q = add(shoulder, turn_sc(p, s, c));
        f.at(q[0], q[1] + l.lift)
    };
    let skin = super::blend(body, (0.35, 0.08, 0.1), 0.45);
    let skin = if far {
        (skin.0 * 0.7, skin.1 * 0.7, skin.2 * 0.7)
    } else {
        skin
    };
    let bone = (body.0 * 0.75, body.1 * 0.75, body.2 * 0.75);
    let bone = if far {
        (bone.0 * 0.75, bone.1 * 0.75, bone.2 * 0.75)
    } else {
        bone
    };
    let membrane: Vec<[f32; 2]> = w.membrane.iter().map(|&p| at(p)).collect();
    super::rim(shape, &membrane, f);
    fill(shape, membrane, skin);
    for chunk in w.bones.chunks(TAPER_PTS) {
        fill(shape, chunk.iter().map(|&p| at(p)).collect(), bone);
    }
    fill(shape, w.claw.iter().map(|&p| at(p)).collect(), IVORY);
}
