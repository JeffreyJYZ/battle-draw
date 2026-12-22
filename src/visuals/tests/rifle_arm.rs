//! The holding arm under a carried weapon: a forearm in the body's own tint, folded into the
//! body layer, from inside the bean to a hand under the weapon where the weapon leaves the
//! body silhouette. The reference rigs no arm (`beanWeapon` pivots at HAND, inside the bean),
//! so the part of a rifle outside the body floated over cheek and air; the arm is under it now.

use crate::visuals::tests::data::{Row, RowLayer, idx, in_drawn, rows};
use crate::visuals::*;

fn row(name: &str) -> Row {
    rows()
        .into_iter()
        .find(|r| r.name == name)
        .expect("brush row")
}

fn layer<'a>(row: &'a Row, tag: &str) -> &'a RowLayer {
    row.layers
        .iter()
        .find(|l| l.tag == tag)
        .unwrap_or_else(|| panic!("{} has no {tag} layer", row.name))
}

/// Distance from `p` to the segment `a`..`b`, in body radii.
fn seg_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    let (qx, qy) = (a[0] + t * dx - p[0], a[1] + t * dy - p[1]);
    (qx * qx + qy * qy).sqrt()
}

/// Outside the bare bean ellipse (`BODY_C (0,-1.345)`, `BODY_R (1.02,1.125)`): a probe there
/// can only be covered by the arm, never by the body itself.
fn outside_bean(p: [f32; 2]) -> bool {
    (p[0] / 1.02).powi(2) + ((p[1] + 1.345) / 1.125).powi(2) > 1.0
}

/// (brush, an arm-centreline point outside the bean, the weapon segment it supports).
type ArmProbe = (&'static str, [f32; 2], [f32; 2], [f32; 2]);
const ARM_PROBES: &[ArmProbe] = &[
    ("Soldier", [0.882, -0.685], [0.3, -0.62], [1.55, -0.78]),
    ("Soldier", [1.016, -0.638], [0.3, -0.62], [1.55, -0.78]),
    ("Sniper", [1.128, -0.638], [-0.6, -0.66], [1.85, -0.74]),
];

#[test]
fn arms_reach_under_the_rifles_outside_the_body() {
    for &(name, p, a, b) in ARM_PROBES {
        let r = row(name);
        assert!(
            outside_bean(p),
            "{name} probe {p:?} is inside the bare bean"
        );
        assert!(
            in_drawn(&layer(&r, "arm").loops, p),
            "{name} arm layer misses the arm probe {p:?}: no forearm under the rifle"
        );
        assert!(
            seg_dist(p, a, b) < 0.12,
            "{name} arm probe {p:?} is not under the weapon ({} radii away)",
            seg_dist(p, a, b)
        );
    }
}

#[test]
fn a_standing_soldiers_rifle_is_one_ink_with_the_body() {
    // 4-neighbour connectivity over the painted ink of the body and rifle layers: the rifle
    // tip must be reachable from the body's middle through body-or-rifle cells alone.
    let r = row("Soldier");
    let (body, rifle) = (layer(&r, "body"), layer(&r, "rifle"));
    const STEP: f32 = 0.02;
    const X0: f32 = -1.25;
    const Y0: f32 = -2.6;
    const NX: usize = 148;
    const NY: usize = 136;
    let cell = |p: [f32; 2]| -> Option<usize> {
        let (i, j) = (((p[0] - X0) / STEP) as i32, ((p[1] - Y0) / STEP) as i32);
        (0 <= i && i < NX as i32 && 0 <= j && j < NY as i32).then(|| j as usize * NX + i as usize)
    };
    let mut ink = vec![false; NX * NY];
    for j in 0..NY {
        for i in 0..NX {
            let p = [X0 + (i as f32 + 0.5) * STEP, Y0 + (j as f32 + 0.5) * STEP];
            ink[j * NX + i] = in_drawn(&body.loops, p) || in_drawn(&rifle.loops, p);
        }
    }
    let start = cell([0.0, -1.345]).expect("body centre off grid");
    let tip = cell([1.5, -0.77]).expect("rifle tip off grid");
    assert!(
        ink[start] && ink[tip],
        "grid misses the body centre or the rifle tip"
    );
    let mut seen = vec![false; NX * NY];
    let mut stack = vec![start];
    seen[start] = true;
    while let Some(c) = stack.pop() {
        if c == tip {
            return;
        }
        let (x, y) = ((c % NX) as i32, (c / NX) as i32);
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if 0 <= nx && nx < NX as i32 && 0 <= ny && ny < NY as i32 {
                let n = ny as usize * NX + nx as usize;
                if ink[n] && !seen[n] {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
    }
    panic!("the Soldier's rifle ink is not 4-connected to the body's ink");
}

fn bounds(loops: &[crate::visuals::tests::data::RowLoop]) -> [f32; 4] {
    let (mut b, mut first) = ([f32::MAX, f32::MAX, f32::MIN, f32::MIN], true);
    for l in loops {
        for p in &l.pts {
            if first {
                b = [p[0], p[1], p[0], p[1]];
            }
            first = false;
            b[0] = b[0].min(p[0]);
            b[1] = b[1].min(p[1]);
            b[2] = b[2].max(p[0]);
            b[3] = b[3].max(p[1]);
        }
    }
    b
}

#[test]
fn the_rifles_paint_where_they_painted_at_head() {
    // The arm adds under the rifle; it must not move it. Bounds at HEAD, tolerance 0.03 radii.
    for (name, want) in [
        ("Soldier", [0.2259, -0.84, 1.6097, -0.5454]),
        ("Sniper", [-0.6599, -0.7843, 1.8945, -0.6]),
    ] {
        let got = bounds(&layer(&row(name), "rifle").loops);
        for k in 0..4 {
            assert!(
                (got[k] - want[k]).abs() <= 0.03,
                "{name} rifle bound {k} is {}, was {} at HEAD",
                got[k],
                want[k]
            );
        }
    }
    // The prone Sniper's rifle, from the pose's own layers.
    let prone = desc(BrushId(idx("Sniper") as u32))
        .poses
        .iter()
        .find(|p| p.name == "prone")
        .expect("a prone pose");
    let rifle = prone
        .layers
        .iter()
        .find(|l| l.tag == "rifle")
        .expect("a prone rifle");
    let want = [-0.1599, -0.484, 2.395, -0.3];
    let mut got = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for l in rifle.loops {
        for &(x, y) in l.pts {
            got[0] = got[0].min(x);
            got[1] = got[1].min(y);
            got[2] = got[2].max(x);
            got[3] = got[3].max(y);
        }
    }
    for k in 0..4 {
        assert!(
            (got[k] - want[k]).abs() <= 0.03,
            "prone rifle bound {k} is {}, was {} at HEAD",
            got[k],
            want[k]
        );
    }
}

#[test]
fn a_prone_snipers_arm_reaches_under_the_rifle() {
    let prone = desc(BrushId(idx("Sniper") as u32))
        .poses
        .iter()
        .find(|p| p.name == "prone")
        .expect("a prone pose");
    let body = prone
        .layers
        .iter()
        .find(|l| l.tag == "arm")
        .expect("a prone arm");
    // Arm centreline point, outside the prone ellipse (centre (0.1,-0.7), radii (1.4,0.68)).
    let p = [1.455f32, -0.348];
    let norm2 = ((p[0] - 0.1) / 1.4).powi(2) + ((p[1] + 0.7) / 0.68).powi(2);
    assert!(
        norm2 > 1.0,
        "prone probe {p:?} is inside the bare prone body"
    );
    let mut odd = false;
    for l in body.loops {
        let v = l.pts;
        for i in 0..v.len() {
            let a = v[i];
            let b = v[(i + 1) % v.len()];
            if (a.1 > p[1]) != (b.1 > p[1]) {
                let x = (b.0 - a.0) * (p[1] - a.1) / (b.1 - a.1) + a.0;
                if p[0] < x {
                    odd = !odd;
                }
            }
        }
    }
    assert!(odd, "prone body layer misses the arm probe {p:?}");
    assert!(
        seg_dist(p, [-0.1, -0.36], [2.35, -0.44]) < 0.12,
        "prone arm probe {p:?} is not under the prone rifle"
    );
}
