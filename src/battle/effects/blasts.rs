//! Kind-3 blasts' Shockwave ring, the bundle's `writeBlasts` (`c3e6031.pretty.js:27863-27888`).
//!
//! A kind-3 blast under `0.4 s` old pushes one Shockwave: its radius grows from
//! `radius * 0.3` to `radius * 1.3` over that life, its alpha falls as `(1 - t)^2` from
//! `200/255`, and its colour is the palette's warm `(176, 156, 126)` (`:25172`). The shader
//! draws the ring itself at `|p| = 1.6` of the effect quad's `±2.4` extent (`:22213`), on a
//! quad `e / 0.8` across and `0.45` of that down (`:27877-27882`), which is where the drawn
//! radius, the ellipse and the width come from.

use rune::shape::LineCap;
use rune::{Color, Shape};

/// Seconds a ring lives: `n < .4` (`:27873`).
pub const SHOCK_LIFE: f32 = 0.4;
/// The radius' base fraction: `c * (0.3 + t)` (`:27875`).
pub const SHOCK_GROW: f32 = 0.3;
/// The ring's peak alpha, the byte `200` (`:27876`).
pub const SHOCK_ALPHA: f32 = 200.0 / 255.0;
/// The Shockwave colour, `qe = (176, 156, 126)` (`:25172`).
pub const SHOCK_COLOUR: (f32, f32, f32) = (176.0 / 255.0, 156.0 / 255.0, 126.0 / 255.0);
/// The quad's y against its x: `(e / 0.8) * 0.45` (`:27882`), so the shader's round ring
/// draws as an ellipse this much as tall as it is wide.
pub const SHOCK_SQUASH: f32 = 0.45;
/// Points round the drawn ring.
pub const RING_STEPS: usize = 48;

/// The ring at `age`: `(radius, width, alpha)`, or `None` once it is out of its life.
pub fn shock(radius: f32, age: f32) -> Option<(f32, f32, f32)> {
    if !(0.0..SHOCK_LIFE).contains(&age) {
        return None;
    }
    let t = age / SHOCK_LIFE;
    let e = radius * (SHOCK_GROW + t);
    let quad = e / 0.8;
    Some((
        quad * (1.6 / 2.4),
        quad * (0.09 / 2.4) * 2.0,
        SHOCK_ALPHA * (1.0 - t) * (1.0 - t),
    ))
}

/// Draw one Shockwave ring, a thin closed stroke round the blast's centre: the shader's circle
/// on a quad `0.45` squashed in y, so an ellipse. The stroke is one width, the x-space one; the
/// bundle's ink is `0.45` of it at the ellipse's top and bottom.
pub fn draw(sh: &mut Shape, x: f32, y: f32, radius: f32, age: f32) {
    let Some((r, w, a)) = shock(radius, age) else {
        return;
    };
    if r <= 0.0 || w <= 0.0 || a < 1.0 / 255.0 {
        return;
    }
    let mut pts = [[0.0f32; 2]; RING_STEPS];
    for (i, p) in pts.iter_mut().enumerate() {
        let ang = std::f32::consts::TAU * i as f32 / RING_STEPS as f32;
        *p = [x + r * ang.cos(), y + r * SHOCK_SQUASH * ang.sin()];
    }
    let c = Color {
        r: SHOCK_COLOUR.0,
        g: SHOCK_COLOUR.1,
        b: SHOCK_COLOUR.2,
        a,
    };
    *sh = std::mem::take(sh).stroke_with(pts.to_vec(), true, w, LineCap::Round, c);
}
