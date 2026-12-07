//! Drawing a unit into a `Shape`: its layers, in the shader's paint order, with its feet stepped
//! and its parts bent by the sway spring.
//!
//! The reference is one fragment shader painting a unit part by part: the feet, the body, the eyes,
//! the pupils, the headgear, the weapon (`c3e6031.pretty.js:22213`, `bean()`). Each part is its own
//! fill in its own colour, so `draw_layers` is a walk down the read-only layer list building one
//! `Path` per layer. Nothing is allocated per unit beyond the `Shape`'s own buffers, and nothing is
//! sorted: the file's layers are already in the shader's order.
//!
//! The walk is the shader's `footStep` at one of two phases, picked from the unit's real stride
//! phase (`v_walk.x`). A limb layer is translated by its own offset (body radii, feet frame), which
//! is exact for a bean's foot and an approximation for a beast's leg: the shader re-draws a beast's
//! leg as a taper between a fixed hip and a moving ankle, while this port translates the whole leg,
//! so the hip travels with the foot (`tools/geom/walk.ts`, `LEG_APPROX`). What a beast's leg cannot
//! show is documented there; the two bean feet are exact.
//!
//! The sway adds what the bundle adds on top: a held weapon lags and bobs, and the headgear rocks
//! (`super::motion`).

use super::frame::{Frame, layer_path};
use super::giant;
use super::motion::{self, Motion, Part};
use super::walk::Step;
use super::{BrushId, LayerDesc, Pose, WalkDesc, layers_pose, walk_of};
use crate::types::Vec2;
use rune::Color;
use rune::shape::{FillRule, LineCap, Path};

/// The offset a layer takes from the walk: its own limb's, and nothing for a part that stays put.
fn limb_shift(layer: &LayerDesc, walk: &WalkDesc, step: Step) -> (f32, f32) {
    if !walk.has || layer.limb < 0 {
        return (0.0, 0.0);
    }
    walk.offsets[step.index()][layer.limb as usize % 2]
}

/// The sway transform a layer takes: a weapon's lag and bob, a hat's rock, a Giant's eye.
fn part_of(brush: BrushId, layer: &LayerDesc, m: &Motion) -> Part {
    if brush.0 == giant::BRUSH_GIANT && layer.tag == "eye.pupil" {
        return giant::pupil_part(m);
    }
    m.part(layer.part)
}

/// The smallest a part may be drawn before it is left out, in points: about half a pixel. A pupil
/// two points across reads as an eye; one a third of a pixel across is not there at all, and a
/// crowded field of 5000 units is mostly that. The body layer is never skipped.
const MIN_PART_PX: f32 = 0.55;

/// The smallest a part's ink rim may be, in points. Below this the rim is the antialiased edge
/// itself: a rim under a third of a pixel paints nothing the fill's own edge did not.
const MIN_INK_PX: f32 = 0.3;

/// Draw a brush's layers into `shape`: `quad` points across, its feet on `feet`, turned by `facing`,
/// each layer in its own colour over `body`. `step` is the walk state; a brush with no walk ignores
/// it. `m` is the sway and face state the parts bend by.
///
/// A layer is drawn the way `inked()` paints one: the ink rim first, `rim(c)` wide, then the part's
/// own fill over it, so the rim reads as the part's edge and never grows the silhouette past the
/// loop it was inked around. The body layer, when the shader shades it, fills with `beanBody`'s
/// vertical gradient instead of one colour.
// Nine arguments is the reference's own call: a brush, its pose, where it stands, which way, how
// big, its tint, its stride and its spring. Folding them into a struct would only move the same
// fields into a struct literal at every call site, so the arity stays and clippy is told why.
#[allow(clippy::too_many_arguments)]
pub fn draw_layers(
    shape: &mut rune::Shape,
    brush: BrushId,
    pose: Pose,
    feet: Vec2,
    facing: f32,
    quad: f32,
    body: (f32, f32, f32),
    step: Step,
    m: Motion,
) {
    let layers = layers_pose(brush, pose);
    if layers.is_empty() {
        return;
    }
    let walk = walk_of(brush);
    let f = Frame::new(feet, facing, quad);
    // A part whose own extent is under half a pixel at this unit's size is not visible; the body
    // layer is always drawn, so a unit is never a hole.
    let min_extent = (MIN_PART_PX * 0.5) / f.body_radius();
    for layer in layers {
        // A layer with no triangle to fill is a point, not a part: skip before building a path.
        if layer.loops.iter().all(|l| l.pts.len() < 3) {
            continue;
        }
        if !layer.body && layer.extent < min_extent {
            continue;
        }
        let shift = limb_shift(layer, &walk, step);
        let mut path = Path::new();
        layer_path(&mut path, layer.loops, &f, shift, part_of(brush, layer, &m));
        // `inked()`'s rim, under the fill: the shader paints it first, and the fill covers all but
        // the band outside the part's own loop.
        let rim = super::shade::rim_points(layer.ink, f.body_radius());
        if rim >= MIN_INK_PX {
            let ink = super::shade::INK;
            *shape = std::mem::take(shape).stroke_path(
                &path,
                rim,
                LineCap::Round,
                Color {
                    r: ink.0,
                    g: ink.1,
                    b: ink.2,
                    a: 1.0,
                },
            );
        }
        // A charging boar's pupil is red, not ink (`:22213`); the snapshot carries no undead bit,
        // so the risen boar's milky eye cannot be told here.
        let (r, g, b) = match m.angry_eye() {
            Some(c) if brush.0 == motion::BRUSH_BOAR && layer.tag == "eye.pupil" => c,
            _ => layer.shade(body),
        };
        *shape = if layer.shade > 0.0 {
            // `beanBody`'s lit-from-above wash: white at `shade` alpha at the top edge, clear at the
            // bottom, composited over the part's own fill (which stays a flat fill of its colour).
            let grad = super::shade::shaded(layer.shade);
            std::mem::take(shape).fill_path_gradient_with(&path, FillRule::EvenOdd, grad)
        } else {
            std::mem::take(shape).fill_path_with(
                &path,
                FillRule::EvenOdd,
                Color { r, g, b, a: 1.0 },
            )
        };
    }
    // The eating maw is a Giant extra drawn over its layers (`:2435-2443`).
    if brush.0 == giant::BRUSH_GIANT {
        giant::maw(shape, &f, &m);
    }
}

/// Draw a unit: its feet on `pos`, its body above it, `quad` points across, in `pose`, stepped, and
/// bent by `m`.
///
/// The reference is the same: a unit's quad is centred `BEAN_LIFT` body radii above its feet, so the
/// point a unit occupies is where its feet are and its body rises from there.
// The same nine fields as `draw_layers`, which it forwards to: see the note there.
#[allow(clippy::too_many_arguments)]
pub fn draw_unit_pose(
    shape: &mut rune::Shape,
    brush: BrushId,
    pose: Pose,
    pos: Vec2,
    facing: f32,
    scale: f32,
    tint: (f32, f32, f32),
    step: Step,
    m: Motion,
) {
    draw_layers(shape, brush, pose, pos, facing, scale, tint, step, m);
}

/// Draw a unit at rest: `draw_unit_pose` with `Pose::Rest`, its feet planted and no sway.
#[cfg_attr(not(test), allow(dead_code))]
pub fn draw_unit(
    shape: &mut rune::Shape,
    brush: BrushId,
    pos: Vec2,
    facing: f32,
    scale: f32,
    tint: (f32, f32, f32),
) {
    draw_unit_pose(
        shape,
        brush,
        Pose::Rest,
        pos,
        facing,
        scale,
        tint,
        Step::Left,
        Motion::REST,
    );
}
