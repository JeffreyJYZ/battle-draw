//! Drawing a silhouette into a `Shape`: filled, turned, and for a unit with its feet on the point
//! it occupies.

use super::{BrushId, Pose, desc, silhouette_pose};
use crate::types::Vec2;
use rune::Color;
use rune::shape::{FillRule, Path};

/// Fill one loop list into `shape` with the feet frame and facing: the shared body of every draw.
fn fill_loops(
    shape: &mut rune::Shape,
    loops: &[super::Loop],
    feet: Vec2,
    facing: f32,
    quad: f32,
    color: Color,
) {
    if loops.is_empty() {
        return;
    }
    let r = quad.max(0.5) / 6.0;
    let (cf, sf) = (facing.cos(), facing.sin());
    let mut path = Path::new();
    let mut any = false;
    for l in loops {
        let mut first = true;
        for &(px, py) in l.pts {
            let u = px * r;
            let v = py * r;
            let p = [feet.x + u * cf - v * sf, feet.y + u * sf + v * cf];
            if first {
                path = path.move_to(p);
                first = false;
            } else {
                path = path.line_to(p);
            }
        }
        if l.pts.len() >= 3 {
            path = path.close();
            any = true;
        }
    }
    if any {
        *shape = std::mem::take(shape).fill_path_with(&path, FillRule::EvenOdd, color);
    }
}

/// Draw a silhouette filled: `quad` points across, the unit's feet on `feet`, turned by
/// `facing`. Every loop goes into one compound path under the even-odd rule, so a hole cuts and
/// no two loops double-blend. This draws the resting silhouette; `draw_silhouette_pose` is the
/// pose-aware twin and the existing call keeps its exact meaning.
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

/// Draw a brush's silhouette in a given pose (the shader's branch at that animation state), falling
/// back to its resting silhouette when it has no branch for `pose`.
pub fn draw_silhouette_pose(
    shape: &mut rune::Shape,
    brush: BrushId,
    pose: Pose,
    feet: Vec2,
    facing: f32,
    quad: f32,
    color: Color,
) {
    fill_loops(
        shape,
        silhouette_pose(brush, pose),
        feet,
        facing,
        quad,
        color,
    );
}

/// Draw a unit: its feet on `pos`, its body above it, `quad` points across, in `pose`.
///
/// The reference is the same: a unit's quad is centred `BEAN_LIFT` body radii above its feet, so
/// the point a unit occupies is where its feet are and its body rises from there.
pub fn draw_unit_pose(
    shape: &mut rune::Shape,
    brush: BrushId,
    pose: Pose,
    pos: Vec2,
    facing: f32,
    scale: f32,
    tint: (f32, f32, f32),
) {
    let color = Color {
        r: tint.0,
        g: tint.1,
        b: tint.2,
        a: 1.0,
    };
    draw_silhouette_pose(shape, brush, pose, pos, facing, scale, color);
}

/// Draw a unit at rest: `draw_unit_pose` with `Pose::Rest`.
pub fn draw_unit(
    shape: &mut rune::Shape,
    brush: BrushId,
    pos: Vec2,
    facing: f32,
    scale: f32,
    tint: (f32, f32, f32),
) {
    draw_unit_pose(shape, brush, Pose::Rest, pos, facing, scale, tint);
}

/// Draw a terrain prop: centred on `pos` (a footprint's centre, not a unit's feet), `quad` points
/// across. A ground layer draws the mask its shader samples (a wall ridge, a water band, an ice
/// sheet), which is the resting silhouette the generator wrote for it.
pub fn draw_terrain(shape: &mut rune::Shape, brush: BrushId, pos: Vec2, scale: f32) {
    let color = Color {
        r: 0.5,
        g: 0.5,
        b: 0.5,
        a: 1.0,
    };
    let d = desc(brush);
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
    let mut path = Path::new();
    let mut any = false;
    for l in d.loops {
        let mut first = true;
        for &(px, py) in l.pts {
            let p = [pos.x + px * r, pos.y + (py - mid) * r];
            if first {
                path = path.move_to(p);
                first = false;
            } else {
                path = path.line_to(p);
            }
        }
        if l.pts.len() >= 3 {
            path = path.close();
            any = true;
        }
    }
    if any {
        *shape = std::mem::take(shape).fill_path_with(&path, FillRule::EvenOdd, color);
    }
}
