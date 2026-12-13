//! The hash and the Voronoi net the stone, crack and ice-cell shaders are built on.
//!
//! `walls.frag` (`c3e6031.pretty.js:22228`) and `ice.frag` (`:22224`) both place a jittered site
//! per cell and read the distance between the nearest two: that is a real polygonal net, not
//! per-pixel noise, so it is rebuilt exactly here from the shaders' own hash and cell constants.

use super::terrain_detail::{POINT_BUDGET, Poly, bbox, inside};
use crate::types::{BrushId, Vec2};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// GLSL `fract`: the positive fractional part, where Rust's `%` keeps the sign.
pub fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// `walls.frag`'s `hash` (`:22228`): the same constants, so a cell's tone matches the shader's.
/// The literal is the shader's, kept verbatim rather than rounded to what an f32 can hold.
#[allow(clippy::excessive_precision)]
pub fn hash(p: [f32; 2]) -> f32 {
    fract((p[0] * 127.1 + p[1] * 311.7).sin() * 43758.5453)
}

/// `walls.frag`'s `hash2` (`:22228`): two independent channels from one cell id.
#[allow(clippy::excessive_precision)]
pub fn hash2(p: [f32; 2]) -> [f32; 2] {
    [
        fract((p[0] * 127.1 + p[1] * 311.7).sin() * 43758.5453),
        fract((p[0] * 269.5 + p[1] * 183.3).sin() * 43758.5453),
    ]
}

/// A jittered site of the net: `id + 0.15 + 0.7 * hash2(id)`, as `cells()` places it
/// (`walls.frag:78`, `ice.frag:44`).
fn site(id: [f32; 2]) -> [f32; 2] {
    let h = hash2(id);
    [id[0] + 0.15 + 0.7 * h[0], id[1] + 0.15 + 0.7 * h[1]]
}

fn dist2(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

/// True where the two sites `a`, `b` are the nearest two of the net: the exact Voronoi edge
/// between their cells, tested against the 3×3 sites round `p` (in cell units).
fn on_edge(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> bool {
    let cell = [p[0].floor(), p[1].floor()];
    let (da, db) = (dist2(p, site(a)), dist2(p, site(b)));
    for y in -1..=1 {
        for x in -1..=1 {
            let id = [cell[0] + x as f32, cell[1] + y as f32];
            if id == a || id == b {
                continue;
            }
            let d = dist2(p, site(id));
            if d < da - 0.02 || d < db - 0.02 {
                return false;
            }
        }
    }
    true
}

/// The identity of a prop's mask as the net sees it: the brush, the footprint's centre and the
/// drawn frame size (the three values `terrain_outline` turns into loops), plus the net's cell
/// size. Two rows with the same identity draw the same outline, so they share one net.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MaskKey {
    brush: u32,
    pos: [u32; 2],
    quad: u32,
    size: u32,
}

impl MaskKey {
    /// The identity of the outline `(brush, pos, quad)` draws, at net `size`. Exact f32 bits:
    /// any change in the frame is a different key, and an equal key is an equal outline.
    pub fn of(brush: BrushId, pos: Vec2, quad: f32, size: f32) -> MaskKey {
        MaskKey {
            brush: brush.0,
            pos: [pos.x.to_bits(), pos.y.to_bits()],
            quad: quad.to_bits(),
            size: size.to_bits(),
        }
    }
}

/// One Voronoi-net edge as cached: its length with the polygon edge.
type NetEdge = (f32, Poly);

thread_local! {
    /// The nets built this process, by mask identity. A static prop's outline does not change
    /// between frames, so its Voronoi net is walked once and read from here after that.
    static NETS: RefCell<HashMap<MaskKey, Rc<Vec<NetEdge>>>> = RefCell::new(HashMap::new());
}

/// Most nets kept: a battle's props are bounded and a drifting peel adds a few entries, so past
/// this the cache starts over instead of growing without limit.
const MAX_NETS: usize = 512;

/// [`voronoi_edges`] kept by [`MaskKey`]: the same prop at the same size reuses its net instead
/// of rebuilding the Voronoi every frame.
pub fn voronoi_edges_cached(key: MaskKey, loops: &[Poly], size: f32) -> Rc<Vec<(f32, Poly)>> {
    if let Some(hit) = NETS.with(|c| c.borrow().get(&key).cloned()) {
        return hit;
    }
    let edges = Rc::new(voronoi_edges(loops, size));
    NETS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= MAX_NETS {
            c.clear();
        }
        c.insert(key, Rc::clone(&edges));
    });
    edges
}

/// The Voronoi edge net of cells `size` px across, as polylines clipped to the mask, each with
/// the hash of the two cells that share it (`cells()`'s own `hash(id1 + id2 * 1.37)`).
///
/// The shader's `cells()` is a real Voronoi of jittered sites, so the net is polygonal, not
/// per-pixel noise: the edges are rebuilt exactly, by keeping the part of each cell pair's
/// bisector where those two sites are the nearest. What is approximated is only the clipping,
/// which samples the mask at a fraction of a cell instead of testing it exactly.
pub fn voronoi_edges(loops: &[Poly], size: f32) -> Vec<(f32, Poly)> {
    let (x0, y0, x1, y1) = bbox(loops);
    let (i0, j0) = (
        (x0 / size).floor() as i32 - 1,
        (y0 / size).floor() as i32 - 1,
    );
    let (i1, j1) = ((x1 / size).ceil() as i32 + 1, (y1 / size).ceil() as i32 + 1);
    let mut out = Vec::new();
    let mut spent = 0usize;
    for j in j0..=j1 {
        for i in i0..=i1 {
            let id = [i as f32, j as f32];
            for d in [[1.0, 0.0], [0.0, 1.0]] {
                if spent >= POINT_BUDGET {
                    return out;
                }
                let id2 = [id[0] + d[0], id[1] + d[1]];
                let (a, b) = (site(id), site(id2));
                let m = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
                let n = [b[1] - a[1], a[0] - b[0]];
                let nl = n[0].hypot(n[1]);
                if nl <= 0.0 {
                    continue;
                }
                let dir = [n[0] / nl, n[1] / nl];
                // The two sites' own distance bounds the shared edge: it ends where a third
                // site ties, which `on_edge` rejects.
                let half = (b[0] - a[0]).hypot(b[1] - a[1]) * 0.5;
                let key = hash([id[0] + id2[0] * 1.37, id[1] + id2[1] * 1.37]);
                let mut run: Poly = Vec::new();
                for k in 0..=16 {
                    let t = -half + half * k as f32 / 8.0;
                    let q = [m[0] + dir[0] * t, m[1] + dir[1] * t];
                    let p = [q[0] * size, q[1] * size];
                    if on_edge(id, id2, q) && inside(loops, p) {
                        run.push(p);
                    } else if run.len() >= 2 {
                        spent += run.len();
                        out.push((key, std::mem::take(&mut run)));
                    } else {
                        run.clear();
                    }
                }
                if run.len() >= 2 {
                    spent += run.len();
                    out.push((key, run));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A big square mask, so the net has several cells to share edges.
    fn square() -> Vec<Poly> {
        vec![vec![[0.0, 0.0], [64.0, 0.0], [64.0, 64.0], [0.0, 64.0]]]
    }

    #[test]
    fn a_square_has_a_net_of_edges() {
        let e = voronoi_edges(&square(), 16.0);
        assert!(!e.is_empty(), "a 4x4-cell square has no Voronoi edges");
        // Each edge's roll is a hash, in range, and its polyline has real length.
        for (roll, edge) in &e {
            assert!((0.0..=1.0).contains(roll));
            let len =
                (edge[edge.len() - 1][0] - edge[0][0]).hypot(edge[edge.len() - 1][1] - edge[0][1]);
            assert!(len > 0.0, "a zero-length edge");
        }
    }
}
