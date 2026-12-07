//! The chips knocked out of a damaged wall's edge, as even-odd holes in its fills.
//!
//! `walls.frag` (`c3e6031.pretty.js:22228`) walks a `CHIP`-px grid, rolls each cell, and where a
//! cell sits on the wall's edge cuts a lopsided diamond out of it: `CHIP_SMALL..CHIP_BITE` deep,
//! turned its own way, up to `CHIP_MOST` of the edge the worse the wall is hurt. The mask here is
//! a hard polygon rather than a softened texture, so "on the edge" is a point whose 1.2 px
//! neighbourhood straddles the outline; the diamonds themselves are the shader's own formula.

use super::terrain_detail::{Poly, bbox, inside};
use super::terrain_net::{fract, hash2};

/// `CHIP` px: the cell the edge is walked in.
pub const CHIP: f32 = 7.0;
/// `CHIP_SMALL` / `CHIP_BITE` px: how shallow and how deep a chip bites.
pub const CHIP_SMALL: f32 = 2.0;
pub const CHIP_BITE: f32 = 3.6;
/// `CHIP_MOST`: the most of the edge that can be out at full damage.
pub const CHIP_MOST: f32 = 0.6;

/// How far from `p` the outline is tested, px: about the softened mask's half edge.
const EDGE_PROBE: f32 = 1.2;

/// True when `p` straddles the mask's outline: inside while a neighbour is outside, or the
/// reverse. The shader's `solid(at)` in `0.3..0.7` is the same test on its soft texture.
fn on_edge(loops: &[Poly], p: [f32; 2]) -> bool {
    let here = inside(loops, p);
    let o = EDGE_PROBE;
    [[o, 0.0], [-o, 0.0], [0.0, o], [0.0, -o]]
        .iter()
        .any(|d| inside(loops, [p[0] + d[0], p[1] + d[1]]) != here)
}

/// The chip contour round one edge cell, in field points: the shader's diamond
/// `(abs(o.x) + abs(o.y)) * 0.7071 < radius` after its rotation and 1.3 stretch, inverted.
fn chip_loop(at: [f32; 2], turn: f32, bite: f32) -> Poly {
    let (s, c) = turn.sin_cos();
    let l1 = bite * std::f32::consts::SQRT_2;
    let mut out = Vec::with_capacity(8);
    for k in 0..8 {
        let a = k as f32 / 8.0 * std::f32::consts::TAU;
        let (sa, ca) = a.sin_cos();
        let norm = ca.abs() + sa.abs();
        let q = [ca / norm * l1, sa / norm * l1];
        // Undo the shader's `* vec2(1.0, 1.3)`, then its rotation by `t`.
        let v = [q[0], q[1] / 1.3];
        out.push([at[0] + c * v[0] - s * v[1], at[1] + s * v[0] + c * v[1]]);
    }
    out
}

/// Every chip the edge carries at damage `d` (0 intact .. 1 ruined), as closed contours.
pub fn chips(loops: &[Poly], d: f32) -> Vec<Poly> {
    if d <= 0.01 || loops.is_empty() {
        return Vec::new();
    }
    let (x0, y0, x1, y1) = bbox(loops);
    let (i0, j0) = ((x0 / CHIP).floor() as i32, (y0 / CHIP).floor() as i32);
    let (i1, j1) = ((x1 / CHIP).ceil() as i32, (y1 / CHIP).ceil() as i32);
    let mut out = Vec::new();
    for j in j0..=j1 {
        for i in i0..=i1 {
            let id = [i as f32, j as f32];
            let h = hash2([id[0] + 11.0, id[1] + 11.0]);
            if h[0] > d * CHIP_MOST {
                continue;
            }
            let jitter = hash2([id[0] + 3.0, id[1] + 3.0]);
            let at = [(id[0] + jitter[0]) * CHIP, (id[1] + jitter[1]) * CHIP];
            if !on_edge(loops, at) {
                continue;
            }
            let bite = CHIP_SMALL + fract(h[1] * 7.0) * (CHIP_BITE - CHIP_SMALL);
            out.push(chip_loop(at, h[1] * std::f32::consts::TAU, bite));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square mask 40 px across, as the wall's slab is at a big radius.
    fn square() -> Vec<Poly> {
        vec![vec![[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [0.0, 20.0]]]
    }

    #[test]
    fn no_chips_on_an_intact_wall() {
        assert!(chips(&square(), 0.0).is_empty());
    }

    #[test]
    fn a_damaged_wall_has_chips_only_on_its_edge() {
        let cs = chips(&square(), 0.6);
        assert!(!cs.is_empty(), "a damaged wall drew no chips");
        // Every chip's centre is on the outline, never in the slab's middle.
        for c in &cs {
            let cx: f32 = c.iter().map(|p| p[0]).sum::<f32>() / c.len() as f32;
            let cy: f32 = c.iter().map(|p| p[1]).sum::<f32>() / c.len() as f32;
            let near = (cx - 0.0).abs() < CHIP + CHIP_BITE
                || (cx - 40.0).abs() < CHIP + CHIP_BITE
                || (cy - 0.0).abs() < CHIP + CHIP_BITE
                || (cy - 20.0).abs() < CHIP + CHIP_BITE;
            assert!(near, "chip at ({cx:.1}, {cy:.1}) is not on the edge");
        }
    }
}
