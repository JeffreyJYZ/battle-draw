//! The single-fill paths: a brush's silhouette as one even-odd compound fill, and a terrain prop.
//!
//! These are the fallbacks, not what a unit normally draws. `draw.rs`' `draw_layers` paints the
//! parts the shader paints, each in its own colour; this draws the whole outline in one colour,
//! which is what a brush with no accent table, or a test that wants a plain silhouette, needs. Both
//! build their polylines through `Frame` and `layer_path`, so the two cannot drift.

use super::draw::{Frame, layer_path};
use super::resolved_for;
use super::{BrushId, Pose};
use crate::types::Vec2;
use rune::Color;
use rune::shape::{FillRule, Path};

/// Draw a silhouette as one even-odd fill: the fallback for a brush the layer table has nothing
/// for, and what `draw_silhouette` has always meant.
#[cfg_attr(not(test), allow(dead_code))]
pub fn draw_silhouette(
    shape: &mut rune::Shape,
    brush: BrushId,
    feet: Vec2,
    facing: f32,
    quad: f32,
    color: Color,
) {
    draw_silhouette_pose(shape, brush, Pose::Rest, feet, facing, quad, color);
}

/// Draw a brush's silhouette in a pose as one fill, falling back to its resting silhouette when it
/// has no branch for `pose`. This is the single-colour path; `draw_layers` paints the parts.
pub fn draw_silhouette_pose(
    shape: &mut rune::Shape,
    brush: BrushId,
    pose: Pose,
    feet: Vec2,
    facing: f32,
    quad: f32,
    color: Color,
) {
    let Some(d) = resolved_for(brush, pose) else {
        return;
    };
    if d.loops.is_empty() {
        return;
    }
    let f = Frame::new(feet, facing, quad);
    let mut path = Path::new();
    layer_path(&mut path, d.loops, &f, (0.0, 0.0));
    *shape = std::mem::take(shape).fill_path_with(&path, FillRule::EvenOdd, color);
}

/// Draw a terrain prop: centred on `pos` (a footprint's centre, not a unit's feet), `quad` points
/// across, in the layer's own colour.
///
/// A ground layer draws the mask its shader samples (a wall ridge, a water band, an ice sheet),
/// which is the resting silhouette the generator wrote for it (`tools/geom/masks.ts`): the wall's
/// red channel is its solid ridge with the 7 px face and 4 px shadow left to shading, the water's
/// band is its coverage with the depth ramp left to shading, and the ice's sheet carries its own
/// chip as a hole.
pub fn draw_terrain(shape: &mut rune::Shape, brush: BrushId, pos: Vec2, scale: f32, color: Color) {
    let d = super::desc(brush);
    if d.loops.is_empty() {
        return;
    }
    let r = scale.max(0.5) / 6.0;
    // Centre the shape on the footprint: its own vertical middle, not its feet.
    let (mut top, mut bottom) = (f32::MAX, f32::MIN);
    for l in d.loops {
        for &(_, y) in l.pts {
            top = top.min(y);
            bottom = bottom.max(y);
        }
    }
    let mid = (top + bottom) * 0.5;
    let f = Frame::new(
        Vec2 {
            x: pos.x,
            y: pos.y - mid * r,
        },
        0.0,
        scale,
    );
    let mut path = Path::new();
    layer_path(&mut path, d.loops, &f, (0.0, 0.0));
    *shape = std::mem::take(shape).fill_path_with(&path, FillRule::EvenOdd, color);
}
