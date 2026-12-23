//! Drawing a unit into a `Shape`: its layers, in the shader's paint order, with its feet stepped
//! and its parts bent by the sway spring.
//!
//! The reference is one fragment shader painting a unit part by part: the feet, the body, the eyes,
//! the pupils, the headgear, the weapon (`c3e6031.pretty.js:22213`, `bean()`). Each part is its own
//! fill in its own colour, so `draw_layers` is a walk down the read-only layer list building one
//! `Path` per layer. Nothing is allocated per unit beyond the `Shape`'s own buffers, and nothing is
//! sorted: the file's layers are already in the shader's order.
//!
//! The walk is the shader's `footStep`, read at the unit's real stride phase (`v_walk.x`). A bean's
//! foot is a rigid offset of its own limb, which is exact; a beast's leg is redrawn as a taper
//! from its fixed hip to the moving ankle (`legs.rs`), not translated whole.
//!
//! The sway adds what the bundle adds on top: a held weapon lags and bobs, and the headgear rocks
//! (`super::motion`).

use super::frame::{BODY_LIFT, BRUSH_SLIME, Frame, MIN_INK_PX, MIN_PART_PX};
#[path = "draw_unit.rs"]
mod draw_unit;
use super::giant;
use super::motion::{self, Motion};
use super::walk::{Step, limb_shift};
use super::{BrushId, Pose, layers_pose, walk_of};
use crate::types::Vec2;
pub use draw_unit::*;
use rune::Color;
use rune::shape::{FillRule, LineCap};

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
    // A furry beast whose fur was burnt off is drawn towards NAKED_SKIN (`:22213`): the shader
    // passes `naked` to the Boar and the Cheetah only, and a false flag is the identity.
    let body = if matches!(brush.0, motion::BRUSH_BOAR | motion::BRUSH_CHEETAH) {
        super::shade::naked_tone(body, m.naked, m.undead)
    } else {
        body
    };
    // A leaping unit is drawn above its feet by the published arc height (`:24300-24305`), and a
    // Slime's body is jelly: its top lags its base by `SLIME_WOBBLE * sway` (`:22213`).
    let feet = Vec2 {
        x: feet.x,
        y: feet.y - m.hop_lift - BODY_LIFT * quad.max(0.5) / 6.0 * m.march_dip,
    };
    let mut f = Frame::new(feet, facing, quad * (1.0 - m.march_dip));
    if brush.0 == BRUSH_SLIME {
        f = f.jelly(m.sway).squash(m.squash);
        f = f.slime_gait(m.walk_phase, m.stride);
    }
    f = f.duck(m.duck).hit_squash(m.squash_a);
    // The unit's whole turn, `Jt` about the feet after its mirror and squash (`:22207`, `:26249`).
    f = f.turn(m.unit_turn());
    // The Dragon's leap pose: its far wing behind the layers, its near wing and jaws over them.
    super::dragon::behind(shape, brush, &f, &m, body);
    // A part under half a pixel here is invisible; the body layer is always drawn, never a hole.
    let min_extent = (MIN_PART_PX * 0.5) / f.body_radius();
    let dazed = m.daze > super::daze_face::DAZE_AT;
    let snake_dazed = super::snake_eye::active(brush, &m);
    // A skeleton's rib cage: read as the body's fill, so the paint under each gap is really gone.
    let cage = m
        .skeletal
        .then(|| super::skeleton::cage_of(layers))
        .flatten();
    // The bundle's eye close: `shut = duck`, overridden open by daze (`:22213`).
    let closed = m.duck.clamp(0.0, 1.0);
    for layer in layers {
        // The hatless layer filter lives beside this walk in `layer_rules.rs`.
        if super::layer_rules::hatless_hides(layer, &m) {
            continue;
        }
        // The shader draws these inside `if (skeletal)` (`:22213`).
        if layer.skeletal && (!m.skeletal || layer.tag == super::skeleton::CAGE_TAG) {
            continue;
        }
        // A layer with no triangle to fill is a point, not a part: skip before building a path.
        if layer.loops.iter().all(|l| l.pts.len() < 3) {
            continue;
        }
        if !layer.body && layer.extent < min_extent && !layer.skeletal {
            continue;
        }
        // Risen overlays paint inside `if (undead)`; a raised beast's pupil is skipped because
        // only `beanFace` reads `skeletal` for eyes, and beasts never call it (`:22213`).
        if (layer.undead && !m.undead) || (m.undead && m.skeletal && layer.tag == "eye.pupil") {
            continue;
        }
        let is_eye =
            layer.tag == "eye" || layer.tag == "rider.eye" || layer.tag.starts_with("eye.");
        if snake_dazed && super::snake_eye::replaces(layer.tag) {
            continue;
        }
        let closed = super::daze_face::closed(layer.tag, dazed, closed);
        if is_eye && closed > 0.75 {
            super::eye_close::shut_segments(shape, layer, &f);
            continue;
        }
        if dazed && (layer.tag == "pupil" || layer.tag == "rider.pupil") {
            super::daze_face::face(shape, brush, layers, &f, &m);
            continue;
        }
        let eye_scale = if is_eye { 1.0 - closed } else { 1.0 };
        let part = super::layer_rules::part_of(brush, layer, &m);
        let shift = limb_shift(layer, &walk, step, &m);
        let path = super::dragon::layer_path(brush, layer, &f, shift, part, &m, &walk, eye_scale);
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
        // The body, and its lit-from-above wash, fill the cage when the bones show; a skeleton's
        // pupil is the shader's pinprick instead of the living pupil.
        let fill =
            super::skeleton::body_fill(&m, layers, cage, layer, &f, shift, part).unwrap_or(path);
        // `skeleton::eye_colour` scopes SOCKET/NECRO_EYE to bean faces; a risen unit's other eye
        // is the shader's milky white (`:22213`) and a charging boar's pupil is red, never risen.
        let (r, g, b) = if let Some(c) = super::skeleton::eye_colour(&m, layer.tag) {
            c
        } else {
            match m.undead_eye() {
                Some(c) if layer.tag == "eye" || layer.tag == "eye.disc" => c,
                _ => match m.angry_eye() {
                    Some(c) if brush.0 == motion::BRUSH_BOAR && layer.tag == "eye.pupil" => c,
                    _ => layer.shade(body),
                },
            }
        };
        *shape = if layer.shade > 0.0 {
            // `beanBody`'s lit-from-above wash: white at `shade` alpha at the top edge, clear at the
            // bottom, composited over the part's own fill (which stays a flat fill of its colour).
            let grad = super::shade::shaded(layer.shade);
            std::mem::take(shape).fill_path_gradient_with(&fill, FillRule::EvenOdd, grad)
        } else {
            std::mem::take(shape).fill_path_with(
                &fill,
                FillRule::EvenOdd,
                Color { r, g, b, a: 1.0 },
            )
        };
        if snake_dazed && layer.tag == "eye.disc" {
            super::snake_eye::draw_eye(shape, &f, &m, layer);
        }
    }
    // The heavy eye lid is the last paint of the Snake head's eye block (`:22213`), over
    // the pupil/glint or the daze ring/dot and under `moodMarks` below.
    if brush.0 == super::snake_eye::BRUSH_SNAKE {
        super::snake_lid::draw(shape, &f, body);
    }
    super::dragon::front(shape, brush, &f, &m, body);
    // The face's mood marks come after the whole unit, as the shader's `moodMarks` does at the
    // end of `bean()` (`c3e6031.pretty.js:22213`), and before the Giant extras drawn outside it.
    super::mood_marks::draw(shape, &f, &m, brush);
    // The eating maw is a Giant extra drawn over its layers (`:2435-2443`), then the arm its
    // hoist/throw pose moves (`more.z`) and the tree club it carries (`more.w`).
    if brush.0 == giant::BRUSH_GIANT {
        giant::maw(shape, &f, &m);
        super::giant_hoist::arm(shape, &f, &m, body);
        super::giant_club::club(shape, &f, &m);
    }
}
