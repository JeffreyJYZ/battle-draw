//! The Giant's eating face: the maw it bites with, and the chomp that shapes it.
//!
//! `giantBean` (`c3e6031.pretty.js:22213`) draws, while eating, a gaping mouth ringed with
//! teeth and a chomp that bites it down four times through the meal:
//!
//! - `eat` is the raw meal fraction and `eating = smoothstep(0, 0.2, eat)` its opening ramp,
//!   so the maw is `sdEllipse(f - (0.18, 0.5 + 0.12*gape), (0.3 + 0.04*gape, 0.09 + 0.22*gape))`
//!   (`:2435-2443`) with `gape = eating * (1 - 0.45 * chomp)` and
//!   `chomp = abs(sin((eat - 0.2) * PI * 4 / 0.8))`. The port feeds the chomp the raw fraction
//!   the snapshot carries beside the smoothstepped `eating`, so it keeps biting after the ramp.
//! - The face slides forward and up the body on the same fraction, `mix((0.3, -2.22), (0.62,
//!   -2.45), eating)` (`:2430`), and the eye disc grows with it (`super::giant_eye`).

use super::frame::Frame;
use super::motion::Motion;
use rune::shape::{FillRule, Path};

/// The Giant's catalogue index (`src/data.rs` order).
pub const BRUSH_GIANT: u32 = 19;
/// `GIANT_HEAD`: the face is drawn at this scale over the body (`:22213`).
pub const GIANT_HEAD: f32 = 1.25;
/// The maw's colour, `vec3(0.24, 0.08, 0.09)` (`:2441`).
pub const MAW: (f32, f32, f32) = (0.24, 0.08, 0.09);
/// The teeth's colour, the palette's `IVORY` (`:22213`).
pub const TEETH: (f32, f32, f32) = (0.984, 0.98, 0.965);
/// Teeth round the maw's rim, the shader's angular stripes at `2.2` a radian (`:2443`).
const TEETH_N: usize = 10;

/// The chomp, `abs(sin((eat - 0.2) * PI * 4 / 0.8))` once `eat > 0.2` (`:22213`): four bites
/// over the meal's last 0.8, read from the raw fraction, never its smoothstep.
fn chomp(m: &Motion) -> f32 {
    let eat = m.meal();
    if eat > 0.2 {
        ((eat - 0.2) * std::f32::consts::PI * 4.0 / 0.8).sin().abs()
    } else {
        0.0
    }
}

/// `gape = eating * (1 - 0.45 * chomp)` (`:22213`): the maw's opening, bitten down by the chomp.
fn gape(m: &Motion) -> f32 {
    m.eating * (1.0 - 0.45 * chomp(m))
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
    let gape = gape(m);
    // The face slides forward and up the body as it eats: `mix((0.3, -2.22), (0.62, -2.45),
    // eating)` (`:2430`), on the raw fraction so it keeps moving after the 0.2 ramp.
    let hc = (0.3 + 0.32 * m.meal(), -2.22 - 0.23 * m.meal());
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
