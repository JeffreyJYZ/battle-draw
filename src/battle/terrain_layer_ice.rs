//! Ice run bridges and end caps: the ribbon between two bridged dabs and the bar over a run
//! end's mask chip, both in the sheet's own ink under the dab fills.

use super::brush_of;
use crate::battle::{terrain_detail, terrain_ice};
use crate::sim::snapshot::SnapTerrain;
use rune::Shape;
use rune::shape::{FillRule, Path};

/// The capsule between two bridged ice dabs: a thick line in the sheet's own ink, as wide as
/// the dab mask is tall, so the gap paints as sheet instead of canvas.
pub(super) fn ice_ribbon(sh: &mut Shape, t: &SnapTerrain, next: &SnapTerrain, quad: f32) {
    let loops = terrain_detail::mask(brush_of(t), t.pos, quad);
    let (_, y0, _, y1) = terrain_detail::bbox(&loops);
    let crack = t.ice.map_or(0.0, |s| s.crack);
    terrain_detail::line(
        sh,
        &[[t.pos.x, t.pos.y], [next.pos.x, next.pos.y]],
        (y1 - y0).max(1.0),
        terrain_detail::rgba(terrain_ice::base_color(crack)),
    );
}

/// A run end cap: a butt-ended bar in the sheet ink from the end dab's centre out to its
/// mask edge (`end`), as wide as the mask is tall. Drawn under the dab fill, so the chip
/// hole in the mask shows this ink instead of the canvas.
pub(super) fn ice_cap(sh: &mut Shape, t: &SnapTerrain, end: [f32; 2], quad: f32) {
    let loops = terrain_detail::mask(brush_of(t), t.pos, quad);
    let (_, y0, _, y1) = terrain_detail::bbox(&loops);
    let half = (y1 - y0).max(1.0) * 0.5;
    let (dx, dy) = (end[0] - t.pos.x, end[1] - t.pos.y);
    let len = dx.hypot(dy).max(1e-6);
    let (px, py) = (-dy / len * half, dx / len * half);
    let crack = t.ice.map_or(0.0, |s| s.crack);
    *sh = std::mem::take(sh).fill_path_with(
        &Path::new().polygon(vec![
            [t.pos.x + px, t.pos.y + py],
            [end[0] + px, end[1] + py],
            [end[0] - px, end[1] - py],
            [t.pos.x - px, t.pos.y - py],
        ]),
        FillRule::NonZero,
        terrain_detail::rgba(terrain_ice::base_color(crack)),
    );
}
