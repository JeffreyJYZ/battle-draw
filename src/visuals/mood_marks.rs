//! The face's mood: the bundle's `moodMarks` overlay and the `beanFace` eye sizing it shares.
//!
//! `moodMarks(acc, g, at, mood, daze, aa)` (`c3e6031.pretty.js:22213`) draws a sweat drop while
//! frightened (`mood > 0.5`), a throbbing anger mark while angry (`mood < -0.5`) and three
//! circling stars while dazed (`daze > 0.2`, [`super::daze_star`]); the stars take precedence
//! over the sweat, as the shader's `if/else` does, while the anger mark is a separate `if`.
//!
//! `beanFace` (`:22213`) sizes a face's eye white `(rr, h)` and pupil `(pr, min(pr, h*0.8))`:
//! `rr = 0.3*s*(1 + 0.25*scared)`, `h = rr*(1 - min(0.7, squint*(1 - scared) + 0.4*angry))`,
//! `pr = rr*(0.5 - 0.28*scared)`, with `scared = max(mood, 0)` and `angry = max(-mood, 0)`. The
//! extracted geometry is the rest branch (all zero), where the pupil is a circle of radius `rr/2`,
//! so every ratio below is read from the layer's own drawn radius and no `rr` is published.
//! `squint` is a per-brush constant, read by [`squint`]: the Sniper 0.4, the Roman 0.25, a masked
//! Ninja 0.3 and the Cavalry rider 0.15, else 0. A daze above 0.2 overrides a shut eye open and
//! swaps the pupil for spinning rings ([`super::daze_face`]).

use super::LayerDesc;
use super::PartKind;
use super::frame::Part;
use super::motion::Motion;
use crate::types::BrushId;

#[path = "mood_marks_draw.rs"]
mod marks;
pub use marks::draw;

/// The sweat drop's anchor, `vec2(0.95, -2.13)` (`:22213`), body radii from the feet.
pub const SWEAT_AT: [f32; 2] = [0.95, -2.13];
/// Its colour, `vec3(0.5, 0.78, 1.0)` (`:22213`).
pub const SWEAT_COLOR: (f32, f32, f32) = (0.5, 0.78, 1.0);
/// The anger mark's anchor, `vec2(0.72, -2.58)` (`:22213`).
pub const ANGER_AT: [f32; 2] = [0.72, -2.58];
/// Its colour, `vec3(0.88, 0.19, 0.16)` (`:22213`).
pub const ANGER_COLOR: (f32, f32, f32) = (0.88, 0.19, 0.16);
/// The sweat drop's ink width, `0.06` body radii (`:22213`); the anger mark is painted, no ink.
pub const MARK_INK: f32 = 0.06;
/// The anger stroke's thickness, `0.055` body radii (`:22213`).
pub const ANGER_THICK: f32 = 0.055;
/// The mood a mark needs: `mood > 0.5` sweats, `mood < -0.5` fumes (`:22213`).
pub const MARK_AT: f32 = 0.5;
/// The anger mark's corner lengths, `vec2(0.07, 0.23)` to `vec2(0.23, 0.07)` (`:22213`).
pub const ANGER_INNER: [f32; 2] = [0.07, 0.23];
pub const ANGER_OUTER: [f32; 2] = [0.23, 0.07];
/// How fast the anger mark throbs, `1 + 0.12*sin(u_time*10)` (`:22213`).
pub const ANGER_RATE: f32 = 10.0;
pub const ANGER_SWELL: f32 = 0.12;
/// How fast the sweat drop slides, `fract(u_time*1.5)*0.4` (`:22213`).
pub const SWEAT_RATE: f32 = 1.5;
pub const SWEAT_FALL: f32 = 0.4;
/// `const float SNAKE_SLIM = 0.551;` (`:22213`).
pub const SNAKE_SLIM: f32 = 0.551;
/// `const float SNAKE_HEAD_SCALE = 2.3;` (`:22213`).
pub const SNAKE_HEAD_SCALE: f32 = 2.3;
/// The Snake `moodMarks` layer scale, `1 / (SNAKE_SLIM * SNAKE_HEAD_SCALE)` (`:22213`).
pub const SNAKE_MARK_SCALE: f32 = 1.0 / (SNAKE_SLIM * SNAKE_HEAD_SCALE);
/// The Snake `moodMarks` `at` in drawn layer coordinates (`:22213`); see [`head_offset`].
pub const SNAKE_MARK_AT: [f32; 2] = [
    super::snake_eye::SNAKE_HEAD_AT[0],
    super::snake_eye::SNAKE_HEAD_AT[1] - 0.5 + 2.45 * SNAKE_MARK_SCALE,
];

/// The centre and mean radius of a layer's drawn loops.
pub(crate) fn disc(layer: &LayerDesc) -> Option<([f32; 2], f32)> {
    let (mut x0, mut x1) = (f32::MAX, f32::MIN);
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for l in layer.loops {
        for &(x, y) in l.pts {
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some((
        [0.5 * (x0 + x1), 0.5 * (y0 + y1)],
        0.25 * ((x1 - x0) + (y1 - y0)),
    ))
}

/// The `squint` a brush's `beanFace` call passes (`:22213`), or 0.
///
/// The generic bean face reads `shape == 6 ? 0.4 : shape == 7 ? 0.25 : 0.0`, which is the Sniper
/// and the Roman; a masked Ninja is then set to `0.3` (living only, `shape == 46 && !undead`),
/// and the Cavalry rider is drawn with `0.15`. The horse's own face is not a bean face.
pub fn squint(brush: BrushId, undead: bool) -> f32 {
    match brush.0 {
        2 => 0.4,            // Sniper, shape 6
        3 => 0.25,           // Roman, shape 7
        6 => 0.15,           // Cavalry rider
        7 if !undead => 0.3, // a masked Ninja, shape 46
        _ => 0.0,
    }
}

/// The `at` head offset a beast's `moodMarks(acc, g, at, ...)` call passes (`:22213`).
///
/// The Ape's is `vec2(1.0, mix(0.25, 1.15, lying))`, and `lying` is `v_spring.y`, which the
/// bundle writes `0` for every unit (`c3e6031.pretty.js:26412`, `Y[he + 21] = 0`): the standing
/// value `0.25` is exact, not an approximation. Every other caller's `at` is a constant.
///
/// The Snake's head branch (`:22213`) computes `g = q * SNAKE_SLIM` and `at = (SNAKE_HEAD_AT +
/// vec2(0.0, -0.5) * SNAKE_HEAD_SCALE) * SNAKE_SLIM + vec2(0.0, 2.45)`, calling `moodMarks` only
/// inside `dazed > 0.2` with mood `0.0`. The port draws the Snake head in the shader's `hq` frame
/// shifted by `SNAKE_HEAD_AT` (`snake_eye.rs`): `q = g / SNAKE_SLIM`,
/// `hq = (q - SNAKE_HEAD_AT) / SNAKE_HEAD_SCALE`, `p = hq + SNAKE_HEAD_AT`, giving
/// [`SNAKE_MARK_AT`] and the [`SNAKE_MARK_SCALE`] that scales every `moodMarks` offset and radius.
pub fn head_offset(brush: BrushId) -> [f32; 2] {
    match brush.0 {
        8 => [0.0, 0.62],   // Boar
        9 => [0.3, 0.62],   // Rat
        10 => [0.2, 0.62],  // Ant
        11 => [1.0, 0.25],  // Ape, standing
        12 => [0.85, 0.25], // Alligator
        14 => SNAKE_MARK_AT,
        15 => [0.9, 0.5],   // Cheetah
        17 => [0.0, 1.05],  // Slime
        19 => [0.44, -0.8], // Giant
        20 => [1.6, -0.2],  // Dragon
        _ => [0.0, 0.0],
    }
}

/// The `beanFace` transform a face layer takes, or `None` when it is the rest draw.
///
/// The eye white grows to `(rr, h)` and the pupil to `(pr, min(pr, h*0.8))`, shifted to
/// `c + (rr*0.35, sin(aim)*h*0.35)` (`:22213`). With the rest geometry's radius `r0 = rr/2`, the
/// pupil's x offset from `c` is `0.7*r0` at rest, so the shift and the two scales need only `r0`.
/// `h = rr*(1 - min(0.7, squint*(1 - scared) + 0.4*angry))`, so a squinting brush's eye is shorter
/// even at rest.
pub fn face_part(brush: BrushId, layer: &LayerDesc, m: &Motion) -> Option<Part> {
    if !matches!(layer.part, PartKind::Still) {
        return None;
    }
    let scared = m.mood.max(0.0);
    let angry = (-m.mood).max(0.0);
    let squint = squint(brush, m.undead);
    if scared == 0.0 && angry == 0.0 && m.aim == 0.0 && squint == 0.0 {
        return None;
    }
    let (c, r0) = disc(layer)?;
    let rr = 1.0 + 0.25 * scared;
    let h = 1.0 - (squint * (1.0 - scared) + 0.4 * angry).min(0.7);
    match layer.tag {
        "eye" | "rider.eye" => Some(Part {
            scale: Some((c, [rr, rr * h])),
            ..Part::STILL
        }),
        "pupil" | "rider.pupil" => Some(Part {
            shift: (0.7 * r0 * (rr - 1.0), 0.7 * r0 * rr * h * m.aim.sin()),
            scale: Some((
                c,
                [
                    rr * (1.0 - 0.56 * scared),
                    (2.0 * rr * (0.5 - 0.28 * scared)).min(2.0 * rr * h * 0.8),
                ],
            )),
            ..Part::STILL
        }),
        _ => None,
    }
}
