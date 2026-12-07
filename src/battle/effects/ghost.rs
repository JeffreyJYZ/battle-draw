//! The death ghost: the bundle's `v_shape == 16` sprite (`c3e6031.pretty.js:22209`), drawn from
//! `0.35 s` after death for `1.2 s` (`:27220-27222`), which is the reference's own `y > 1.2` test
//! on `y = h - 0.35`. Its `w = y/1.2` reaches `1` at `1.55 s` after death (`:27222`), so that is
//! where the sprite's fade must finish, not at the corpse's `1.1 s`.
//!
//! The sheet is `max(min(sdEllipse(g - (0,-0.2), (0.95,1.0)), sdBox(g - (0,0.35), (0.95,0.55))),
//! g.y - hem)`, with `hem = 0.78 + 0.1*sin(g.x*9 - u_time*10)`: an ellipse-topped sheet cut by a
//! wavy hem. Over it: a white highlight ellipse at `(-0.45, -0.62)` turned by `rot(.., 0.3)`, two
//! hollow eyes at `(0.15 +- 0.3, -0.38)`, a mouth at `(0.18, 0.02)`, and the hat it died in drawn
//! `1.27` radii up (`beanHeadgear`, `:22213`) unless `kind & 64`. The whole thing carries `* 0.85`
//! alpha (`:22209`).
//!
//! The instance animation is `writeGhosts` (`:27198-27246`): rise `k = 10*size*w^1.6`, sway
//! `sin(5y + slot)*size*0.4*min(1,3w)`, fade-in over `0.18`, fade-out from `w = 0.55`, quad
//! `2*size*(0.75+0.25M)`, rock `0.12*cos(A)`.

use super::headgear;
use super::place::{Frame, Kit, filled, ghost_scale, inked};
use super::{GHOST_ALPHA, HEM_AMP, HEM_BASE, HEM_FREQ, HEM_RATE};
use super::{GHOST_DELAY, GHOST_FADE_FROM, GHOST_FADE_IN};
use super::{GHOST_LIFT, GHOST_RISE, GHOST_RISE_POW, GHOST_SPAN, GHOST_SWAY, GHOST_TILT};

/// A ghost's placement this frame, and the whole of what it draws.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub frame: Frame,
    pub alpha: f32,
    /// The reference's `v_extra`: the unit's shape id, `+ 64` if it lost its hat (`:27239`).
    pub kind: u32,
}

/// Where the ghost sits at `age` seconds, or `None` before it starts (`:27220`).
///
/// `radius` is the dead unit's body radius in px; `phase` is the ghost's sway slot (`:27225`);
/// `kind` is the hatless-carrying shape id the corpse recorded.
pub fn pose(age: f32, x: f32, y: f32, radius: f32, phase: f32, kind: u32) -> Option<Pose> {
    let t = age - GHOST_DELAY;
    // The sprite's own window: `if (y < 0 || y > 1.2) continue` (`:27221`).
    if !(0.0..=GHOST_SPAN).contains(&t) {
        return None;
    }
    let w = t / GHOST_SPAN;
    let rise = GHOST_RISE * radius * w.powf(GHOST_RISE_POW);
    let a = 5.0 * t + phase;
    let sway = a.sin() * radius * GHOST_SWAY * (3.0 * w).min(1.0);
    let m = (t / GHOST_FADE_IN).min(1.0);
    let fade = m * (1.0 - ((w - GHOST_FADE_FROM) / (1.0 - GHOST_FADE_FROM)).max(0.0));
    Some(Pose {
        frame: Frame {
            cx: x + sway,
            cy: y - GHOST_LIFT * radius - rise,
            sx: ghost_scale(radius, m),
            sy: ghost_scale(radius, m),
            angle: GHOST_TILT * a.cos(),
            offset: (0.0, 0.0),
        },
        alpha: fade.max(0.0) * GHOST_ALPHA,
        kind,
    })
}

/// The hem line at local `x` and world time `t` (`:22209`).
pub fn hem(x: f32, t: f32) -> f32 {
    HEM_BASE + HEM_AMP * (x * HEM_FREQ - t * HEM_RATE).sin()
}

/// The sheet's contour: the ellipse's top arc, straight sides down to the hem, then the hem back
/// across (`max(min(ellipse, box), g.y - hem)`).
pub fn sheet(f: &Frame, facing: f32, now: f32) -> Vec<[f32; 2]> {
    let mut pts = f.arc(
        facing,
        (0.0, -0.2),
        (0.95, 1.0),
        std::f32::consts::PI,
        std::f32::consts::TAU,
        14,
    );
    for i in 0..=14 {
        let x = 0.95 - 1.9 * i as f32 / 14.0;
        pts.push(f.map(facing, x, hem(x, now)));
    }
    pts
}

/// The white highlight: `max(sdEllipse(rot(g-(-0.45,-0.62), 0.3), (0.15,0.28)), sheet + OL)`
/// (`:22209`), i.e. an ellipse turned by `rot`'s own `-0.3`, clipped to the sheet.
pub fn highlight(f: &Frame, facing: f32) -> Vec<[f32; 2]> {
    let mut pts = Vec::with_capacity(17);
    for i in 0..16 {
        let a = std::f32::consts::TAU * i as f32 / 16.0;
        // `rot` carries the shader's own reading to `(0.15cos, 0.28sin)`; `unrot` is its inverse,
        // so the ellipse lands where the shader puts it.
        let (lx, ly) = super::place::unrot(0.15 * a.cos(), 0.28 * a.sin(), -0.3);
        pts.push(f.map(facing, lx - 0.45, ly - 0.62));
    }
    pts
}

/// Paint the ghost sheet, its highlight, eyes, mouth and the hat it died in.
pub fn draw(
    sh: &mut rune::Shape,
    p: &Pose,
    tint: (f32, f32, f32),
    facing: f32,
    now: f32,
    alpha: f32,
) {
    let a = p.alpha * alpha;
    if a <= 0.0 || p.frame.sx <= 0.0 {
        return;
    }
    // `mix(vec3(0.97, 0.98, 1.0), v_color.rgb, 0.28)`, with `v_color` the unit's own tint.
    let fill = (
        0.97 + (tint.0 - 0.97) * 0.28,
        0.98 + (tint.1 - 0.98) * 0.28,
        1.0 + (tint.2 - 1.0) * 0.28,
    );
    let mut pts = sheet(&p.frame, facing, now);
    inked(sh, &pts, &Kit::inked(fill), 0.0873 * p.frame.sy, a);
    // The highlight, over the sheet and under the face.
    let hl = highlight(&p.frame, facing);
    filled(sh, &hl, (1.0, 1.0, 1.0), a);
    // Hollow eyes at `(0.15 +- 0.3, -0.38)` and a mouth at `(0.18, 0.02)`.
    for side in [-1.0f32, 1.0] {
        pts = p
            .frame
            .ellipse(facing, (0.15 + side * 0.3, -0.38), (0.12, 0.18), 12);
        filled(sh, &pts, super::INK, a);
    }
    pts = p.frame.ellipse(facing, (0.18, 0.02), (0.08, 0.1), 12);
    filled(sh, &pts, super::INK, a);
    // The hat it died in, drawn `1.27` radii up in its own frame (`:22209`).
    let hat = headgear::Hat::of_kind(p.kind);
    headgear::draw(sh, &p.frame.shifted(0.0, -1.27), hat, facing, a);
}

/// Whether `brush`'s ghost is drawn at all: the bundle skips a snake upstream
/// (`d.shape[s] !== j.c.Snake`, `:27212`), and a shape id past the table's 64-bit mask never is.
pub fn is_ghostable(brush: u32) -> bool {
    brush != 14 && brush < 64
}

/// The ghost quad's half-extent in ghost units, for a reader that needs it.
#[cfg_attr(not(test), allow(dead_code))]
pub const fn extent() -> f32 {
    super::GHOST_EXTENT
}
