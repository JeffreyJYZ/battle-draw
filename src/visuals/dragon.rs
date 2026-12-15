//! The Dragon's leap pose: the five `at()` channels, drawn as `dragonBean` shapes them.
//!
//! `at(t, i)` (`c3e6031.pretty.js:2035-2070`) shapes a Dragon's pose once per unit: `wings` how
//! far they are out (`o`), `flap` whether it is beating (`n ? 1 : 0`), `jaws` (`r`), `tail` (`c`)
//! and `head` (`Q`, the turn it aims). `SnapMotion` publishes the five
//! (`src/sim/snapshot_motion.rs`); the field hands them to [`Motion::dragon`] and this module
//! draws them where `dragonBean` (`:22213`) reads them:
//!
//! - `dragonWing`: the membrane fanned from the wrist to three finger tips and the root,
//!   scalloped between them, with the arm and finger bones and a claw (`dragon_wing.rs`).
//! - The beat: a `DRAGON_FLAP`-second cycle, the downstroke `DRAGON_DOWNSTROKE` of it, the wing
//!   folding `DRAGON_FOLD` at the wrist on the upstroke and the body lifted `DRAGON_LIFT` by the
//!   downstroke. Each Dragon starts its cycle at its own seed (`dragon_beat.rs`).
//! - The jaws: `gape = 0.55 * jaws` about `DRAGON_HINGE`, the mouth cut see-through from the
//!   layer fills with a tongue, jaw and teeth painted inside it (`dragon_jaw.rs`).
//! - The tail: `tswing = sin(tail * PI)` shortens it by `(1 - 0.35*tswing)` and lifts it by
//!   `-0.9*tswing*s²`; the head follows the `n2` chain and turns by `-0.15*jaws + pitch`
//!   (`dragon_warp.rs`).
//!
//! The wing is drawn in every state (`dragonBean` calls `dragonWing` unconditionally): at
//! rest `open` is 0, so it lies folded along the back. Every other channel at rest draws
//! nothing here, so the rest of the silhouette stays the geometry file's own.

#[path = "dragon_beat.rs"]
mod beat;
#[path = "dragon_jaw.rs"]
mod jaw;
#[path = "dragon_warp.rs"]
mod warp;
#[path = "dragon_wing.rs"]
mod wing;

pub use beat::Leap;
#[cfg(test)]
pub(crate) use jaw::{TIP_U, mouth_loop};
pub use warp::*;

use super::motion::Motion;
use super::{BrushId, LayerDesc, WalkDesc};
use rune::shape::{FillRule, Path};

/// The Dragon's catalogue index (`src/data.rs` order).
pub const BRUSH_DRAGON: u32 = 20;

/// A Dragon's head drawn this much bigger than the rest of it (`DRAGON_HEAD`, `:22213`).
pub const DRAGON_HEAD: f32 = 1.35;
/// Its neck bending this much of its head's pitch (`DRAGON_NECK`, `:22213`).
pub const DRAGON_NECK: f32 = 0.55;
/// Its lower jaw hinged here, at the back of its mouth, in its head's frame (`:22213`).
pub const DRAGON_HINGE: [f32; 2] = [0.0, 0.17];
/// One wingbeat every this many seconds (`DRAGON_FLAP`, `:22213`).
pub const DRAGON_FLAP: f32 = 0.95;
/// The downstroke's share of the beat (`DRAGON_DOWNSTROKE`, `:22213`).
pub const DRAGON_DOWNSTROKE: f32 = 0.4;
/// The wing turned to here at the top of the upstroke (`DRAGON_WING_UP`, `:22213`).
pub const DRAGON_WING_UP: f32 = 0.3;
/// ...and swept down and back to here at the bottom of the downstroke (`:22213`).
pub const DRAGON_WING_DOWN: f32 = -1.5;
/// How far the wing folds at the wrist on the upstroke (`DRAGON_FOLD`, `:22213`).
pub const DRAGON_FOLD: f32 = 0.45;
/// How far a downstroke lifts the body, in body radii (`DRAGON_LIFT`, `:22213`).
pub const DRAGON_LIFT: f32 = 0.14;
/// The shoulder both wings hang from, in body radii (`:22213`, `dragonBean`).
pub const DRAGON_SHOULDER: [f32; 2] = [0.15, -1.62];

/// The five `at()` channels for one Dragon, 0 at rest (`SnapMotion::dragon_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragonPose {
    pub wings: f32,
    pub flap: f32,
    pub jaws: f32,
    pub tail: f32,
    pub head: f32,
}

impl DragonPose {
    /// A Dragon at rest: every channel 0, so its wing lies folded and nothing else is drawn.
    pub const REST: DragonPose = DragonPose {
        wings: 0.0,
        flap: 0.0,
        jaws: 0.0,
        tail: 0.0,
        head: 0.0,
    };

    /// Whether every channel is at rest.
    pub fn at_rest(&self) -> bool {
        *self == DragonPose::REST
    }
}

/// The shader's `smoothstep` (`:22213`).
pub(super) fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The shader's `rot(p, a) = (c*x + s*y, -s*x + c*y)` (`:22213`) about the origin, with `a`'s
/// sine and cosine already taken so a loop over one angle's points reuses them.
pub(super) fn turn_sc(p: [f32; 2], s: f32, c: f32) -> [f32; 2] {
    [c * p[0] + s * p[1], -s * p[0] + c * p[1]]
}

/// The far wing, behind the unit's layers: drawn in every state, folded at rest.
pub(crate) fn behind(
    shape: &mut rune::Shape,
    brush: BrushId,
    f: &super::frame::Frame,
    m: &Motion,
    body: Colour,
) {
    if brush.0 != BRUSH_DRAGON {
        return;
    }
    let leap = Leap::new(m.dragon, m.time, m.dart_seed);
    wing::draw(shape, f, &leap, body, true);
}

/// The near wing, then the open jaws, over the unit's layers. The wing is drawn in every
/// state, folded at rest; the jaws only while the pose is live.
pub(crate) fn front(
    shape: &mut rune::Shape,
    brush: BrushId,
    f: &super::frame::Frame,
    m: &Motion,
    body: Colour,
) {
    if brush.0 != BRUSH_DRAGON {
        return;
    }
    let leap = Leap::new(m.dragon, m.time, m.dart_seed);
    wing::draw(shape, f, &leap, body, false);
    if !m.dragon.at_rest() {
        jaw::draw(shape, f, &leap, body);
    }
}

/// A colour tuple, the shape of `LayerDesc::color`.
pub type Colour = (f32, f32, f32);

/// Mix two colours, the shader's `mix(vec3, vec3, t)`.
pub(super) fn blend(a: Colour, b: Colour, t: f32) -> Colour {
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}

/// Fill one polygon with a flat colour.
pub(super) fn fill(shape: &mut rune::Shape, pts: Vec<[f32; 2]>, c: Colour) {
    if pts.len() < 3 {
        return;
    }
    let path = Path::new().polygon(pts);
    *shape = std::mem::take(shape).fill_path_with(
        &path,
        FillRule::NonZero,
        rune::Color {
            r: c.0,
            g: c.1,
            b: c.2,
            a: 1.0,
        },
    );
}

/// Ink a polygon's rim, the way a layer's own `ink` is drawn: a round stroke under its fill,
/// `OL_BASE` body radii wide before the unit's `INKW`.
pub(super) fn rim(shape: &mut rune::Shape, pts: &[[f32; 2]], f: &super::frame::Frame) {
    let w = super::shade::rim_points(super::shade::OL_BASE, f.body_radius());
    if w < super::frame::MIN_INK_PX || pts.len() < 3 {
        return;
    }
    let path = Path::new().polygon(pts.to_vec());
    let ink = super::shade::INK;
    *shape = std::mem::take(shape).stroke_path(
        &path,
        w,
        rune::shape::LineCap::Round,
        rune::Color {
            r: ink.0,
            g: ink.1,
            b: ink.2,
            a: 1.0,
        },
    );
}
