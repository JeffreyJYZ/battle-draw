//! The leap's bend of the Dragon's own body: the tail's curl and the head's chain.
//!
//! `dragonBean` (`c3e6031.pretty.js:22213`) rebuilds its tail chain and its head frame from
//! `tswing = sin(tail * PI)`, `jaws` and `pitch = head`. This port draws the body as one baked
//! loop, so the same transforms are applied to every point: the tail is shortened and lifted by
//! the bundle's `(1 - 0.35*tswing)` and `-0.9*tswing*s²`, and the head is translated with `n2`
//! and turned by the head frame's `-0.15*jaws + pitch`.

use super::{BrushId, LayerDesc, Leap, WalkDesc};
use crate::visuals::frame::{Frame, Part, bend};
use crate::visuals::motion::Motion;
use rune::shape::Path;

/// The neck's base, which the head chain turns about (`n0`, `:22213`).
pub const DRAGON_NECK_BASE: [f32; 2] = [0.65, -1.45];
/// The tail's base, which the sweep bends about (`prev`, `:22213`).
pub const DRAGON_TAIL_BASE: [f32; 2] = [-0.95, -1.2];
/// `n2` at `jaws = 0`, the head frame's rest pivot (`:1395-1408`).
pub const DRAGON_HEAD_REST: [f32; 2] = [1.45, -2.35];

/// One body point in the pose: the body's lift, the tail's curl, then the head chain.
///
/// The tail maps a rest point at chain parameter `s` to `x = -0.95 - 1.95*s*(1 - 0.35*tswing)`
/// and `y = y_rest - 0.9*tswing*s²` (`shader:1363-1389`). The head maps a rest point `g` to
/// `n2' + rot(g - n2_rest, 0.15*jaws - pitch)`, with `n2' = n0 + rot(n2(jaws) - n0, -0.55*pitch)`
/// (`shader:1395-1408`), weighted out toward the body so the two bends join continuously.
pub(crate) fn pose_point(p: [f32; 2], l: &Leap) -> [f32; 2] {
    let (x, y) = (p[0], p[1] + l.lift);
    let t = l.tswing * super::smoothstep(-1.0, -1.6, x);
    let p = if t != 0.0 {
        let s = (DRAGON_TAIL_BASE[0] - p[0]) / 1.95;
        [
            DRAGON_TAIL_BASE[0] + (x - DRAGON_TAIL_BASE[0]) * (1.0 - 0.35 * t),
            y - 0.9 * t * s * s,
        ]
    } else {
        [x, y]
    };
    if l.jaws == 0.0 && l.pitch == 0.0 {
        return p;
    }
    let w = super::smoothstep(DRAGON_NECK_BASE[0], DRAGON_NECK_BASE[0] + 0.8, p[0])
        * super::smoothstep(-1.0, -1.5, p[1]);
    if w <= 0.0 {
        return p;
    }
    let (ns, nc) = sincos(-super::DRAGON_NECK * l.pitch);
    let n2 = spin(
        [
            DRAGON_HEAD_REST[0] + 0.25 * l.jaws,
            DRAGON_HEAD_REST[1] + 0.4 * l.jaws,
        ],
        DRAGON_NECK_BASE,
        ns,
        nc,
    );
    let d = [n2[0] - DRAGON_HEAD_REST[0], n2[1] - DRAGON_HEAD_REST[1]];
    let (s, c) = sincos((0.15 * l.jaws - l.pitch) * w);
    let q = spin(p, DRAGON_HEAD_REST, s, c);
    [q[0] + d[0] * w, q[1] + d[1] * w]
}

/// `rot(p - pivot, a) + pivot`, the shader's `rot` about a pivot, with `a`'s sine and cosine
/// already taken so one point reuses them.
fn spin(p: [f32; 2], pivot: [f32; 2], s: f32, c: f32) -> [f32; 2] {
    let (dx, dy) = (p[0] - pivot[0], p[1] - pivot[1]);
    [pivot[0] + c * dx + s * dy, pivot[1] - s * dx + c * dy]
}

/// `a`'s sine and cosine for the small angles this bend uses (|a| <= 0.8), by their Taylor
/// series: the warp runs on every point of every Dragon, and the error (under 4e-4) is far
/// below one pixel of a body radius.
fn sincos(a: f32) -> (f32, f32) {
    let a2 = a * a;
    (
        a * (1.0 - a2 / 6.0 * (1.0 - a2 / 20.0)),
        1.0 - a2 / 2.0 * (1.0 - a2 / 12.0),
    )
}

/// One point of the leap, warped and taken into the field.
pub(super) fn field_at(f: &Frame, l: &Leap, p: [f32; 2]) -> [f32; 2] {
    let [x, y] = pose_point(p, l);
    f.at(x, y)
}

/// One layer's path for a Dragon in its leap: the baked loops with the pose's bend on every
/// point, plus the mouth as an even-odd hole so the field shows through the open jaw.
#[allow(clippy::too_many_arguments)] // The frame, pose and layer are each needed; grouping them only renames the fields.
pub(crate) fn layer_path(
    brush: BrushId,
    layer: &LayerDesc,
    f: &Frame,
    shift: (f32, f32),
    part: Part,
    m: &Motion,
    walk: &WalkDesc,
    eye_scale: f32,
) -> Path {
    if brush.0 != super::BRUSH_DRAGON || m.dragon.at_rest() {
        return crate::visuals::leg_path(brush, layer, f, shift, part, m, walk, eye_scale);
    }
    let leap = Leap::new(m.dragon, m.time, m.dart_seed);
    let mut path = Path::new();
    let mut any = false;
    for l in layer.loops {
        let cy = if l.pts.is_empty() {
            0.0
        } else {
            l.pts.iter().map(|p| p.1).sum::<f32>() / l.pts.len() as f32
        };
        let mut pts = Vec::with_capacity(l.pts.len());
        for &(px, py) in l.pts {
            let py = if eye_scale != 1.0 {
                cy + (py - cy) * eye_scale
            } else {
                py
            };
            let (x, y) = bend(px, py, shift, part);
            pts.push(field_at(f, &leap, [x, y]));
        }
        if pts.len() >= 3 {
            path = std::mem::take(&mut path).polygon(pts);
            any = true;
        }
    }
    // The body is the layer under the mouth; other layers have no fill there to cut, and
    // inking this contour on each of them would fill the hole with their rims.
    if any && layer.body && leap.jaws > 0.05 {
        let mouth = super::jaw::mouth_loop(f, &leap);
        if mouth.len() >= 3 {
            path = std::mem::take(&mut path).polygon(mouth);
        }
    }
    path
}
