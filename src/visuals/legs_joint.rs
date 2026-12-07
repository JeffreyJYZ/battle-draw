//! The joint a beast's leg bends at, and the outline drawn around it.
//!
//! The shader draws a beast's leg from its hip to its foot as one `sdTaper` (a boar, a giant) or as
//! two tapers through a joint (`c3e6031.pretty.js:22213`):
//!
//! - a cheetah's leg is `min(sdTaper(g, hip, knee, ...), sdTaper(g, knee, foot, ...))` with its knee
//!   at `mix(hip, foot, 0.5) + vec2(fore ? -0.08 : 0.12, 0.0)` (plus a crouch drop and a gallop
//!   tuck, both of which need `pose.w`, which the snapshot does not publish);
//! - an ape's is `apeLimbD(g, hipK, foot, 0.12, 0.34, 0.22)`, bent at its middle by 0.12 along the
//!   limb's normal: `a + d * 0.5 + normalize(vec2(-d.y, d.x)) * bend`.
//!
//! `legs.rs` redraws each leg from its baked ends. This is the joint between them, so the redraw
//! bends where the shader bends it instead of running hip to ankle in a straight taper.

use super::legs::LegEnds;
use crate::visuals::BrushId;

/// A bend in a beast's leg: where it is and how thick the limb is there (a half-width, as
/// `sdTaper`'s own radius).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegJoint {
    pub at: [f32; 2],
    pub w: f32,
}

/// The Cheetah's catalogue index: its leg bends at a knee.
const CHEETAH: u32 = 15;
/// The Ape's: its leg bends at an elbow.
const APE: u32 = 11;

fn unit(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    let d = [b[0] - a[0], b[1] - a[1]];
    let n = d[0].hypot(d[1]).max(1e-4);
    [d[0] / n, d[1] / n]
}

/// The joint `brush`'s leg bends at, with its ankle at `ankle`: a cheetah's knee, an ape's elbow.
/// `None` for a leg the shader draws as one straight taper (a boar's, a giant's).
pub fn leg_joint(brush: BrushId, e: &LegEnds, ankle: [f32; 2]) -> Option<LegJoint> {
    // The limb's middle, and the width it tapers to there: the baked ends' mean.
    let mid = [(e.hip[0] + ankle[0]) * 0.5, (e.hip[1] + ankle[1]) * 0.5];
    let w = (e.w0 + e.w1) * 0.25;
    match brush.0 {
        CHEETAH => {
            // Fore legs are drawn ahead of the hips, hind behind: the shader's fore flag.
            let fore = e.hip[0] > 0.0;
            let off = if fore { -0.08 } else { 0.12 };
            Some(LegJoint {
                at: [mid[0] + off, mid[1]],
                w,
            })
        }
        APE => {
            let n = unit(e.hip, ankle);
            // The shader's normal is (-d.y, d.x), the limb's left as it hangs.
            Some(LegJoint {
                at: [mid[0] - n[1] * 0.12, mid[1] + n[0] * 0.12],
                w,
            })
        }
        _ => None,
    }
}

/// A giant's stomp lift through the stomp (`more.z` 3..4, so `stomp_t` 0..1): its front foot comes
/// up over the first `GIANT_STOMP_HIT` (0.5714) and is stamped down just after (`:22213`).
///
/// Not yet reachable from a draw: no snapshot field publishes `more.z`, so the front leg draws only
/// its walk raise.
pub fn giant_stomp_raise(stomp_t: f32) -> f32 {
    const HIT: f32 = 0.5714;
    if stomp_t <= 0.0 || stomp_t >= 1.0 {
        return 0.0;
    }
    let ramp = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    if stomp_t < HIT {
        ramp(0.0, HIT, stomp_t)
    } else {
        1.0 - ramp(HIT, HIT + 0.05, stomp_t)
    }
}

/// The leg's outline: the hip's cap fixed, the ankle's cap at `ankle`, and, when the leg bends, the
/// two segments joined at `joint` with a mitred corner.
pub fn leg_outline(e: &LegEnds, ankle: [f32; 2], joint: Option<LegJoint>) -> Vec<[f32; 2]> {
    let (h, a) = (e.w0 * 0.5, e.w1 * 0.5);
    let Some(j) = joint else {
        let u = unit(e.hip, ankle);
        let v = [-u[1], u[0]];
        let at = |along: f32, across: f32| {
            [
                ankle[0] + u[0] * along + v[0] * across,
                ankle[1] + u[1] * along + v[1] * across,
            ]
        };
        return vec![
            at(a * 0.6, 0.0),
            at(0.0, a),
            [e.hip[0] + v[0] * h, e.hip[1] + v[1] * h],
            e.hip,
            [e.hip[0] - v[0] * h, e.hip[1] - v[1] * h],
            at(0.0, -a),
        ];
    };
    let u1 = unit(e.hip, j.at);
    let u2 = unit(j.at, ankle);
    let v1 = [-u1[1], u1[0]];
    let v2 = [-u2[1], u2[0]];
    // The corner's offset: the two edges' offset lines meet on the bisector, further out by
    // 1 / cos(half the bend), capped so a sharp bend cannot spike.
    let mut bis = [v1[0] + v2[0], v1[1] + v2[1]];
    let bl = bis[0].hypot(bis[1]).max(1e-4);
    bis = [bis[0] / bl, bis[1] / bl];
    let cos_half = (bis[0] * v1[0] + bis[1] * v1[1]).max(0.25);
    let m = (j.w / cos_half).min(j.w * 2.0);
    let cap = |base: [f32; 2], u: [f32; 2], r: f32| [base[0] + u[0] * r, base[1] + u[1] * r];
    vec![
        cap(ankle, u2, a * 0.6),
        cap(ankle, v2, a),
        [j.at[0] + bis[0] * m, j.at[1] + bis[1] * m],
        [e.hip[0] + v1[0] * h, e.hip[1] + v1[1] * h],
        e.hip,
        [e.hip[0] - v1[0] * h, e.hip[1] - v1[1] * h],
        [j.at[0] - bis[0] * m, j.at[1] - bis[1] * m],
        cap(ankle, v2, -a),
    ]
}
