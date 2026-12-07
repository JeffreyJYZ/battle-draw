//! The death ghost: the bundle's `v_shape == 16` sprite (`c3e6031.pretty.js:22209`).
//!
//! The sheet is `max(min(sdEllipse(g - (0,-0.2), (0.95,1.0)), sdBox(g - (0,0.35), (0.95,0.55))),
//! g.y - hem)`, with `hem = 0.78 + 0.1*sin(g.x*9 - u_time*10)`: an ellipse-topped sheet cut by
//! a wavy hem, two hollow eyes at `(0.15 +- 0.3, -0.38)` and a mouth at `(0.18, 0.02)`, then
//! the hat it died in, drawn `1.27` radii up (`beanHeadgear`, `:22213`), and `* 0.85` alpha.
//!
//! The instance animation is `writeGhosts` (`:27198-27246`): `y = h - 0.35`, rise
//! `k = 10*size*w^1.6`, sway `sin(5y + slot)*size*0.4*min(1,3w)`, fade-in over `0.18`, fade-out
//! from `w = 0.55`, quad `2*size*(0.75+0.25M)`, rock `0.12*cos(A)`.

use super::{GHOST_ALPHA, GHOST_EXTENT, HEM_AMP, HEM_BASE, HEM_FREQ, HEM_RATE};
use super::{GHOST_DELAY, GHOST_FADE_FROM, GHOST_FADE_IN, GHOST_GROW, GHOST_GROW_BASE};
use super::{GHOST_LIFT, GHOST_RISE, GHOST_RISE_POW, GHOST_SPAN, GHOST_SWAY, GHOST_TILT};
use rune::Color;
use rune::shape::{FillRule, Path};

/// A ghost's placement and size this frame, in canvas px.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub cx: f32,
    pub cy: f32,
    /// Px per ghost unit: the quad's half-extent is [`super::GHOST_EXTENT`] units.
    pub unit: f32,
    pub angle: f32,
    pub alpha: f32,
}

/// Where the ghost sits at `age` seconds, or `None` before it starts (`:27220`).
///
/// `radius` is the dead unit's body radius in px; `phase` is the ghost's sway slot (`:27225`).
pub fn pose(age: f32, x: f32, y: f32, radius: f32, phase: f32) -> Option<Pose> {
    let t = age - GHOST_DELAY;
    if t < 0.0 {
        return None;
    }
    let w = (t / GHOST_SPAN).min(1.0);
    let rise = GHOST_RISE * radius * w.powf(GHOST_RISE_POW);
    let a = 5.0 * t + phase;
    let sway = a.sin() * radius * GHOST_SWAY * (3.0 * w).min(1.0);
    let m = (t / GHOST_FADE_IN).min(1.0);
    let fade = m * (1.0 - ((w - GHOST_FADE_FROM) / (1.0 - GHOST_FADE_FROM)).max(0.0));
    Some(Pose {
        cx: x + sway,
        cy: y - GHOST_LIFT * radius - rise,
        // The quad's half-extent is `2*size*(0.75+0.25M)` over `GHOST_EXTENT` units (`:27230`).
        unit: 2.0 * radius * (GHOST_GROW_BASE + GHOST_GROW * m) / GHOST_EXTENT,
        angle: GHOST_TILT * a.cos(),
        alpha: fade.max(0.0) * GHOST_ALPHA,
    })
}

/// The hem line at local `x` and world time `t` (`:22209`).
pub fn hem(x: f32, t: f32) -> f32 {
    HEM_BASE + HEM_AMP * (x * HEM_FREQ - t * HEM_RATE).sin()
}

fn map(p: &Pose, facing: f32, gx: f32, gy: f32) -> [f32; 2] {
    let (sn, cs) = p.angle.sin_cos();
    let u = gx * facing * p.unit;
    let v = gy * p.unit;
    [p.cx + u * cs - v * sn, p.cy + u * sn + v * cs]
}

fn arc(
    p: &Pose,
    facing: f32,
    c: (f32, f32),
    r: (f32, f32),
    a0: f32,
    a1: f32,
    n: usize,
) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            map(p, facing, c.0 + r.0 * a.cos(), c.1 + r.1 * a.sin())
        })
        .collect()
}

/// Paint the ghost sheet, eyes, mouth and hat for one death, at `alpha` of a pop's fade.
pub fn draw(
    sh: &mut rune::Shape,
    p: &Pose,
    tint: (f32, f32, f32),
    facing: f32,
    now: f32,
    alpha: f32,
) {
    let a = p.alpha * alpha;
    if a <= 0.0 || p.unit <= 0.0 {
        return;
    }
    let fill = (
        0.97 + (tint.0 - 0.97) * 0.28,
        0.98 + (tint.1 - 0.98) * 0.28,
        1.0 + (tint.2 - 1.0) * 0.28,
    );
    // Sheet: ellipse top arc, straight sides to the hem, wavy hem back across.
    let mut pts = arc(
        p,
        facing,
        (0.0, -0.2),
        (0.95, 1.0),
        std::f32::consts::PI,
        std::f32::consts::TAU,
        12,
    );
    for i in 0..=12 {
        let x = 0.95 - 1.9 * i as f32 / 12.0;
        pts.push(map(p, facing, x, hem(x, now)));
    }
    let mut path = Path::new().polygon(pts);
    let body = Color {
        r: fill.0,
        g: fill.1,
        b: fill.2,
        a,
    };
    *sh = std::mem::take(sh).fill_path_with(&path, FillRule::NonZero, body);
    // Hollow eyes and mouth (ink, `:22209`).
    let ink = Color {
        r: 0.06,
        g: 0.06,
        b: 0.06,
        a,
    };
    for (cx, rx) in [(-0.15, 0.12f32), (0.45, 0.12f32)] {
        path = Path::new().polygon(arc(
            p,
            facing,
            (cx, -0.38),
            (rx, 0.18),
            0.0,
            std::f32::consts::TAU,
            10,
        ));
        *sh = std::mem::take(sh).fill_path_with(&path, FillRule::NonZero, ink);
    }
    path = Path::new().polygon(arc(
        p,
        facing,
        (0.18, 0.02),
        (0.08, 0.1),
        0.0,
        std::f32::consts::TAU,
        8,
    ));
    *sh = std::mem::take(sh).fill_path_with(&path, FillRule::NonZero, ink);
    // The headgear it died in (`beanHelmet`, `:22213`): dome plus brim line.
    let hat = Color {
        r: tint.0 * 0.7,
        g: tint.1 * 0.7,
        b: tint.2 * 0.7,
        a,
    };
    path = Path::new().polygon(arc(
        p,
        facing,
        (0.0, -0.65),
        (0.98, 0.62),
        std::f32::consts::PI,
        std::f32::consts::TAU,
        10,
    ));
    *sh = std::mem::take(sh).fill_path_with(&path, FillRule::NonZero, hat);
    *sh = std::mem::take(sh).stroke(
        [map(p, facing, -1.05, -0.65), map(p, facing, 1.2, -0.65)],
        (0.13 * p.unit).max(0.5),
        ink,
    );
}
