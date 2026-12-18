//! The single-fill paths: a brush's silhouette as one even-odd compound fill, and a terrain prop.
//!
//! These are the fallbacks, not what a unit normally draws. `draw.rs`' `draw_layers` paints the
//! parts the shader paints, each in its own colour; this draws the whole outline in one colour,
//! which is what a brush with no accent table, or a test that wants a plain silhouette, needs. Both
//! build their polylines through `Frame` and `layer_path`, so the two cannot drift.

use super::frame::Part;
use super::frame::{Frame, layer_path};
use super::motion::Motion;
use super::resolved_for;
use super::walk::Step;
use super::{BrushId, Pose, draw_unit_pose};
use crate::types::Vec2;
use rune::Color;
use rune::shape::{FillRule, Gradient, Path};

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
    layer_path(&mut path, d.loops, &f, (0.0, 0.0), Part::STILL, 1.0);
    *shape = std::mem::take(shape).fill_path_with(&path, FillRule::EvenOdd, color);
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

/// The frame a terrain prop's mask is drawn in: centred on `pos` (a footprint's centre, not a
/// unit's feet), its own vertical middle on `pos`, `scale / 6` points per mask radius.
pub(crate) fn terrain_frame(brush: BrushId, pos: Vec2, scale: f32) -> Frame {
    let d = super::desc(brush);
    let r = scale.max(0.5) / 6.0;
    let (mut top, mut bottom) = (f32::MAX, f32::MIN);
    for l in d.loops {
        for &(_, y) in l.pts {
            top = top.min(y);
            bottom = bottom.max(y);
        }
    }
    let mid = if top <= bottom {
        (top + bottom) * 0.5
    } else {
        0.0
    };
    Frame::new(
        Vec2 {
            x: pos.x,
            y: pos.y - mid * r,
        },
        0.0,
        scale,
    )
}

/// The mask's loops in field points: what [`draw_terrain`] fills, for a caller that has to clip
/// its own shading to the same outline. It walks the same frame as the fill, so the two cannot
/// drift.
pub fn terrain_outline(brush: BrushId, pos: Vec2, scale: f32) -> Vec<Vec<[f32; 2]>> {
    let d = super::desc(brush);
    if d.loops.is_empty() {
        return Vec::new();
    }
    let f = terrain_frame(brush, pos, scale);
    d.loops
        .iter()
        .map(|l| l.pts.iter().map(|&(x, y)| f.at(x, y)).collect())
        .collect()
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
    let f = terrain_frame(brush, pos, scale);
    let mut path = Path::new();
    layer_path(&mut path, d.loops, &f, (0.0, 0.0), Part::STILL, 1.0);
    *shape = std::mem::take(shape).fill_path_with(&path, FillRule::EvenOdd, color);
}

/// Draw a terrain prop with extra contours folded into the same even-odd fill, so each one cuts
/// a hole where it lies inside the mask (a damaged wall's knocked-out chips).
pub fn draw_terrain_cut(
    shape: &mut rune::Shape,
    brush: BrushId,
    pos: Vec2,
    scale: f32,
    color: Color,
    holes: &[Vec<[f32; 2]>],
) {
    let d = super::desc(brush);
    if d.loops.is_empty() {
        return;
    }
    let f = terrain_frame(brush, pos, scale);
    let mut path = Path::new();
    layer_path(&mut path, d.loops, &f, (0.0, 0.0), Part::STILL, 1.0);
    for hole in holes {
        if hole.len() >= 3 {
            path = std::mem::take(&mut path).polygon(hole.clone());
        }
    }
    *shape = std::mem::take(shape).fill_path_with(&path, FillRule::EvenOdd, color);
}

/// The same cut mask, filled with a gradient in the mask's own screen coordinates. Used where the
/// shader ramps a colour down a face (a wall's `FOOT_DARK`) instead of filling it flat: `gradient`
/// carries its own start and end points, so the stops can be pinned to the visible strip.
pub fn draw_terrain_cut_gradient(
    shape: &mut rune::Shape,
    brush: BrushId,
    pos: Vec2,
    scale: f32,
    gradient: Gradient,
    holes: &[Vec<[f32; 2]>],
) {
    let d = super::desc(brush);
    if d.loops.is_empty() || gradient.is_empty() {
        return;
    }
    let f = terrain_frame(brush, pos, scale);
    let mut path = Path::new();
    layer_path(&mut path, d.loops, &f, (0.0, 0.0), Part::STILL, 1.0);
    for hole in holes {
        if hole.len() >= 3 {
            path = std::mem::take(&mut path).polygon(hole.clone());
        }
    }
    *shape = std::mem::take(shape).fill_path_gradient_with(&path, FillRule::EvenOdd, gradient);
}
