//! The coverage test's SDF evaluator: the same primitive tree `assets/data/unit-geometry.json`
//! carries, so a test can check the drawn loops against the shape they claim to be. The distance
//! functions themselves are in `sdf_prim.rs`.

use serde::Deserialize;

use super::sdf_prim::{rot, sd_box, sd_ellipse, sd_poly, sd_taper, smin};

#[derive(Deserialize)]
struct Prim {
    k: String,
    #[serde(default)]
    c: [f32; 2],
    /// Radius: `(x, y)` on an ellipse, a scalar on a circle.
    #[serde(default)]
    r: Radii,
    #[serde(default)]
    h: [f32; 2],
    #[serde(default)]
    round: f32,
    #[serde(default)]
    rot: f32,
    #[serde(default)]
    a: [f32; 2],
    #[serde(default)]
    b: [f32; 2],
    #[serde(default)]
    ra: f32,
    #[serde(default)]
    rb: f32,
    #[serde(default)]
    pts: Vec<[f32; 2]>,
    #[serde(default, rename = "parts")]
    parts: Vec<Prim>,
    #[serde(default, rename = "kk")]
    kk: f32,
    /// A child turned by `ang` about `c`: the pose branch's primitive, rigidly rotated.
    #[serde(default)]
    ang: f32,
    /// A child cut by a plane at `y`, kept above (`true`) or below it: a pose's jaw split.
    #[serde(default)]
    above: bool,
    /// The clip plane's height (with `above`); unused by other kinds.
    #[serde(default)]
    y: f32,
    /// A child shifted by `d`: a pose's offset (`g -= d`).
    #[serde(default)]
    d: [f32; 2],
    /// The matrix of an `aff` child: it is read at `m * p + d` (a sheared frame).
    #[serde(default)]
    m: [f32; 4],
    /// How far an `off` child is grown (negative) or shrunk (positive): the shader's `d + 0.15`.
    #[serde(default)]
    by: f32,
    #[serde(default)]
    p: Option<Box<Prim>>,
    cut: Option<Cut>,
}

/// `"r"` is a pair on an ellipse and a scalar on a circle, matching the shader's two calls.
#[derive(Deserialize, Default, Clone, Copy)]
#[serde(untagged)]
enum Radii {
    Pair([f32; 2]),
    One(f32),
    #[default]
    None,
}

impl Radii {
    fn pair(self) -> [f32; 2] {
        match self {
            Radii::Pair(p) => p,
            Radii::One(v) => [v, v],
            Radii::None => [0.0, 0.0],
        }
    }
}

#[derive(Deserialize)]
struct Cut {
    kind: String,
    #[serde(default)]
    v: f32,
    #[serde(default)]
    c: f32,
    #[serde(default)]
    b: f32,
    #[serde(default)]
    dx: f32,
}

#[derive(Deserialize)]
/// One op of the reference SDF: union or subtract a primitive.
pub(in crate::visuals) struct Op {
    pub(in crate::visuals) op: String,
    pub(in crate::visuals) tag: String,
    prim: Prim,
}

impl Op {
    /// This op alone: what `sdf(&[op], p)` would give, without the `+inf` a union starts from.
    pub(in crate::visuals) fn d(&self, p: [f32; 2]) -> f32 {
        self.prim.d(p)
    }
}

impl Prim {
    fn d(&self, p: [f32; 2]) -> f32 {
        match self.k.as_str() {
            "e" => {
                let q = [p[0] - self.c[0], p[1] - self.c[1]];
                let mut d = sd_ellipse(q, self.r.pair());
                if let Some(cut) = &self.cut {
                    if cut.kind == "y" {
                        d = d.max(p[1] - cut.v);
                    } else {
                        d = d.max(p[1] - (cut.c + cut.b * (p[0] - cut.dx).powi(2)));
                    }
                }
                d
            }
            "c" => {
                ((p[0] - self.c[0]).powi(2) + (p[1] - self.c[1]).powi(2)).sqrt() - self.r.pair()[0]
            }
            "b" => sd_box(rot([p[0] - self.c[0], p[1] - self.c[1]], self.rot), self.h) - self.round,
            "t" => {
                let mut d = sd_taper(p, self.a, self.b, self.ra, self.rb);
                if let Some(cut) = &self.cut {
                    d = d.max(p[1] - cut.v);
                }
                d
            }
            "p" => sd_poly(p, &self.pts),
            "min" => self
                .parts
                .iter()
                .map(|q| q.d(p))
                .fold(f32::INFINITY, f32::min),
            "rot" => {
                // The shader's `rot(g - c, a) + c`: the child is turned rigidly about `c`, so its
                // distance is the child's own distance at the unturned point.
                let q = rot([p[0] - self.c[0], p[1] - self.c[1]], self.ang);
                let child = self.p.as_deref().expect("rot has a child");
                child.d([q[0] + self.c[0], q[1] + self.c[1]])
            }
            "clip" => {
                let child = self.p.as_deref().expect("clip has a child");
                let plane = if self.above {
                    p[1] - self.y
                } else {
                    self.y - p[1]
                };
                child.d(p).max(plane)
            }
            "tr" => {
                let child = self.p.as_deref().expect("tr has a child");
                child.d([p[0] - self.d[0], p[1] - self.d[1]])
            }
            // The child read through an affine map: a rib cage's box in its sheared frame.
            "aff" => {
                let child = self.p.as_deref().expect("aff has a child");
                let [a, b, c, d] = self.m;
                child.d([
                    a * p[0] + b * p[1] + self.d[0],
                    c * p[0] + d * p[1] + self.d[1],
                ])
            }
            "max" => self
                .parts
                .iter()
                .map(|q| q.d(p))
                .fold(f32::NEG_INFINITY, f32::max),
            "off" => self.p.as_deref().expect("off has a child").d(p) + self.by,
            // The child's complement: a region built as "this, except that" (`max(body, -gaps)`).
            "neg" => -self.p.as_deref().expect("neg has a child").d(p),
            _ => smin(self.parts[0].d(p), self.parts[1].d(p), self.kk),
        }
    }
}

/// The full reference SDF: every op, in order.
pub fn sdf(ops: &[Op], p: [f32; 2]) -> f32 {
    let mut d = f32::INFINITY;
    for o in ops {
        let v = o.prim.d(p);
        d = if o.op == "u" { d.min(v) } else { d.max(-v) };
    }
    d
}
