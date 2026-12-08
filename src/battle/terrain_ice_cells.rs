//! The ice layer's per-cell channels, read the way `ice.frag` samples them.
//!
//! `IceCells` is the bundle's uploaded ice texture: the mask (`hp > 0`, softened twice) and
//! each cell's crack level (`c3e6031.pretty.js:24695-24727`). The shader discards where the
//! mask is under half, so a broken cell is a hole in the sheet, and it decides each Voronoi
//! edge against the crack level at that pixel. Reading the window a footprint covers turns
//! both into geometry: hole rectangles to cut from the fill, one level per net edge.

use crate::battle::terrain_detail::{Poly, inside};
use crate::sim::terrain_ice::IceCells;

/// The shader's mask cut: it discards where `m <= 0`, and `m = clamp((r - 0.5) / fw + 0.5)`.
pub const MASK_CUT: f32 = 0.5;

/// Cell index at a world point, `None` off the lattice.
pub fn index(ic: &IceCells, p: [f32; 2]) -> Option<usize> {
    if ic.cell <= 0.0 || ic.cols == 0 || ic.rows == 0 {
        return None;
    }
    let c = ((p[0] - ic.x0) / ic.cell).floor();
    let r = ((p[1] - ic.y0) / ic.cell).floor();
    if c < 0.0 || r < 0.0 || c >= ic.cols as f32 || r >= ic.rows as f32 {
        return None;
    }
    Some(r as usize * ic.cols + c as usize)
}

/// The softened mask at a world point, 0 off the lattice.
pub fn mask_at(ic: &IceCells, p: [f32; 2]) -> f32 {
    index(ic, p).map_or(0.0, |i| ic.mask.get(i).copied().unwrap_or(0.0))
}

/// The crack level at a world point, 0 in a hole: the shader discards there, so no line of
/// the net can show inside one.
pub fn crack_at(ic: &IceCells, p: [f32; 2]) -> f32 {
    if mask_at(ic, p) <= MASK_CUT {
        return 0.0;
    }
    index(ic, p).map_or(0.0, |i| ic.crack.get(i).copied().unwrap_or(0.0))
}

/// The hole cells over `area` as rectangles to cut from the sheet's fill, one contour per
/// horizontal run of cells below the mask cut, kept only where `inside` says the footprint
/// really lies.
pub fn holes(
    ic: &IceCells,
    area: (f32, f32, f32, f32),
    inside: impl Fn([f32; 2]) -> bool,
) -> Vec<Poly> {
    if ic.cell <= 0.0 || ic.cols == 0 || ic.rows == 0 {
        return Vec::new();
    }
    let (x0, y0, x1, y1) = area;
    let c0 = (((x0 - ic.x0) / ic.cell).floor() as isize).clamp(0, ic.cols as isize - 1) as usize;
    let c1 = (((x1 - ic.x0) / ic.cell).ceil() as isize).clamp(0, ic.cols as isize) as usize;
    let r0 = (((y0 - ic.y0) / ic.cell).floor() as isize).clamp(0, ic.rows as isize - 1) as usize;
    let r1 = (((y1 - ic.y0) / ic.cell).ceil() as isize).clamp(0, ic.rows as isize) as usize;
    let mut out = Vec::new();
    for r in r0..r1 {
        let mut c = c0;
        while c < c1 {
            let i = r * ic.cols + c;
            if ic.mask.get(i).copied().unwrap_or(0.0) > MASK_CUT {
                c += 1;
                continue;
            }
            let start = c;
            c += 1;
            while c < c1 && ic.mask.get(r * ic.cols + c).copied().unwrap_or(0.0) <= MASK_CUT {
                c += 1;
            }
            let (ax, ay) = (ic.x0 + start as f32 * ic.cell, ic.y0 + r as f32 * ic.cell);
            let (bx, by) = (ic.x0 + c as f32 * ic.cell, ay + ic.cell);
            if inside([(ax + bx) * 0.5, (ay + by) * 0.5]) {
                out.push(vec![[ax, ay], [bx, ay], [bx, by], [ax, by]]);
            }
        }
    }
    out
}

/// The level a net edge draws at: the crack level at its midpoint, so an edge in a hole shows
/// nothing and one beside it shows by its neighbour's crack.
pub fn edge_crack(ic: &IceCells, edge: &[[f32; 2]]) -> f32 {
    edge.get(edge.len() / 2).map_or(0.0, |p| crack_at(ic, *p))
}

/// The footprint outline as a test, for [`holes`] and any other caller with the mask loops.
pub fn in_loops(loops: &[Poly], p: [f32; 2]) -> bool {
    inside(loops, p)
}
