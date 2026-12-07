//! The perch leaf cut: how far up a climber sits among the leaves, and which rows of the canopy
//! in front of it are cut away.
//!
//! The reference cuts a unit's own ink where the leaves in front of it are
//! (`c3e6031.pretty.js:22213`): a sniper up a tree loses its lower body under a line scalloped
//! every `2 * PERCH_LEAF_R` px, an ape hanging by one arm loses everything under `APE_HANG_LEAF`
//! radii. The numbers are the shader's, transcribed here; `canopy_front.rs` turns the rows into a
//! hole in the front canopy.
//!
//! The snapshot carries no perch field (the sim's `Stance` is not published), so the climber is
//! read from what it does publish: an ape's hang pose, which exists only while it holds a tree,
//! and a sniper's position held on a tree's trunk (`stance_perch.rs` eases it onto the anchor and
//! keeps it there while the tree is held).

use super::terrain_detail::{Poly, spans_x};
use crate::sim::pose::{BRUSH_SNIPER, POSE_HANG};
use crate::sim::snapshot::{SnapTerrain, SnapUnit};
use crate::types::BrushId;

/// `PERCH_HEIGHT`, `PERCH_LEAF_BOTTOM`, `PERCH_LEAF_TOP`, `PERCH_LEAF_R` px (`:22213`).
pub const PERCH_HEIGHT: f32 = 26.0;
pub const PERCH_LEAF_BOTTOM: f32 = 18.0;
pub const PERCH_LEAF_TOP: f32 = 32.5;
pub const PERCH_LEAF_R: f32 = 3.5;
/// `APE_HANG_LEAF` radii over the feet, and how far back the cut starts (`:22213`).
pub const APE_HANG_LEAF: f32 = 2.45;
pub const APE_HANG_LEAF_BACK: f32 = -1.35;
/// How near a tree's trunk a sniper must stand to count as perched, px: the anchor it eases onto
/// is `(tree.x, tree.y + 1)`, so a walking sniper only crosses this on its way up.
pub const PERCH_REACH: f32 = 3.0;
/// The ink the shader draws along the cut (`INK`, `:22213`).
const INK: (f32, f32, f32) = (0.114, 0.102, 0.133);

/// Whether the unit could be held on a tree at all: a hanging ape, or a sniper.
pub fn climber(u: &SnapUnit) -> bool {
    u.alive && (u.pose == POSE_HANG || u.brush == BrushId(BRUSH_SNIPER as u32))
}

/// True when `u` holds tree `t`: a hanging ape over it, or a sniper at the trunk's anchor.
pub fn on_tree(u: &SnapUnit, t: &SnapTerrain) -> bool {
    if !climber(u) {
        return false;
    }
    if u.pose == POSE_HANG {
        // The ape's anchor is `30 * side` px off the trunk (`stance_perch.rs`), so it is matched
        // by the tree it hangs over rather than by a point.
        let reach = t.canopy.max(30.0);
        return (u.pos.x - t.pos.x).abs() <= reach && (u.pos.y - t.pos.y).abs() <= reach;
    }
    (u.pos.x - t.pos.x).hypot(u.pos.y - (t.pos.y + 1.0)) <= PERCH_REACH
}

/// One body radius in points: a unit's quad spans six radii.
pub fn body_radius(u: &SnapUnit) -> f32 {
    (3.0 * u.radius).max(0.5) / 6.0
}

/// The height, px over the feet, of the cut's scalloped top at horizontal offset `dx`: the
/// shader's line, `PERCH_LEAF_TOP` for a sniper (`h = more.x * PERCH_HEIGHT - gl.y * v_radius`,
/// at more.x 1) and `APE_HANG_LEAF` radii for an ape.
pub fn leaf_line(u: &SnapUnit, dx: f32) -> f32 {
    let r = body_radius(u);
    let m = (dx + 2.0).rem_euclid(2.0 * PERCH_LEAF_R) - PERCH_LEAF_R;
    let bump = (PERCH_LEAF_R * PERCH_LEAF_R - m * m).max(0.0).sqrt() - 0.5 * PERCH_LEAF_R;
    if u.pose == POSE_HANG {
        APE_HANG_LEAF * r + bump
    } else {
        PERCH_LEAF_TOP + bump - PERCH_HEIGHT
    }
}

/// The lowest the scalloped line ever sits, px over the feet: what the cut rows are held under.
fn leaf_line_min(u: &SnapUnit) -> f32 {
    let r = body_radius(u);
    if u.pose == POSE_HANG {
        APE_HANG_LEAF * r - 0.5 * PERCH_LEAF_R
    } else {
        PERCH_LEAF_TOP - 0.5 * PERCH_LEAF_R - PERCH_HEIGHT
    }
}

/// The rows of the front canopy to cut for `u`: for each y row between the cut's floor and the
/// scalloped line, the canopy's span narrowed to the climber's own width. The rows are the
/// shader's cut sampled a px a row, never past the mask.
pub fn hole(canopy: &Poly, u: &SnapUnit) -> Poly {
    let r = body_radius(u);
    let floor = if u.pose == POSE_HANG {
        -6.0 * r
    } else {
        PERCH_LEAF_BOTTOM - PERCH_HEIGHT
    };
    let top = leaf_line_min(u);
    let half = 2.0 * r;
    let loops = std::slice::from_ref(canopy);
    let (_, y0, _, y1) = super::terrain_detail::bbox(loops);
    let mut left: Poly = Vec::new();
    let mut right: Poly = Vec::new();
    let mut y = u.pos.y - floor;
    while y >= u.pos.y - top {
        if y >= y0 && y <= y1 {
            let spans = spans_x(loops, y);
            let mut lo = f32::MAX;
            let mut hi = f32::MIN;
            for (a, b) in &spans {
                let a = a.max(u.pos.x - half);
                let b = b.min(u.pos.x + half);
                if b > a {
                    lo = lo.min(a);
                    hi = hi.max(b);
                }
            }
            // A climber beside the canopy rather than under it (an ape hangs a trunk's offset
            // away) still has the leaves in front of it cut, so the cut falls back to the row.
            if hi <= lo {
                for (a, b) in &spans {
                    lo = lo.min(*a);
                    hi = hi.max(*b);
                }
            }
            if hi > lo {
                left.push([lo, y]);
                right.push([hi, y]);
            }
        }
        y -= 1.0;
    }
    right.reverse();
    left.extend(right);
    left
}

/// The leaves' scalloped edge across a climber, one point a px, the ape's only on the front side
/// of its body.
pub fn leaf_edge(u: &SnapUnit) -> Vec<[f32; 2]> {
    let r = body_radius(u);
    let half = 2.0 * r;
    let mut out: Vec<[f32; 2]> = Vec::new();
    let mut dx = -half;
    while dx <= half {
        if !(u.pose == POSE_HANG && dx < APE_HANG_LEAF_BACK * r) {
            out.push([u.pos.x + dx, u.pos.y - leaf_line(u, dx)]);
        }
        dx += 1.0;
    }
    out
}

/// The ink colour of the cut's edge.
pub fn ink() -> rune::Color {
    rune::Color {
        r: INK.0,
        g: INK.1,
        b: INK.2,
        a: 1.0,
    }
}
