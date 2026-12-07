//! The data file, read by both test files: the rows, the brush an index names, and the two
//! geometric helpers (point-in-loops, and the SDF-vs-drawn comparison).

use super::super::sdf::Op;
pub use super::super::sdf::sdf;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Row {
    pub name: String,
    pub body: String,
    pub comp: String,
    pub kit: Vec<String>,
    pub sdf: Vec<Op>,
    pub loops: Vec<RowLoop>,
    pub area: f32,
    #[serde(default)]
    pub poses: Vec<RowPose>,
    /// The brush's layers, in the shader's paint order.
    #[serde(default)]
    pub layers: Vec<RowLayer>,
}

/// The geometry file: the brushes, then the walk tables. The reader only needs the brushes.
#[derive(Deserialize)]
struct File {
    brushes: Vec<Row>,
}

#[derive(Deserialize)]
pub struct RowPose {
    pub name: String,
    pub sdf: Vec<Op>,
    pub loops: Vec<RowLoop>,
    pub area: f32,
    /// The pose's own layers, in the shader's paint order.
    #[serde(default)]
    pub layers: Vec<RowLayer>,
}

/// One layer of a brush or pose, as the generator wrote it: its part, its colour and its loops.
#[derive(Deserialize)]
pub struct RowLayer {
    pub tag: String,
    pub limb: i8,
    pub stage: i32,
    pub accent: [f32; 3],
    pub blend: f32,
    pub mul: f32,
    /// The rim width the part is inked at, 0 for a `paint()`-only part.
    #[serde(default)]
    pub ink: f32,
    /// The reference SDF the layer's loops were marched from, so a test can re-evaluate it.
    #[serde(default)]
    pub sdf: Vec<Op>,
    pub loops: Vec<RowLoop>,
}

#[derive(Deserialize)]
pub struct RowLoop {
    pub pts: Vec<[f32; 2]>,
    pub hole: bool,
}

pub fn rows() -> Vec<Row> {
    let file: File =
        serde_json::from_str(super::super::store::raw()).expect("unit-geometry.json parses");
    file.brushes
}

/// The catalogue index for a brush name. The lists in `mod.rs` are indices, so this is how a test
/// names one; it also proves the data file's order matches `crate::data::BRUSHES`.
pub fn idx(name: &str) -> usize {
    let all = rows();
    let i = crate::data::BRUSHES
        .iter()
        .position(|b| b.name == name)
        .unwrap_or_else(|| panic!("no brush named {name}"));
    assert_eq!(all[i].name, name, "row {i} is {} not {name}", all[i].name);
    i
}

/// Even-odd point-in-loops on the drawn geometry, in body radii.
pub fn in_drawn(loops: &[RowLoop], p: [f32; 2]) -> bool {
    let mut odd = false;
    for l in loops {
        let v = &l.pts;
        for i in 0..v.len() {
            let a = v[i];
            let b = v[(i + 1) % v.len()];
            if (a[1] > p[1]) != (b[1] > p[1]) {
                let x = (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0];
                if p[0] < x {
                    odd = !odd;
                }
            }
        }
    }
    odd
}

/// Grid resolution per axis, far finer than the generator's own error.
pub const N: usize = 240;

/// (SDF area, drawn area, symmetric difference), each a fraction of the sampled box.
pub fn compare(row: &Row) -> (f32, f32, f32) {
    compare_parts(&row.sdf, &row.loops)
}

/// The same symmetric-difference test for a bare (sdf, loops) pair, so a pose or a mask is checked
/// against its own SDF exactly as a rest silhouette is.
pub fn compare_parts(ops: &[Op], loops: &[RowLoop]) -> (f32, f32, f32) {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for l in loops {
        for p in &l.pts {
            x0 = x0.min(p[0]);
            x1 = x1.max(p[0]);
            y0 = y0.min(p[1]);
            y1 = y1.max(p[1]);
        }
    }
    x0 -= 0.1;
    y0 -= 0.1;
    x1 += 0.1;
    y1 += 0.1;
    let (mut a_n, mut b_n, mut both, mut either) = (0usize, 0usize, 0usize, 0usize);
    for j in 0..N {
        for i in 0..N {
            let p = [
                x0 + (i as f32 + 0.5) / N as f32 * (x1 - x0),
                y0 + (j as f32 + 0.5) / N as f32 * (y1 - y0),
            ];
            let a = sdf(ops, p) < 0.0;
            let b = in_drawn(loops, p);
            if a {
                a_n += 1;
            }
            if b {
                b_n += 1;
            }
            if a && b {
                both += 1;
            }
            if a || b {
                either += 1;
            }
        }
    }
    let total = (N * N) as f32;
    let delta = if either == 0 {
        0.0
    } else {
        1.0 - both as f32 / either as f32
    };
    (a_n as f32 / total, b_n as f32 / total, delta)
}

/// A canonical silhouette signature: loops normalised, hole flags kept, rotation folded out.
pub fn signature(row: &Row) -> String {
    let r = |v: f32| (v * 40.0).round() / 40.0;
    let mut loops: Vec<String> = row
        .loops
        .iter()
        .map(|l| {
            let pts: Vec<String> = l
                .pts
                .iter()
                .map(|p| format!("{},{}", r(p[0]), r(p[1])))
                .collect();
            let mut best = pts.join(";");
            for k in 1..pts.len() {
                let mut rot = pts[k..].to_vec();
                rot.extend_from_slice(&pts[..k]);
                let s = rot.join(";");
                if s < best {
                    best = s;
                }
            }
            format!("{}:{}", if l.hole { "h" } else { "o" }, best)
        })
        .collect();
    loops.sort();
    loops.join("|")
}
