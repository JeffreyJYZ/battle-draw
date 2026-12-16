//! The wall's stone overlays: flagstone joints on the top and the crack net on a damaged wall.
//!
//! Split from [`super::terrain_wall`] by responsibility: that module owns the fills and the
//! shadow, the courses module owns the face's brickwork, and this one strokes the two Voronoi nets
//! the shader lays over the stone (`walls.frag`, `c3e6031.pretty.js:22228`).

use super::terrain_detail::{Poly, alpha, line, mix, rgba};
use super::terrain_net::MaskKey;
use super::terrain_wall::{CRACK, CRACK_MOST, FLAG, FLAG_JOINT};
use rune::Shape;

/// The top's flagstones: the Voronoi joint net at `FLAG` px, faint over the stone.
pub(crate) fn flagstones(sh: &mut Shape, loops: &[Poly], top: (f32, f32, f32), key: MaskKey) {
    let joint = alpha(
        (top.0 * FLAG_JOINT, top.1 * FLAG_JOINT, top.2 * FLAG_JOINT),
        1.0,
    );
    for (_, edge) in super::terrain_net::voronoi_edges_cached(key, loops, FLAG).iter() {
        line(sh, edge, 1.0, joint);
    }
}

/// The crack net: the same cells at `CRACK` px, each edge showing by its own roll, the worse the
/// wall is hurt the more of them (`walls.frag:162-168`).
pub(crate) fn cracks(sh: &mut Shape, loops: &[Poly], d: f32, top: (f32, f32, f32), key: MaskKey) {
    let shows = CRACK_MOST.min(d * 0.8 - 0.08);
    if shows <= 0.0 {
        return;
    }
    let ink = (0.114, 0.102, 0.133);
    let c = mix(top, ink, 0.85);
    for (roll, edge) in super::terrain_net::voronoi_edges_cached(key, loops, CRACK).iter() {
        if *roll <= shows {
            line(sh, edge, 1.2, rgba(c));
        }
    }
}
