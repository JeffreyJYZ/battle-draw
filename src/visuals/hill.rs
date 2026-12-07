//! The ant hill: the reference's `antHillBean` (`c3e6031.pretty.js:22213`), drawn as a mound that
//! grows with its colony and chars when it burns.
//!
//! The hill is a prop body, not a combatant: the sim publishes it on `Snapshot::hills` with its
//! position, radius, remaining life, team and fire state (`src/sim/snapshot.rs`, `SnapHill`). It has
//! no brush id, so it is drawn here rather than from the brush geometry file, the way a corpse's
//! headgear is drawn from the shader's own formulas (`src/battle/effects/headgear.rs`).
//!
//! Transcribed from the shader, in body radii from its feet, -y up:
//!
//! - the mound is `smin(foot, cone * 0.85, 0.3)` (`hill_mound.rs`), `hgt = 0.1 + 0.72 * s`, `s`
//!   the colony's size 0..1 (`more.x`, clamped);
//! - the hole in its top, `(0.3, 0.13) * (1 - 0.3 s)` at `(0, -hgt - 0.02 + 0.06 (1 - s))`, filled
//!   `mix(dirt, white, 0.1)` with a dark `(0.1, 0.07, 0.05)` eye inside it;
//! - a lighter cap on its crown, `(0.26, 0.08 + 0.05 s)` at `(-0.22, -hgt * 0.72 - 0.05)`;
//! - burning, `more.w > 0.5`, its dirt is `mix(base, (0.2, 0.15, 0.12), 0.5)`.
//!
//! The ellipses are exact: `sdEllipse(p, r) = 0` is the true ellipse `|p/r| = 1`. The mound is not an
//! ellipse, so its outline is found by walking a ray out to the zero of the shader's own SDF
//! expression, which samples that boundary at any size.
//!
//! Not drawn, and why: the scattered grains are a per-cell hash of the position (no polygon) and
//! the darker near side is `max(mound + OL, -ellipse)` (a fill cannot express that clip). The
//! entrances are drawn from [`HillLook::entrances`] at the shader's own angle formula; what the
//! shader calls `more.z`, the wander that turns them round the hill, is not carried by the
//! snapshot, so they sit evenly about the front.

use super::frame::Frame;
use super::hill_mound::mound_loop;
use super::shade::{INK, OL_BASE, rim_points};
use crate::types::Vec2;
use rune::Color;
use rune::shape::{FillRule, LineCap, Path};

/// The hill's palette colour, `rgb(168, 124, 84)` (`module527.txt:427`, the AntHill's `look.color`).
pub const DIRT: (f32, f32, f32) = (168.0 / 255.0, 124.0 / 255.0, 84.0 / 255.0);

/// The charred mix burning dirt takes towards, `vec3(0.2, 0.15, 0.12)` (`:22213`).
const CHAR: (f32, f32, f32) = (0.2, 0.15, 0.12);
/// The dark inside its hole and entrances, `vec3(0.1, 0.07, 0.05)` (`:22213`).
pub const HOLE_DARK: (f32, f32, f32) = (0.1, 0.07, 0.05);
/// The spread between two entrances, `0.62` radians (`:22213`).
const ENTRANCE_SPREAD: f32 = 0.62;
/// The shader's entrance loop draws at most four (`k < 4`, `:1719`).
const ENTRANCE_MAX: usize = 4;

/// What a hill looks like: how grown its mound is, how many entrances it has, and whether it is
/// alight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HillLook {
    /// The colony's size, 0..1: the shader's `more.x`, which sets the mound's height.
    pub size: f32,
    /// Its entrance holes, the shader's `more.y`: `1 + floor(size)` capped at 4 in the sim.
    pub entrances: u8,
    /// `more.w > 0.5`: a burning hill's dirt is charred.
    pub burning: bool,
}

fn rgba(c: (f32, f32, f32)) -> Color {
    Color {
        r: c.0,
        g: c.1,
        b: c.2,
        a: 1.0,
    }
}

fn mix(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}

/// `n` points round an axis-aligned ellipse, in body radii.
fn ellipse_pts(c: [f32; 2], r: [f32; 2], n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            [c[0] + a.cos() * r[0], c[1] + a.sin() * r[1]]
        })
        .collect()
}

/// Paint one part the way `inked()` does: its rim, then its fill over it. The rim is skipped when
/// the part is too small to show one.
fn inked(sh: &mut rune::Shape, pts: &[[f32; 2]], fill: (f32, f32, f32), ink: f32, r: f32) {
    let path = Path::new().polygon(pts.to_vec());
    let rim = rim_points(ink, r);
    if rim >= 0.3 {
        *sh = std::mem::take(sh).stroke_path(&path, rim, LineCap::Round, rgba(INK));
    }
    *sh = std::mem::take(sh).fill_path_with(&path, FillRule::EvenOdd, rgba(fill));
}

/// Draw one hill: its feet on `pos`, drawn on a unit quad `3 * radius` across (the same quad a
/// unit of that body radius gets in `src/battle/field.rs`), upright.
///
/// The mound's height is `0.1 + 0.72 * look.size` body radii, so a grown colony's hill is a tall
/// heap and a new one is a low ring, and a burning hill's dirt is charred.
pub fn draw_hill(sh: &mut rune::Shape, pos: Vec2, radius: f32, look: HillLook) {
    let f = Frame::new(pos, 0.0, 3.0 * radius.max(0.5));
    let r = f.body_radius();
    let s = look.size.clamp(0.0, 1.0);
    let hgt = 0.1 + 0.72 * s;
    let dirt = if look.burning {
        mix(DIRT, CHAR, 0.5)
    } else {
        DIRT
    };
    let at = |pts: Vec<[f32; 2]>| -> Vec<[f32; 2]> {
        pts.into_iter().map(|p| f.at(p[0], p[1])).collect()
    };

    // The mound, inked and filled in its dirt.
    let mound = at(mound_loop(hgt));
    inked(sh, &mound, dirt, OL_BASE, r);

    // A lighter cap on its crown, which sits inside the mound so it needs no clipping. (The
    // shader paints it before the hole, as here; the darker near side, the grains and the
    // entrances are the parts left out, see the module note.)
    let cap = at(ellipse_pts(
        [-0.22, -hgt * 0.72 - 0.05],
        [0.26, 0.08 + 0.05 * s],
        16,
    ));
    *sh = std::mem::take(sh).fill_path_with(
        &Path::new().polygon(cap),
        FillRule::EvenOdd,
        rgba(mix(dirt, (1.0, 1.0, 1.0), 0.22)),
    );

    // The hole in its top: a ring of paler dirt, with a dark eye inside it.
    let top = [0.0, -hgt - 0.02 + 0.06 * (1.0 - s)];
    let k = 1.0 - 0.3 * s;
    let ring = at(ellipse_pts(top, [0.3 * k, 0.13 * k], 20));
    inked(sh, &ring, mix(dirt, (1.0, 1.0, 1.0), 0.1), OL_BASE * 0.6, r);
    let eye = at(ellipse_pts(
        [top[0], top[1] - 0.015],
        [0.2 * k, 0.08 * k],
        20,
    ));
    *sh = std::mem::take(sh).fill_path_with(
        &Path::new().polygon(eye),
        FillRule::EvenOdd,
        rgba(HOLE_DARK),
    );

    // Its entrances: holes on its slopes round the front, each with a lip of dirt
    // (`antHillBean`, `:1716-1726`). `more.z`, the wander that turns them, is not carried.
    let n = (look.entrances as usize).min(ENTRANCE_MAX);
    for i in 0..n {
        // The shader writes `1.5708` (a quarter turn, the front of the hill); the constant is the
        // same angle written exactly.
        let a = std::f32::consts::FRAC_PI_2 + (i as f32 - (n as f32 - 1.0) * 0.5) * ENTRANCE_SPREAD;
        let p = [a.cos() * 0.66, 0.08 + a.sin() * 0.32 - hgt * 0.2];
        let lip = at(ellipse_pts([p[0], p[1] - 0.03], [0.16, 0.1], 16));
        inked(sh, &lip, mix(dirt, (1.0, 1.0, 1.0), 0.12), OL_BASE * 0.6, r);
        let hole = at(ellipse_pts(p, [0.11, 0.06], 16));
        *sh = std::mem::take(sh).fill_path_with(
            &Path::new().polygon(hole),
            FillRule::EvenOdd,
            rgba(HOLE_DARK),
        );
    }
}

#[cfg(test)]
#[path = "tests/hill_entrances.rs"]
mod entrances;
#[cfg(test)]
#[path = "tests/hill.rs"]
mod tests;
