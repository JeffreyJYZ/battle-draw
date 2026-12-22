//! [`draw_unit_pose`]: the public entry that draws one unit through [`draw_layers`](super::draw_layers).
//!
//! Split from `draw.rs` to keep each file under the repo's line cap.

use super::draw_layers;
use crate::types::Vec2;
use crate::visuals::{BrushId, Motion, Pose, Step};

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
