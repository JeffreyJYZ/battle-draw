//! The Giant's animated face: its darting pupil and the maw it eats with.
//!
//! `giantBean` (`c3e6031.pretty.js:22213`) draws one big eye whose pupil flicks about, and,
//! while eating, a gaping mouth ringed with teeth. The geometry file holds the eye and pupil at
//! their rest look `(0.1, 0.03)` (`tools/geom/eyes.ts`), so this module moves them from there:
//!
//! - `eyeDart(seed)` holds, then flicks, `EYE_DART_RATE` (0.9) times a second over the first
//!   `EYE_DART_SNAP` (0.07) of each beat, ranging `EYE_DART_X`/`EYE_DART_Y` (0.22/0.16) across and
//!   up (`:2299-2306`); the beat wanders and each Giant is seeded by `more.y`.
//! - Eating, the look slides to `(0.12, 0.15)` and the pupil shrinks to half (`:2427-2428`), and
//!   the maw is `sdEllipse(f - (0.18, 0.5 + 0.12*gape), (0.3 + 0.04*gape, 0.09 + 0.22*gape))`
//!   (`:2435-2443`). The port opens it with the published `eating`; the bundle's chomp, a four-
//!   times oscillation inside the meal, reads the raw `eat` fraction the snapshot's smoothstepped
//!   `eating` no longer carries.

use super::frame::Frame;
use super::motion::{Motion, Part};
use rune::shape::{FillRule, Path};

/// The Giant's catalogue index (`src/data.rs` order).
pub const BRUSH_GIANT: u32 = 19;
/// `GIANT_HEAD`: the face is drawn at this scale over the body (`:22213`).
pub const GIANT_HEAD: f32 = 1.25;
/// `EYE_DART_RATE`: darts a second, give or take (`:22213`).
pub const EYE_DART_RATE: f32 = 0.9;
/// `EYE_DART_SNAP`: each flick takes this much of the beat (`:22213`).
pub const EYE_DART_SNAP: f32 = 0.07;
/// `EYE_DART_X`: how far the pupil ranges across (`:22213`).
pub const EYE_DART_X: f32 = 0.22;
/// `EYE_DART_Y`: how far it ranges up and down (`:22213`).
pub const EYE_DART_Y: f32 = 0.16;
/// The look the geometry file's pupil was drawn at, `(0.1, 0.03)` (`tools/geom/eyes.ts`).
pub const REST_LOOK: (f32, f32) = (0.1, 0.03);
/// Where the look slides while eating, `(0.12, 0.15)` (`:2427`).
pub const EAT_LOOK: (f32, f32) = (0.12, 0.15);
/// The pupil's centre as drawn, in body radii (`tools/geom/eyes.ts`).
pub const PUPIL_AT: [f32; 2] = [0.2, -2.4075];
/// The pupil's share of its width left while eating: `mix(0.15, 0.075, eating)` (`:2428`).
pub const EAT_PUPIL: f32 = 0.5;
/// The maw's colour, `vec3(0.24, 0.08, 0.09)` (`:2441`).
pub const MAW: (f32, f32, f32) = (0.24, 0.08, 0.09);
/// The teeth's colour, the palette's `IVORY` (`:22213`).
pub const TEETH: (f32, f32, f32) = (0.984, 0.98, 0.965);
/// Teeth round the maw's rim, the shader's angular stripes at `2.2` a radian (`:2443`).
const TEETH_N: usize = 10;

fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// The shader's hash, `fract(sin(v) * 43758.5)` (`:2303-2304`).
fn hash(v: f32) -> f32 {
    fract(v.sin() * 43758.5)
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where the eye is looking, an offset from straight ahead: `eyeDart` (`:2299-2306`).
pub fn eye_dart(seed: f32, time: f32) -> (f32, f32) {
    let t = time * EYE_DART_RATE + 0.45 * (time * 0.37 + seed * 6.0).sin() + seed * 10.0;
    let k = t.floor();
    let mv = smoothstep(0.0, EYE_DART_SNAP, fract(t));
    let from = (
        hash((k - 1.0) * 12.9898 + seed * 78.2),
        hash((k - 1.0) * 39.346 + seed * 11.1),
    );
    let to = (
        hash(k * 12.9898 + seed * 78.2),
        hash(k * 39.346 + seed * 11.1),
    );
    let mix = |a: f32, b: f32| a + (b - a) * mv - 0.5;
    (
        mix(from.0, to.0) * EYE_DART_X,
        mix(from.1, to.1) * EYE_DART_Y,
    )
}

/// The look the shader draws the pupil at: the base `(0.1, 0.03)` plus the dart, slid to the
/// eating look (`:2427`).
pub fn look(m: &Motion) -> (f32, f32) {
    let (dx, dy) = eye_dart(m.dart_seed, m.time);
    let x = REST_LOOK.0 + dx + (EAT_LOOK.0 - REST_LOOK.0 - dx) * m.eating;
    let y = REST_LOOK.1 + dy + (EAT_LOOK.1 - REST_LOOK.1 - dy) * m.eating;
    (x, y)
}

/// The pupil's transform: shift by the look from where it was drawn, and close in while eating.
pub fn pupil_part(m: &Motion) -> Part {
    let (lx, ly) = look(m);
    Part {
        shift: (
            (REST_LOOK.0 - lx) * GIANT_HEAD,
            (REST_LOOK.1 - ly) * GIANT_HEAD,
        ),
        turn: None,
        scale: (m.eating > 0.0).then_some((PUPIL_AT, 1.0 - EAT_PUPIL * m.eating)),
    }
}

/// `n` points round an axis-aligned ellipse, laid into the field's frame.
fn ellipse(f: &Frame, c: (f32, f32), r: (f32, f32), n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            f.at(c.0 + r.0 * a.cos(), c.1 + r.1 * a.sin())
        })
        .collect()
}

fn fill(sh: &mut rune::Shape, pts: &[[f32; 2]], c: (f32, f32, f32)) {
    let path = Path::new().polygon(pts.to_vec());
    *sh = std::mem::take(sh).fill_path_with(
        &path,
        FillRule::NonZero,
        rune::Color {
            r: c.0,
            g: c.1,
            b: c.2,
            a: 1.0,
        },
    );
}

/// The eating face: the maw, ringed with teeth, drawn over the layers while a Giant eats.
pub(crate) fn maw(sh: &mut rune::Shape, f: &Frame, m: &Motion) {
    if m.eating <= 0.0 {
        return;
    }
    let gape = m.eating;
    let hc = (0.3 + 0.32 * m.eating, -2.22 - 0.23 * m.eating);
    let c = (
        hc.0 + 0.18 * GIANT_HEAD,
        hc.1 + (0.5 + 0.12 * gape) * GIANT_HEAD,
    );
    let r = (
        (0.3 + 0.04 * gape) * GIANT_HEAD,
        (0.09 + 0.22 * gape) * GIANT_HEAD,
    );
    fill(sh, &ellipse(f, c, r, 20), MAW);
    // The teeth: a wedge at every stripe of the rim, pointing in.
    for k in 0..TEETH_N {
        let a = std::f32::consts::TAU * (k as f32 + 0.5) / TEETH_N as f32;
        let (sn, cs) = a.sin_cos();
        let base = (c.0 + r.0 * cs, c.1 + r.1 * sn);
        let tip = (c.0 + r.0 * 0.7 * cs, c.1 + r.1 * 0.7 * sn);
        let (tx, ty) = (-sn * 0.035, cs * 0.035);
        fill(
            sh,
            &[
                f.at(base.0 + tx, base.1 + ty),
                f.at(base.0 - tx, base.1 - ty),
                f.at(tip.0, tip.1),
            ],
            TEETH,
        );
    }
}
