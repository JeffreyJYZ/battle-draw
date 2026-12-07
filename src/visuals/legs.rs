//! Beast legs redrawn as hip-to-ankle tapers, driven by the stride phase.
//!
//! The shader draws a beast's leg as `sdTaper` from a *fixed* hip to a moving ankle
//! (`c3e6031.pretty.js:22213`): a boar's `hipK = (x, -0.8)` and `foot = (x + st.x, -0.12 - st.y)`;
//! a giant's `ogreLeg(hip, ankle)` with `ankle = (hip.x + s, -0.34 - raise)`; a cheetah's leg
//! swinging about its hip; a rat's paddling feet; an ape's `apeLimbD(hipK, foot, ...)`.
//!
//! `assets/data/unit-geometry.json` carries two frozen outlines per limb and the walk table only
//! *translates* them, so the hip travels with the foot (`tools/geom/walk.ts` `LEG_APPROX`). This
//! redraws each leg from its own baked outline instead: the hip end (the top of the outline)
//! stays where the geometry put it, the ankle end (the bottom) takes the shader's `footStep`
//! offset, and the leg is a tapered quad between them.

use crate::visuals::frame::{Frame, layer_path};
use crate::visuals::motion::{Motion, Part};
use crate::visuals::{BrushId, LayerDesc, Loop, WalkDesc, foot_step};
use rune::shape::Path;

/// The beasts whose legs the shader tapers, by catalogue index: Boar, Rat, Ape, Cheetah, Giant.
const BEASTS: [u32; 5] = [8, 9, 11, 15, 19];
/// The Rat draws only a foot pair, so its `foot` layers are its legs.
const RAT: u32 = 9;

/// The two ends of a baked leg outline, in body radii: the hip it hangs from and the ankle it
/// swings, with the width across at each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegEnds {
    pub hip: [f32; 2],
    pub ankle: [f32; 2],
    pub w0: f32,
    pub w1: f32,
}

/// Whether this layer is a leg the shader steps for one of the five tapered beasts.
pub fn is_beast_leg(brush: BrushId, layer: &LayerDesc) -> bool {
    layer.limb >= 0
        && BEASTS.contains(&brush.0)
        && (layer.tag.starts_with("leg") || (brush.0 == RAT && layer.tag.starts_with("foot")))
}

/// The hip and ankle of a baked leg outline: the mean of its top slice and of its bottom slice,
/// each with the width that slice spans. A slice is a quarter of the outline's height.
pub fn leg_ends(loops: &[Loop]) -> Option<LegEnds> {
    let pts: Vec<(f32, f32)> = loops.iter().flat_map(|l| l.pts.iter().copied()).collect();
    if pts.len() < 3 {
        return None;
    }
    let (mut y0, mut y1) = (f32::MAX, f32::MIN);
    for p in &pts {
        y0 = y0.min(p.1);
        y1 = y1.max(p.1);
    }
    let span = (y1 - y0).max(1e-3);
    let slice = |lo: f32, hi: f32| {
        let (mut x0, mut x1, mut sy, mut n) = (f32::MAX, f32::MIN, 0.0f32, 0usize);
        for p in &pts {
            let t = (p.1 - y0) / span;
            if t >= lo && t <= hi {
                x0 = x0.min(p.0);
                x1 = x1.max(p.0);
                sy += p.1;
                n += 1;
            }
        }
        (n > 0).then(|| ((x0 + x1) * 0.5, sy / n as f32, x1 - x0))
    };
    let (hx, hy, hw) = slice(0.0, 0.25)?;
    let (ax, ay, aw) = slice(0.75, 1.0)?;
    Some(LegEnds {
        hip: [hx, hy],
        ankle: [ax, ay],
        w0: hw.max(0.12),
        w1: aw.max(0.06),
    })
}

/// The leg as a tapered hexagon: the ankle's cap at `shift` from where it was baked, the hip's
/// cap fixed. Six points, against the outline it replaces.
pub fn leg_quad(e: &LegEnds, shift: (f32, f32)) -> Vec<[f32; 2]> {
    let ankle = [e.ankle[0] + shift.0, e.ankle[1] + shift.1];
    let d = [ankle[0] - e.hip[0], ankle[1] - e.hip[1]];
    let len = d[0].hypot(d[1]).max(1e-3);
    let u = [d[0] / len, d[1] / len];
    let v = [-u[1], u[0]];
    let at = |base: [f32; 2], along: f32, across: f32| {
        [
            base[0] + u[0] * along + v[0] * across,
            base[1] + u[1] * along + v[1] * across,
        ]
    };
    let (h, a) = (e.w0 * 0.5, e.w1 * 0.5);
    vec![
        at(ankle, a * 0.6, 0.0),
        at(ankle, 0.0, a),
        at(e.hip, 0.0, h),
        e.hip,
        at(e.hip, 0.0, -h),
        at(ankle, 0.0, -a),
    ]
}

/// One leg layer's path: the redrawn taper for a beast's leg, the baked loops for everything
/// else (including a bean's feet, which are exact rigid offsets).
#[allow(clippy::too_many_arguments)]
pub(crate) fn leg_path(
    brush: BrushId,
    layer: &LayerDesc,
    f: &Frame,
    shift: (f32, f32),
    part: Part,
    m: &Motion,
    walk: &WalkDesc,
) -> Path {
    let mut path = Path::new();
    let ends = if is_beast_leg(brush, layer) {
        leg_ends(layer.loops)
    } else {
        None
    };
    match ends {
        Some(e) => {
            let ph = m.walk_phase + layer.limb as f32 * std::f32::consts::PI;
            let (sx, sy) = foot_step(ph);
            let amp = m.stride.clamp(0.0, 1.0);
            let shift = (sx * walk.reach * amp, -sy * walk.lift * amp);
            let pts: Vec<[f32; 2]> = leg_quad(&e, shift)
                .into_iter()
                .map(|p| f.at(p[0], p[1]))
                .collect();
            path.polygon(pts)
        }
        None => {
            layer_path(&mut path, layer.loops, f, shift, part);
            path
        }
    }
}

#[cfg(test)]
#[path = "tests/legs.rs"]
mod tests;
