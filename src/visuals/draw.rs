//! Drawing a unit into a `Shape`: its layers, in the shader's paint order, with its feet stepped.
//!
//! The reference is one fragment shader painting a unit part by part: the feet, the body, the eyes,
//! the pupils, the headgear, the weapon (`c3e6031.pretty.js:22213`, `bean()`). Each part is its own
//! fill in its own colour, so `draw_unit_in` is a walk down the read-only layer list building one
//! `Path` per layer. Nothing is allocated per unit beyond the `Shape`'s own buffers, and nothing is
//! sorted: the file's layers are already in the shader's order.
//!
//! The walk is the shader's `footStep` at one of two phases. A limb layer is translated by its own
//! offset (body radii, feet frame), which is exact for a bean's foot and an approximation for a
//! beast's leg (see `tools/geom/walk.ts`).

use super::shade;
use super::walk::Step;
use super::{BrushId, LayerDesc, Loop, Pose, WalkDesc, layers_pose, walk_of};
use crate::types::Vec2;
use rune::Color;
use rune::shape::{FillRule, LineCap, Path};

/// Where a unit's feet frame starts: `pos` is its feet, and a layer's coordinates are body radii up
/// from there.
pub(crate) struct Frame {
    feet: Vec2,
    /// One body radius in points: the reference's quad spans ±3 radii, so `quad / 6`.
    r: f32,
    /// The facing's cosine and sine, so each point is one multiply and one add.
    cf: f32,
    sf: f32,
}

impl Frame {
    pub(crate) fn new(feet: Vec2, facing: f32, quad: f32) -> Frame {
        Frame {
            feet,
            r: quad.max(0.5) / 6.0,
            cf: facing.cos(),
            sf: facing.sin(),
        }
    }

    /// One body radius in points, `quad / 6`: the scale an ink width is measured at.
    pub(crate) fn body_radius(&self) -> f32 {
        self.r
    }

    /// One point of a layer, in body radii, taken into the field.
    pub(crate) fn at(&self, x: f32, y: f32) -> [f32; 2] {
        let u = x * self.r;
        let v = y * self.r;
        [
            self.feet.x + u * self.cf - v * self.sf,
            self.feet.y + u * self.sf + v * self.cf,
        ]
    }
}

/// Build `path` from one layer's loops, every loop of the layer in one compound path so its even-odd
/// rule cuts a real hole (the ice sheet's chip) and no two loops double-blend.
pub(crate) fn layer_path(path: &mut Path, loops: &[Loop], f: &Frame, shift: (f32, f32)) {
    for l in loops {
        // One allocation of the exact size per loop: `move_to`/`line_to` grow the point list
        // geometrically, so a 65-point body reallocates and copies its points seven times.
        let mut pts = Vec::with_capacity(l.pts.len());
        for &(px, py) in l.pts {
            pts.push(f.at(px + shift.0, py + shift.1));
        }
        if pts.len() >= 3 {
            *path = std::mem::take(path).polygon(pts);
        }
    }
}

/// The offset a layer takes from the walk: its own limb's, and nothing for a part that stays put.
fn limb_shift(layer: &LayerDesc, walk: &WalkDesc, step: Step) -> (f32, f32) {
    if !walk.has || layer.limb < 0 {
        return (0.0, 0.0);
    }
    walk.offsets[step.index()][layer.limb as usize % 2]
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
/// it.
///
/// A layer is drawn the way `inked()` paints one: the ink rim first, `rim(c)` wide, then the part's
/// own fill over it, so the rim reads as the part's edge and never grows the silhouette past the
/// loop it was inked around. The body layer, when the shader shades it, fills with `beanBody`'s
/// vertical gradient instead of one colour.
// Eight arguments is the reference's own call: a brush, its pose, where it stands, which way, how
// big, its tint and its stride. Folding them into a struct would only move the same seven fields
// into a struct literal at every call site, so the arity stays and clippy is told why.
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
) {
    let layers = layers_pose(brush, pose);
    if layers.is_empty() {
        return;
    }
    let walk = walk_of(brush);
    let f = Frame::new(feet, facing, quad);
    // A part whose own extent is under half a pixel at this unit's size is not visible; the body
    // layer is always drawn, so a unit is never a hole.
    let min_extent = (MIN_PART_PX * 0.5) / f.r;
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
        layer_path(&mut path, layer.loops, &f, shift);
        // `inked()`'s rim, under the fill: the shader paints it first, and the fill covers all but
        // the band outside the part's own loop.
        let rim = shade::rim_points(layer.ink, f.r);
        if rim >= MIN_INK_PX {
            let ink = shade::INK;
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
        let (r, g, b) = layer.shade(body);
        *shape = if layer.shade > 0.0 {
            // `beanBody`'s lit-from-above wash: white at `shade` alpha at the top edge, clear at the
            // bottom, composited over the part's own fill (which stays a flat fill of its colour).
            let grad = shade::shaded(layer.shade);
            std::mem::take(shape).fill_path_gradient_with(&path, FillRule::EvenOdd, grad)
        } else {
            std::mem::take(shape).fill_path_with(
                &path,
                FillRule::EvenOdd,
                Color { r, g, b, a: 1.0 },
            )
        };
    }
}

/// Draw a unit: its feet on `pos`, its body above it, `quad` points across, in `pose`, stepped.
///
/// The reference is the same: a unit's quad is centred `BEAN_LIFT` body radii above its feet, so the
/// point a unit occupies is where its feet are and its body rises from there.
// The same seven fields as `draw_layers`, which it forwards to: see the note there.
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
) {
    draw_layers(shape, brush, pose, pos, facing, scale, tint, step);
}

/// Draw a unit at rest: `draw_unit_pose` with `Pose::Rest` and its feet planted.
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
    );
}
