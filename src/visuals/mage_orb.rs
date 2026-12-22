//! The Mage's orb: the shape-21 weapon branch's glow, flare star and highlight
//! (`c3e6031.pretty.js:22213`).
//!
//! After the staff shaft and before the inked orb, the branch paints:
//!
//! ```text
//! int spell = int(more.w + 0.5);
//! vec3 orb = spell == 1 ? vec3(1.0, 0.42, 1.0) : spell == 2 ? vec3(0.5, 0.85, 1.0)
//!          : spell == 3 ? vec3(0.45, 1.0, 0.3) : vec3(0.55, 0.95, 1.0);
//! vec2 o = w - vec2(1.9, 0.0);
//! float flare = max(raise, pose.y);
//! paint(acc, sdCircle(o, 0.48 + 0.1 * sin(u_time * 4.0)), mix(orb, vec3(1.0), 0.7), aa);
//! if (flare > 0.05) paint(acc, sdStar5(rot(o, u_time * 6.0), 0.4 + 0.4 * flare, 0.5),
//!                       mix(orb, vec3(1.0), 0.35), aa);
//! ```
//!
//! then `inked(acc, sdCircle(o, 0.32), orb, 0.07, aa)` and
//! `paint(acc, sdCircle(o + vec2(0.09, 0.1), 0.1), vec3(1.0), aa)`.
//!
//! `raise` is `v_pose.w` and `pose.y` the attack pose, both published ([`Motion::raise`],
//! [`Motion::attack`]). `more.w` is the Mage's `subState` (`:24223`), which this port does not
//! simulate, so production always draws spell 0; [`orb_tint`] carries the other three exactly.
//!
//! The port paints the glow and star after the layers, then repaints the orb and its rim over
//! them: the shader's own order is shaft, glow, star, orb, highlight, and `staff.orb` is the
//! Mage's last layer, so the visible result is the same.

use super::frame::{Frame, MIN_INK_PX};
use super::motion::{MAGE_STAFF_ATTACK, MAGE_STAFF_PIVOT, MAGE_STAFF_RAISE, Motion};
use super::shade::{INK, rim_points};
use rune::Color;
use rune::shape::{FillRule, LineCap, Path};

/// The Mage's catalogue index (`src/data.rs` order).
pub const BRUSH_MAGE: u32 = 18;
/// The staff's angle at rest, the branch's `-1.45`.
pub const STAFF_REST: f32 = -1.45;
/// Where the orb sits along the staff, `o = w - vec2(1.9, 0.0)`.
pub const ORB_ALONG: f32 = 1.9;
/// The orb's radius, `sdCircle(o, 0.32)`.
pub const ORB_R: f32 = 0.32;
/// The orb's `inked()` weight, `0.07`.
pub const ORB_INK: f32 = 0.07;
/// The glow's mean radius and swing, `0.48 + 0.1 * sin(u_time * 4.0)`.
pub const GLOW_R: f32 = 0.48;
pub const GLOW_SWING: f32 = 0.1;
pub const GLOW_RATE: f32 = 4.0;
/// The star's radius, `0.4 + 0.4 * flare`, its inner ratio `0.5`, and its spin `u_time * 6.0`.
pub const STAR_R: f32 = 0.4;
pub const STAR_GROW: f32 = 0.4;
pub const STAR_INNER: f32 = 0.5;
pub const STAR_RATE: f32 = 6.0;
/// The flare shows above this, the branch's `if (flare > 0.05)`.
pub const FLARE_AT: f32 = 0.05;
/// The orb's no-spell tint, the branch's last `vec3(0.55, 0.95, 1.0)`.
pub const ORB_DEFAULT: (f32, f32, f32) = (0.55, 0.95, 1.0);

/// The orb tint for a spell, `spell == 1 ? .. : spell == 2 ? .. : spell == 3 ? ..`.
pub fn orb_tint(spell: u8) -> (f32, f32, f32) {
    match spell {
        1 => (1.0, 0.42, 1.0),
        2 => (0.5, 0.85, 1.0),
        3 => (0.45, 1.0, 0.3),
        _ => ORB_DEFAULT,
    }
}

/// The shader's `mix(c, vec3(1.0), t)`.
pub fn mix_white(c: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    (
        c.0 + (1.0 - c.0) * t,
        c.1 + (1.0 - c.1) * t,
        c.2 + (1.0 - c.2) * t,
    )
}

/// `flare = max(raise, pose.y)`, clamped to the 0..1 both channels already are.
pub fn flare(m: &Motion) -> f32 {
    m.raise.max(m.attack).clamp(0.0, 1.0)
}

/// The star's outer radius, `0.4 + 0.4 * flare`.
pub fn star_radius(m: &Motion) -> f32 {
    STAR_R + STAR_GROW * flare(m)
}

/// The orb's centre in body radii: `HAND + (0.25, 0) + (cos a, sin a) * 1.9`, with
/// `a = -1.45 + 0.4 * raise - 0.3 * attack`. At rest it is the extracted `(1.029, -2.6812)`.
pub fn orb_center(m: &Motion) -> [f32; 2] {
    let a = STAFF_REST + MAGE_STAFF_RAISE * m.raise - MAGE_STAFF_ATTACK * m.attack;
    let (s, c) = a.sin_cos();
    [
        MAGE_STAFF_PIVOT[0] + c * ORB_ALONG,
        MAGE_STAFF_PIVOT[1] + s * ORB_ALONG,
    ]
}

fn circle(c: [f32; 2], r: f32, n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|k| {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            [c[0] + a.cos() * r, c[1] + a.sin() * r]
        })
        .collect()
}

/// `sdStar5`'s boundary, which is exactly the ten-vertex star: outer tips at radius `r` from
/// `+y` (the shader's `p.y -= r`) every `2*PI/5`, inner ones at `r * rf` between them.
pub fn star_points(c: [f32; 2], r: f32, rf: f32, turn: f32) -> Vec<[f32; 2]> {
    let (s, co) = turn.sin_cos();
    (0..10)
        .map(|k| {
            let rad = if k % 2 == 0 { r } else { r * rf };
            let a = std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
            let q = [rad * a.cos(), rad * a.sin()];
            // The star's frame is `rot(o, turn)`, and `rot` is the inverse turn: undo it.
            [c[0] + co * q[0] - s * q[1], c[1] + s * q[0] + co * q[1]]
        })
        .collect()
}

fn colour(c: (f32, f32, f32)) -> Color {
    Color {
        r: c.0,
        g: c.1,
        b: c.2,
        a: 1.0,
    }
}

fn fill(shape: &mut rune::Shape, pts: &[[f32; 2]], c: (f32, f32, f32)) {
    if pts.len() < 3 {
        return;
    }
    let path = Path::new().polygon(pts.to_vec());
    *shape = std::mem::take(shape).fill_path_with(&path, FillRule::NonZero, colour(c));
}

fn ink(shape: &mut rune::Shape, pts: &[[f32; 2]], w: f32) {
    if pts.len() < 3 {
        return;
    }
    let path = Path::new().polygon(pts.to_vec());
    *shape = std::mem::take(shape).stroke_path(&path, w, LineCap::Round, colour(INK));
}

/// The glow, the flare star, then the orb and its highlight over them, in `spell`'s tint.
pub(crate) fn draw(shape: &mut rune::Shape, f: &Frame, m: &Motion, spell: u8) {
    let o = orb_center(m);
    let tint = orb_tint(spell);
    let glow = GLOW_R + GLOW_SWING * (m.time * GLOW_RATE).sin();
    let pts: Vec<[f32; 2]> = circle(o, glow, 40)
        .iter()
        .map(|p| f.at(p[0], p[1]))
        .collect();
    fill(shape, &pts, mix_white(tint, 0.7));
    if flare(m) > FLARE_AT {
        let star = star_points(o, star_radius(m), STAR_INNER, m.time * STAR_RATE);
        let pts: Vec<[f32; 2]> = star.iter().map(|p| f.at(p[0], p[1])).collect();
        fill(shape, &pts, mix_white(tint, 0.35));
    }
    // The orb itself: the shader's rim first, then its fill, then the white glint.
    let orb = circle(o, ORB_R, 40);
    let pts: Vec<[f32; 2]> = orb.iter().map(|p| f.at(p[0], p[1])).collect();
    let w = rim_points(ORB_INK, f.body_radius());
    if w >= MIN_INK_PX {
        ink(shape, &pts, w);
    }
    fill(shape, &pts, tint);
    let glint = circle([o[0] + 0.09, o[1] + 0.1], 0.1, 12);
    let pts: Vec<[f32; 2]> = glint.iter().map(|p| f.at(p[0], p[1])).collect();
    fill(shape, &pts, (1.0, 1.0, 1.0));
}
