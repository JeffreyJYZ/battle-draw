//! The headgear the reference builds from a cut dome plus a second piece: a Roman's crest, the two
//! hoods, and a wizard's hat. Split from `headgear` so each file stays readable; the dispatch and
//! the single-contour pieces live there.

use super::accents::{
    BLACK_CREST, BRONZE, GOLD_HELM, GOLD_PLUME, HOOD, MAGE_HAT, NECRO_EYE, NECRO_HOOD, OL_BASE,
    ROMAN_CREST, STEEL, WHITE_CREST, shade,
};
use super::headgear::{HAT_SWAY, ROMAN_V};
use super::place::{Frame, Kit, filled, inked, line, rot};

/// `shape == 7`, `beanHeadgear`'s Roman branch: a crest or a brush over a bronze or steel helm,
/// in the look [`ROMAN_V`] names.
pub fn crest(sh: &mut rune::Shape, f: &Frame, facing: f32, a: f32, w: f32) {
    let (helm, crest) = match ROMAN_V {
        1 | 2 => (STEEL, ROMAN_CREST),
        3 => (GOLD_HELM, BLACK_CREST),
        5 => (BRONZE, WHITE_CREST),
        _ => (BRONZE, ROMAN_CREST),
    };
    if ROMAN_V == 1 || ROMAN_V == 2 {
        // Side to side, like a brush: `max(sdEllipse(c, (1.05,0.5)), c.y)` at `c = g - (0,-2.42)`.
        let mut pts = f.arc(
            facing,
            (0.0, -2.42),
            (1.05, 0.5),
            std::f32::consts::PI,
            std::f32::consts::TAU,
            12,
        );
        pts.push(f.map(facing, 1.05, -2.42));
        pts.push(f.map(facing, -1.05, -2.42));
        inked(sh, &pts, &Kit::inked(crest), w, a);
    } else {
        // A tall plume front to back, rocking `sway * 0.45` about `(-0.08, -2.38)` and flattened
        // by `max(.., c.y - 0.12)` on its underside.
        let (px, py) = (-0.08, -2.38);
        let sway = HAT_SWAY * 0.45;
        let mut pts = Vec::with_capacity(30);
        for i in 0..=14 {
            let th = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 14.0;
            let (x, y) = rot(0.74 * th.cos(), 0.64 * th.sin(), -sway);
            pts.push(f.map(facing, x + px, (y + py).min(py - 0.12)));
        }
        inked(sh, &pts, &Kit::inked(crest), w, a);
    }
    // The helm: `max(sdEllipse(g - (0,-1.87), (1.02,0.66)), g.y + 1.87)`.
    let mut pts = f.arc(
        facing,
        (0.0, -1.87),
        (1.02, 0.66),
        std::f32::consts::PI,
        std::f32::consts::TAU,
        14,
    );
    pts.push(f.map(facing, 1.02, -1.87));
    pts.push(f.map(facing, -1.02, -1.87));
    inked(sh, &pts, &Kit::inked(helm), w, a);
    if ROMAN_V == 1 || ROMAN_V == 2 {
        // `inked(acc, sdBox(g - (-0.55,-1.6), (0.13,0.28)) - 0.06, helm, 0.07)`: a cheek guard.
        let guard = [
            f.map(facing, -0.68, -1.88),
            f.map(facing, -0.42, -1.88),
            f.map(facing, -0.42, -1.32),
            f.map(facing, -0.68, -1.32),
        ];
        inked(sh, &guard, &Kit::inked(helm), 0.14 * f.sy, a);
    }
}

/// `shape == 11` and `45`: a dome cut by `g.y - edge` (the edge dips at the centre and rises at
/// the sides) with a peak behind it. `deep` is the necromancer's: a bigger dome, a lower edge, and
/// two eyes glowing in the shadow under its brow.
pub fn hood(sh: &mut rune::Shape, f: &Frame, facing: f32, a: f32, w: f32, deep: bool) {
    let (c, rad, edge_at, edge_flat, peak, peak_r, turn, colour) = if deep {
        (
            (-0.05, -1.98),
            (1.18, 1.05),
            -1.48,
            -0.55,
            (-0.5, -2.95),
            (0.38, 0.22),
            0.7,
            NECRO_HOOD,
        )
    } else {
        (
            (-0.05, -1.95),
            (1.15, 1.0),
            -1.52,
            -0.5,
            (-0.45, -2.85),
            (0.35, 0.22),
            0.6,
            HOOD,
        )
    };
    // The peak behind the dome: `sdEllipse(rot(g - peak_at, turn), peak_r)`.
    let mut back = Vec::with_capacity(16);
    for i in 0..16 {
        let th = std::f32::consts::TAU * i as f32 / 16.0;
        let (x, y) = rot(peak_r.0 * th.cos(), peak_r.1 * th.sin(), -turn);
        back.push(f.map(facing, x + peak.0, y + peak.1));
    }
    inked(sh, &back, &Kit::inked(colour), w, a);
    // The dome, cut by `edge = edge_at + edge_flat*(1 - min(1, x^2/1.21))` at each `x`.
    let mut pts = Vec::with_capacity(40);
    for i in 0..=12 {
        let x = rad.0 - 2.0 * rad.0 * i as f32 / 12.0;
        let edge = edge_at + edge_flat * (1.0 - (x * x / 1.21).min(1.0));
        pts.push(f.map(facing, c.0 + x, edge));
    }
    for i in 0..=16 {
        let th = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 16.0;
        pts.push(f.map(facing, c.0 + rad.0 * th.cos(), c.1 + rad.1 * th.sin()));
    }
    inked(sh, &pts, &Kit::inked(colour), w, a);
    if !deep {
        return;
    }
    // `paint(acc, max(sdEllipse(g - (0.15,-1.62), (0.95,0.42)), -hood - OL), NECRO_HOOD * 0.6)`:
    // the shadow under the brow, then the two eyes burning out of it.
    let shade_pts = f.ellipse(facing, (0.15, -1.62), (0.95, 0.42), 20);
    filled(sh, &shade_pts, shade(colour, 0.6), a);
    for side in [-1.0f32, 1.0] {
        let eye = f.ellipse(facing, (0.3 + 0.3 * side, -1.55), (0.11, 0.07), 12);
        filled(sh, &eye, NECRO_EYE, a);
    }
}

/// `shape == 21`: a wide brim, a tall crooked cone with a gold band, and a big star.
pub fn wizard_hat(sh: &mut rune::Shape, f: &Frame, facing: f32, a: f32, w: f32) {
    let kit = Kit::inked(MAGE_HAT);
    // `max(sdTaper(g, (0,-1.98), (-0.5 + 0.45*sway, -3.2), 0.82, 0.05), g.y + 1.92)`: a cone whose
    // tip swings with the hat's sway, cut flat at the brim. Each station's half-width is the
    // taper's radius there, laid perpendicular to the cone's axis.
    let tip = (-0.5 + 0.45 * HAT_SWAY, -3.2);
    let (dy, dx) = (tip.1 - (-1.98), tip.0);
    let len = (dx * dx + dy * dy).sqrt().max(1e-3);
    let (nx, ny) = (-dy / len, dx / len);
    let stations = 14;
    let mut cone = Vec::with_capacity(2 * (stations + 1));
    for i in 0..=stations {
        let t = i as f32 / stations as f32;
        let (x, y) = (0.82 + (tip.0 - 0.82) * t, -1.98 - 1.22 * t);
        let r = 0.82 + (0.05 - 0.82) * t;
        cone.push(f.map(facing, x - r * ny, y + r * nx));
    }
    for i in (0..=stations).rev() {
        let t = i as f32 / stations as f32;
        let (x, y) = (0.82 + (tip.0 - 0.82) * t, -1.98 - 1.22 * t);
        let r = 0.82 + (0.05 - 0.82) * t;
        cone.push(f.map(facing, x + r * ny, y - r * nx));
    }
    inked(sh, &cone, &kit, w, a);
    // `paint(acc, max(cone + OL, abs(g.y + 2.2) - 0.13), GOLD_PLUME)`: the band round the cone.
    let band = [f.map(facing, -0.66, -2.2), f.map(facing, 0.66, -2.2)];
    line(sh, &band, 0.26 * f.sy, rgba(GOLD_PLUME, a));
    // The brim: `sdEllipse(g - (0,-1.94), (1.45,0.27))`, inked at `0.8*OL_BASE`.
    let brim = f.ellipse(facing, (0.0, -1.94), (1.45, 0.27), 24);
    inked(sh, &brim, &kit, 0.8 * OL_BASE * f.sy, a);
    // `paint(acc, sdStar5(g - (-0.2 + 0.2*sway, -2.68), 0.22, 0.45), GOLD_PLUME)`: five points at
    // `r` alternating with five at `r*0.45`, one point straight up as `sdStar5` draws it.
    let mut star = Vec::with_capacity(10);
    for i in 0..10 {
        let th = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 5.0;
        let r = if i % 2 == 0 { 0.22 } else { 0.22 * 0.45 };
        star.push(f.map(
            facing,
            -0.2 + 0.2 * HAT_SWAY + r * th.cos(),
            -2.68 + r * th.sin(),
        ));
    }
    filled(sh, &star, GOLD_PLUME, a);
}

fn rgba(c: (f32, f32, f32), a: f32) -> rune::Color {
    rune::Color {
        r: c.0,
        g: c.1,
        b: c.2,
        a,
    }
}
