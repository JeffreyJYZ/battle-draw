//! The leap's bend of the Dragon's own body: the tail's sweep and the head's turn.
//!
//! `dragonBean` (`c3e6031.pretty.js:22213`) rebuilds its tail chain and its head frame from
//! `tswing = sin(tail * PI)` and `pitch = head`. This port draws the body as one baked loop, so
//! the same two motions are applied as a bend of every point: the tail weight grows behind the
//! tail's base and the head weight ahead of the neck's, and the body's lift shifts the whole unit.

use super::{BrushId, LayerDesc, Leap, WalkDesc};
use crate::visuals::frame::{Frame, Part, bend};
use crate::visuals::motion::Motion;
use rune::shape::Path;

/// The neck's base, which the head turns about (`n0`, `:22213`).
pub const DRAGON_NECK_BASE: [f32; 2] = [0.65, -1.45];
/// The tail's base, which the sweep bends about (`prev`, `:22213`).
pub const DRAGON_TAIL_BASE: [f32; 2] = [-0.95, -1.2];

/// The leap's bend of one point, in body radii: the body's lift, the tail's sweep about its base
/// (weighted back from it), then the neck bending `DRAGON_NECK` of the head's pitch one way and
/// the head turning the whole of it back about the neck's top.
fn warp(x: f32, y: f32, l: &Leap) -> (f32, f32) {
    let p = [x, y + l.lift];
    let t = l.tswing;
    let p = if t != 0.0 {
        let w = super::smoothstep(-1.0, -1.6, p[0]);
        if w > 0.0 {
            let (s, c) = sincos(-0.5 * t * w);
            spin(p, DRAGON_TAIL_BASE, s, c)
        } else {
            p
        }
    } else {
        p
    };
    if l.pitch == 0.0 {
        return (p[0], p[1]);
    }
    // `n1 = n0 + rot(n1 - n0, -pitch * DRAGON_NECK * 0.6)`, `n2` by the whole of it, and the
    // head `h = rot(g - n2, pitch) / DRAGON_HEAD` (`:22213`).
    let w = super::smoothstep(DRAGON_NECK_BASE[0], DRAGON_NECK_BASE[0] + 0.8, p[0])
        * super::smoothstep(-1.0, -1.5, p[1]);
    if w <= 0.0 {
        return (p[0], p[1]);
    }
    let (s, c) = sincos(-super::DRAGON_NECK * l.pitch * w);
    let p = spin(p, DRAGON_NECK_BASE, s, c);
    let n2 = spin(
        [1.45 + 0.25 * l.jaws, -2.35 + 0.4 * l.jaws],
        DRAGON_NECK_BASE,
        s,
        c,
    );
    let hw = super::smoothstep(1.2, 1.9, p[0]) * super::smoothstep(-1.4, -1.9, p[1]);
    let p = if hw > 0.0 {
        let (s, c) = sincos(l.pitch * hw);
        spin(p, n2, s, c)
    } else {
        p
    };
    (p[0], p[1])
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
    let (x, y) = warp(p[0], p[1], l);
    f.at(x, y)
}

/// One layer's path for a Dragon in its leap: the baked loops with the pose's bend on every
/// point; anything else, and a Dragon at rest, is the ordinary path.
pub(crate) fn layer_path(
    brush: BrushId,
    layer: &LayerDesc,
    f: &Frame,
    shift: (f32, f32),
    part: Part,
    m: &Motion,
    walk: &WalkDesc,
) -> Path {
    if brush.0 != super::BRUSH_DRAGON || m.dragon.at_rest() {
        return crate::visuals::leg_path(brush, layer, f, shift, part, m, walk);
    }
    let leap = Leap::new(m.dragon, m.time, m.dart_seed);
    let mut path = Path::new();
    for l in layer.loops {
        let mut pts = Vec::with_capacity(l.pts.len());
        for &(px, py) in l.pts {
            let (x, y) = bend(px, py, shift, part);
            pts.push(field_at(f, &leap, [x, y]));
        }
        if pts.len() >= 3 {
            path = std::mem::take(&mut path).polygon(pts);
        }
    }
    path
}
