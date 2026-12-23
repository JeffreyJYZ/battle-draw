//! The Snake's dazed eye: `c3e6031.pretty.js:22213`, the `v_shape == 41` head branch.
//!
//! Live Snake records write their own pose texel in `writeSnakeBody` (`:27584-27588`):
//! `v_pose.y = agape`, `v_pose.z = dead ? 1 : 0`, `v_pose.w = daze` (`k` from stun, `:27316`).
//! The `v_pose.z > 0.5` shut line is the dead-snake branch (`writeDeadSnakes` passes `!0`,
//! `:27505`); a live Snake is never dead, and daze drives the `dazed > 0.2` branch instead:
//!
//! ```glsl
//! vec2 e = pu - SNAKE_EYE_AT;
//! inked(hd, sdCircle(e, SNAKE_EYE), vec3(0.98, 0.97, 0.93), inkW * 0.6, aq);
//! float white = sdCircle(e, SNAKE_EYE) + inkW * 0.6;
//! if (dazed > 0.2) {
//!   vec2 sq = rot(e, u_time * 6.0);
//!   paint(hd, max(abs(length(sq) - SNAKE_EYE * 0.5) - 0.04, white), INK, aq);
//!   paint(hd, max(sdCircle(sq - vec2(SNAKE_EYE * 0.2, 0.0), 0.05), white), INK, aq);
//! }
//! ```
//!
//! The port draws the Snake head in the shader's `hq` frame shifted by `SNAKE_HEAD_AT`
//! (`tools/geom/eyes.ts:61-67`): the extracted `eye.disc` centre is `(-1.28, -0.2)`, which is
//! `SNAKE_EYE_AT (0.22, -0.2)` plus `SNAKE_HEAD_AT (-1.5, 0.0)`, and the extracted pupil/glint
//! centres match the same shift. The ring and dot are therefore placed in that layer space.

use super::frame::Frame;
use super::motion::Motion;
use super::shade::{INK, ink_weight};
use super::{BrushId, LayerDesc};
use rune::Color;
use rune::shape::{FillRule, Path};

/// The Snake's catalogue index (`src/data.rs` order, `BRUSH_SNAKE`).
pub const BRUSH_SNAKE: u32 = 14;
/// `const float SNAKE_EYE = 0.27;` (`:22213`).
pub const SNAKE_EYE: f32 = 0.27;
/// `const vec2 SNAKE_EYE_AT = vec2(0.22, -0.2);` (`:22213`).
pub const SNAKE_EYE_AT: [f32; 2] = [0.22, -0.2];
/// `const vec2 SNAKE_HEAD_AT = vec2(-1.5, 0.0);` (`:22213`): the port's head-layer shift.
pub const SNAKE_HEAD_AT: [f32; 2] = [-1.5, 0.0];
/// The eye centre in the port's drawn Snake layer space: `SNAKE_EYE_AT + SNAKE_HEAD_AT`.
pub const EYE_AT: [f32; 2] = [
    SNAKE_EYE_AT[0] + SNAKE_HEAD_AT[0],
    SNAKE_EYE_AT[1] + SNAKE_HEAD_AT[1],
];
/// The ring's centre radius, `SNAKE_EYE * 0.5` (`:22213`).
pub const RING_R: f32 = SNAKE_EYE * 0.5;
/// The ring's half thickness, `0.04` (`:22213`).
pub const RING_HALF: f32 = 0.04;
/// The dot's radius, `0.05` (`:22213`).
pub const DOT_R: f32 = 0.05;
/// The dot's orbit radius around the eye, `SNAKE_EYE * 0.2` (`:22213`).
pub const DOT_ORBIT: f32 = SNAKE_EYE * 0.2;
/// The spin rate, `u_time * 6.0` radians (`:22213`).
pub const SPIN_RATE: f32 = 6.0;

/// Whether the Snake's dazed eye branch replaces its pupil and glint this frame.
pub fn active(brush: BrushId, m: &Motion) -> bool {
    brush.0 == BRUSH_SNAKE && m.daze > super::daze_face::DAZE_AT
}

/// The normal eye layers the dazed Snake branch suppresses: pupil and glint.
pub fn replaces(tag: &str) -> bool {
    matches!(tag, "eye.pupil" | "eye.glint")
}

fn ink_color() -> Color {
    Color {
        r: INK.0,
        g: INK.1,
        b: INK.2,
        a: 1.0,
    }
}

fn fill(shape: &mut rune::Shape, loops: &[Vec<[f32; 2]>]) {
    let mut path = Path::new();
    for l in loops {
        path = path.polygon(l.clone());
    }
    *shape = std::mem::take(shape).fill_path_with(&path, FillRule::EvenOdd, ink_color());
}

fn circle(f: &Frame, c: [f32; 2], r: f32, n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / n as f32;
            f.at(c[0] + r * a.cos(), c[1] + r * a.sin())
        })
        .collect()
}

/// Draw the spinning ring and dot over the white eye disc (`:22213`), clipped to the shader's
/// `white = sdCircle(e, SNAKE_EYE) + inkW * 0.6` interior.
pub fn draw_eye(shape: &mut rune::Shape, f: &Frame, m: &Motion, disc: &LayerDesc) {
    let white = (SNAKE_EYE - disc.ink * ink_weight(f.body_radius())).max(0.0);
    let outer = (RING_R + RING_HALF).min(white);
    let inner = RING_R - RING_HALF;
    if outer > inner {
        fill(
            shape,
            &[circle(f, EYE_AT, outer, 40), circle(f, EYE_AT, inner, 40)],
        );
    }
    let a = m.time * SPIN_RATE;
    let dot = [
        EYE_AT[0] + DOT_ORBIT * a.cos(),
        EYE_AT[1] + DOT_ORBIT * a.sin(),
    ];
    fill(shape, &[circle(f, dot, DOT_R, 20)]);
}
