//! Body-outline mask for the plague overlay: which fill is the body, and
//! whether a disc lies wholly on it.

use rune::shape::Op;

/// Index of the largest fill op near `centre`, flat or gradient: this unit's own
/// body. The shape is shared by the whole field, so it is gated by distance from
/// the unit's expected body centre rather than taken as the global maximum.
pub(super) fn body_op(shape: &rune::Shape, centre: [f32; 2], gate: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, op) in shape.ops.iter().enumerate() {
        let rings = match op {
            Op::FillCompound { contours, .. } | Op::FillCompoundGradient { contours, .. } => {
                contours
            }
            _ => continue,
        };
        let c = centroid(rings);
        let (dx, dy) = (c[0] - centre[0], c[1] - centre[1]);
        if dx * dx + dy * dy > gate * gate {
            continue;
        }
        let area: f32 = rings.iter().map(|r| ring_area(r)).sum();
        let keep = match best {
            Some((_, a)) => area > a,
            None => true,
        };
        if keep {
            best = Some((i, area));
        }
    }
    best.map(|(i, _)| i)
}

fn centroid(rings: &[Vec<[f32; 2]>]) -> [f32; 2] {
    let (mut x, mut y, mut n) = (0.0, 0.0, 0.0);
    for ring in rings {
        for p in ring {
            x += p[0];
            y += p[1];
            n += 1.0;
        }
    }
    if n > 0.0 { [x / n, y / n] } else { [0.0, 0.0] }
}

pub(super) fn rings_of(op: &Op) -> Vec<Vec<[f32; 2]>> {
    match op {
        Op::FillCompound { contours, .. } | Op::FillCompoundGradient { contours, .. } => {
            contours.clone()
        }
        _ => Vec::new(),
    }
}

fn ring_area(ring: &[[f32; 2]]) -> f32 {
    let mut a = 0.0;
    for i in 0..ring.len() {
        let p = ring[i];
        let q = ring[(i + 1) % ring.len()];
        a += p[0] * q[1] - q[0] * p[1];
    }
    (a * 0.5).abs()
}

/// Even-odd containment across every contour, the fill's own rule.
fn contains(rings: &[Vec<[f32; 2]>], p: [f32; 2]) -> bool {
    let mut inside = false;
    for ring in rings {
        for i in 0..ring.len() {
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                inside = !inside;
            }
        }
    }
    inside
}

/// A disc of `radius` at `p` is wholly on the fill: its centre is inside and no
/// contour edge passes within the radius.
pub(super) fn clears(rings: &[Vec<[f32; 2]>], p: [f32; 2], radius: f32) -> bool {
    if !contains(rings, p) {
        return false;
    }
    let r2 = radius * radius;
    for ring in rings {
        for i in 0..ring.len() {
            if seg_dist_sq(p, ring[i], ring[(i + 1) % ring.len()]) <= r2 {
                return false;
            }
        }
    }
    true
}

fn seg_dist_sq(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (abx, aby) = (b[0] - a[0], b[1] - a[1]);
    let (apx, apy) = (p[0] - a[0], p[1] - a[1]);
    let len2 = abx * abx + aby * aby;
    let t = if len2 > 0.0 {
        ((apx * abx + apy * aby) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = apx - abx * t;
    let dy = apy - aby * t;
    dx * dx + dy * dy
}
