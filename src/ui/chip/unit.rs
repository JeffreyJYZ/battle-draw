//! The chip's unit drawing: the battlefield's own layer walk, fitted into a chip.

use super::{Fit, fit_loops};
use crate::types::{Brush, Vec2};
use crate::visuals::{self, Motion, Pose, Step};
use rune::{Color, Shape};

/// Draw `brush`'s layered unit into `shape`, fitted to `box_size` centred at `centre`.
///
/// `body` is the brush's chip tint in linear RGB: the body layer takes it, while the kit, eyes and
/// pupils keep the reference's own palette (`visuals::draw_layers`). The fit is the same one the
/// coverage helpers measure, so the unit stands exactly where the flat silhouette did: its feet on
/// the box's baseline and its outline centred.
pub fn draw(shape: &mut Shape, brush: &Brush, centre: Vec2, box_size: (f32, f32), body: Color) {
    let Some(fit): Option<Fit> = fit_loops(visuals::silhouette(brush.id), centre, box_size) else {
        return;
    };
    // The frame's origin is the unit's feet, while the fit aligns the silhouette's bounding box:
    // undo the box's own offset so the two agree.
    let feet = Vec2 {
        x: fit.box_cx - fit.data_cx * fit.scale,
        y: fit.bottom - fit.data_top * fit.scale,
    };
    visuals::draw_unit_pose(
        shape,
        brush.id,
        Pose::Rest,
        feet,
        0.0,
        fit.scale * 6.0,
        (body.r, body.g, body.b),
        Step::Left,
        Motion::REST,
    );
}
