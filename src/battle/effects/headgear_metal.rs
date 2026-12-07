//! The headgear pieces built as a metal dome plus one ornament: a knight's plumed helm and a
//! ninja's knotted headband. Split from `headgear` so each file stays readable; the dispatch, the
//! soldier's and grenadier's helm, and the sniper's wide hat live there.

use super::accents::{GOLD_PLUME, NINJA_BAND, STEEL, shade};
use super::headgear::HAT_SWAY;
use super::place::{Frame, Kit, inked, line, rot};

/// `shape == 19`: a gold plume, a steel helm cut at `g.y + 1.82`, and its brow line.
pub fn knight_helm(sh: &mut rune::Shape, f: &Frame, facing: f32, a: f32, w: f32) {
    // `sdEllipse(rot(g - (-0.25 + 0.15*sway, -2.55), 0.5 + 0.5*sway), (0.18, 0.34))`.
    let pivot = (-0.25 + 0.15 * HAT_SWAY, -2.55);
    let turn = 0.5 + 0.5 * HAT_SWAY;
    let mut plume = Vec::with_capacity(20);
    for i in 0..18 {
        let th = std::f32::consts::TAU * i as f32 / 18.0;
        let (x, y) = rot(0.18 * th.cos(), 0.34 * th.sin(), -turn);
        plume.push(f.map(facing, x + pivot.0, y + pivot.1));
    }
    inked(sh, &plume, &Kit::inked(GOLD_PLUME), 0.14 * f.sy, a);
    let mut pts = f.arc(
        facing,
        (0.0, -1.9),
        (1.02, 0.68),
        std::f32::consts::PI,
        std::f32::consts::TAU,
        14,
    );
    pts.push(f.map(facing, 1.02, -1.9));
    pts.push(f.map(facing, -1.02, -1.9));
    inked(sh, &pts, &Kit::inked(STEEL), w, a);
    let brow = [f.map(facing, -1.0, -1.86), f.map(facing, 1.12, -1.86)];
    line(sh, &brow, 0.12 * f.sy, rgba(super::INK, a));
}

/// `shape == 46`: a red band round the bean, a knot behind it, two tails streaming back.
pub fn headband(sh: &mut rune::Shape, f: &Frame, facing: f32, a: f32) {
    let soft = Kit::inked(shade(NINJA_BAND, 0.85));
    // `flutter = 0.08*sin(u_time*11 + g.x*3)`: time has no place in a still frame, so the tails
    // take the wave's amplitude at `g.x = 0`.
    let flutter = 0.08 * (11.0 * f.sy).sin();
    let tails = [
        [
            f.map(facing, -0.85, -2.02),
            f.map(facing, -1.75 - 0.35 * HAT_SWAY, -1.86 + flutter),
        ],
        [
            f.map(facing, -0.85, -1.98),
            f.map(facing, -1.55 - 0.3 * HAT_SWAY, -1.62 + flutter * 0.7),
        ],
    ];
    line(sh, &tails[0], 0.2 * f.sy, rgba(soft.fill, a));
    line(sh, &tails[1], 0.18 * f.sy, rgba(soft.fill, a));
    // The band: `max(sdEllipse(g-BODY_C, BODY_R), abs(g.y + 2.02 + 0.06*g.x) - 0.12)`, i.e. the
    // bean's own outline clipped to a thin stripe across its head.
    let mut band = Vec::with_capacity(48);
    for i in 0..=22 {
        let x = -1.02 + 2.04 * i as f32 / 22.0;
        band.push(f.map(facing, x, -2.02 - 0.06 * x - 0.12));
    }
    for i in (0..=22).rev() {
        let x = -1.02 + 2.04 * i as f32 / 22.0;
        band.push(f.map(facing, x, -2.02 - 0.06 * x + 0.12));
    }
    inked(sh, &band, &Kit::inked(NINJA_BAND), 0.1 * f.sy, a);
    let knot = f.ellipse(facing, (-0.86, -2.0), (0.14, 0.14), 12);
    inked(sh, &knot, &soft, 0.11 * f.sy, a);
}

fn rgba(c: (f32, f32, f32), a: f32) -> rune::Color {
    rune::Color {
        r: c.0,
        g: c.1,
        b: c.2,
        a,
    }
}
