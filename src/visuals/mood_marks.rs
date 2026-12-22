//! The face's mood: the bundle's `moodMarks` overlay and the `beanFace` eye sizing it shares.
//!
//! `moodMarks(acc, g, at, mood, daze, aa)` (`c3e6031.pretty.js:22213`) draws a sweat drop while
//! frightened (`mood > 0.5`), a throbbing anger mark while angry (`mood < -0.5`) and three
//! circling stars while dazed (`daze > 0.2`). This port publishes no daze channel (`v_pose.z` is
//! absent from `SnapMotion`), so the stars are not drawn; the other two are exact
//! (`mood_marks_draw.rs`).
//!
//! `beanFace` (`:22213`) sizes a face's eye white `(rr, h)` and pupil `(pr, min(pr, h*0.8))`:
//! `rr = 0.3*s*(1 + 0.25*scared)`, `h = rr*(1 - min(0.7, squint*(1 - scared) + 0.4*angry))`,
//! `pr = rr*(0.5 - 0.28*scared)`, with `scared = max(mood, 0)` and `angry = max(-mood, 0)`. The
//! extracted geometry is the rest branch (all zero), where the pupil is a circle of radius `rr/2`,
//! so every ratio below is read from the layer's own drawn radius and no `rr` is published.
//! `squint` is a per-call constant this port does not carry, so it is taken as 0 (the default;
//! a Cavalry rider's 0.15 and a masked Ninja's 0.3 are the two exceptions).

use super::LayerDesc;
use super::PartKind;
use super::frame::Part;
use super::motion::Motion;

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

/// The `beanFace` transform a face layer takes, or `None` when it is the rest draw.
///
/// The eye white grows to `(rr, h)` and the pupil to `(pr, min(pr, h*0.8))`, shifted to
/// `c + (rr*0.35, sin(aim)*h*0.35)` (`:22213`). With the rest geometry's radius `r0 = rr/2`, the
/// pupil's x offset from `c` is `0.7*r0` at rest, so the shift and the two scales need only `r0`.
pub fn face_part(layer: &LayerDesc, m: &Motion) -> Option<Part> {
    if !matches!(layer.part, PartKind::Still) {
        return None;
    }
    let scared = m.mood.max(0.0);
    let angry = (-m.mood).max(0.0);
    if scared == 0.0 && angry == 0.0 && m.aim == 0.0 {
        return None;
    }
    let (c, r0) = disc(layer)?;
    let rr = 1.0 + 0.25 * scared;
    let h = 1.0 - (0.4 * angry).min(0.7);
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
