//! The Giant's tree club: the `role` branch of `giantBean`'s `giantClub` (`c3e6031.pretty.js:22213`).
//!
//! A Giant that has uprooted a tree carries it as its club (`role[i]`, `:21957`): `more.w` is the
//! club bit, and `giantClub` draws a whole uprooted tree when it is set. The tree is drawn in the
//! fist's own frame, `w = rot(g - fist, a)`:
//!
//! - a trunk from `(-0.3, 0)` to `(1.7, 0)`, three roots straggling out the back of the fist and
//!   two boughs at the far end;
//! - a canopy of four `smin`'d circles about `w - (1.9, 0)` (`:22213`), skipped when charred;
//! - the club's angle at rest is `-1.05` for a tree (`rest = more.w >= 1.5 ? -1.05 : 0.5`), carried
//!   upright against the shoulder; eating (`more.z` 2..3) tips it down to `0.06` at the feet.
//!
//! The port's `SnapMotion::giant_tree` is `role`: 1 a green tree, 2 a charred one. The bundle's
//! `more.w` kind is `2` for a tree and `4` for a charred one, so the port's role is mapped here.
//! A bare Giant (`role == 0`) draws the plain wooden club of `:2238-2243`. The club's angle
//! reads both pose channels: `giant_windup` raises it from `rest` to `-2.6`, then `giant_attack`
//! brings it down to `0.55` about a fist that travels `(0.62, -0.8) -> (0.45, -2.02)`.

use super::frame::Frame;
use super::giant_hoist::{TAPER_PTS, circle as circle_pts, mix, smoothstep, taper};
use super::motion::Motion;
use rune::shape::{FillRule, Path};
use std::sync::OnceLock;

/// Where the fist holds the club at rest, `GIANT_FIST` (`:22213`).
pub const GIANT_FIST: [f32; 2] = [0.62, -0.8];
/// The club's angle at rest while it carries a tree, `more.w >= 1.5 ? -1.05` (`:22213`).
pub const TREE_REST: f32 = -1.05;
/// A bare Giant's rest angle, `GIANT_CLUB_REST = 0.5` (`:22213`).
pub const REST_PLAIN: f32 = 0.5;
/// The overhead angle the wind-up reaches and the smash starts from, `-2.6` (`:2479-2480`).
pub const OVERHEAD: f32 = -2.6;
/// The angle the smash lands at and holds, `0.55` (`:2480-2482`).
pub const SMASH: f32 = 0.55;
/// `GIANT_SMASH`: the smash finishes this far through the attack pose (`:207`).
pub const GIANT_SMASH: f32 = 0.15;
/// `GIANT_HOLD`: the pose is held up to here, then eased back to rest (`:214`).
pub const GIANT_HOLD: f32 = 0.55;
/// The fist's overhead point, `vec2(0.45, -2.02)` (`:2486`).
pub const FIST_OVERHEAD: [f32; 2] = [0.45, -2.02];
/// The front arm's shoulder, `vec2(0.36, -1.22)` (`:2470`).
pub const ARM_SHOULDER: [f32; 2] = [0.36, -1.22];
/// The plain wooden club's colour, `WOOD = vec3(0.54, 0.35, 0.18)` (`:22213`).
pub const PLAIN_WOOD: (f32, f32, f32) = (0.54, 0.35, 0.18);
/// The fist the club shifts to while eating, `vec2(0.2, -0.22)` (`:22213`).
pub const EAT_FIST: [f32; 2] = [0.2, -0.22];
/// The club's angle while eating, `0.06` (`:22213`).
pub const EAT_ANGLE: f32 = 0.06;
/// The wood's colour, `vec3(0.45, 0.31, 0.2)` (`:22213`).
pub const TREE_BARK: (f32, f32, f32) = (0.45, 0.31, 0.2);
/// A charred tree's, `vec3(0.17, 0.14, 0.13)` (`:22213`).
pub const CHARRED_BARK: (f32, f32, f32) = (0.17, 0.14, 0.13);
/// The leaves' colour, `TREE_LEAF` (`:22213`), drawn at the `0.85` the shader inks them with.
pub const TREE_LEAF: (f32, f32, f32) = (0.33 * 0.85, 0.573 * 0.85, 0.275 * 0.85);

/// The shader's polynomial smooth minimum, as `giantClub` composes its canopy.
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - 0.25 * k * h * h
}

fn circle(p: [f32; 2], c: [f32; 2], r: f32) -> f32 {
    ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r
}

/// The club's canopy SDF at `w`, exactly the `canopy` term of `giantClub`: four circles about
/// `(1.9, 0)` joined by `smin` at `k = 0.1`, in the shader's own nesting.
pub fn club_canopy_sdf(w: [f32; 2]) -> f32 {
    let c = [w[0] - 1.9, w[1]];
    let a = smin(
        circle(c, [0.0, 0.0], 0.4),
        circle(c, [-0.18, -0.3], 0.29),
        0.1,
    );
    let b = smin(a, circle(c, [-0.14, 0.32], 0.27), 0.1);
    smin(b, circle(c, [0.3, 0.04], 0.26), 0.1)
}

/// The canopy's outline in club space, walked once and kept: for each of `N` rays from a point
/// inside it, the outermost crossing of [`club_canopy_sdf`], bisected (as `canopy.rs` does).
pub fn club_canopy_loop() -> &'static [[f32; 2]] {
    static L: OnceLock<Vec<[f32; 2]>> = OnceLock::new();
    L.get_or_init(|| {
        const N: usize = 48;
        const START: [f32; 2] = [1.9, 0.0];
        let mut out = Vec::with_capacity(N);
        for i in 0..N {
            let a = i as f32 / N as f32 * std::f32::consts::TAU;
            let (dx, dy) = (a.cos(), a.sin());
            let mut hit = 0.0f32;
            let mut prev = club_canopy_sdf(START);
            let mut r = 0.0f32;
            while r < 1.2 {
                r += 0.02;
                let d = club_canopy_sdf([START[0] + dx * r, START[1] + dy * r]);
                if prev < 0.0 && d >= 0.0 {
                    hit = r;
                }
                prev = d;
            }
            let (mut lo, mut hi) = ((hit - 0.02).max(0.0), hit);
            for _ in 0..8 {
                let mid = 0.5 * (lo + hi);
                if club_canopy_sdf([START[0] + dx * mid, START[1] + dy * mid]) < 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let r = 0.5 * (lo + hi);
            out.push([START[0] + dx * r, START[1] + dy * r]);
        }
        out
    })
}

/// How far into its meal the club's drawing is: `more.z` 2..3, shaped like the shader's
/// `smoothstep(0, 0.2, eat)` (`:22213`). The stomp (3..4) is not the arms: `lift` is zeroed there.
fn eating(m: &Motion) -> f32 {
    let lift = if m.lift >= 3.0 { 0.0 } else { m.lift };
    if lift >= 2.0 {
        smoothstep(0.0, 0.2, lift - 2.0)
    } else {
        0.0
    }
}

fn rest(m: &Motion) -> f32 {
    if m.tree != 0 { TREE_REST } else { REST_PLAIN }
}

/// The shader's angle table (`giantBean`, `:2476-2482`), before the eating mix:
/// `pose.w` carries the anticipation from `rest` to `-2.6`; once `pose.y` is armed the
/// pose falls `t = 1 - attack` from `-2.6` to `0.55` by `GIANT_SMASH`, dips no lower than
/// `0.49` while held, then eases to `0.5`.
fn raw_angle(m: &Motion) -> f32 {
    let attack = m.giant_attack.clamp(0.0, 1.0);
    if attack <= 0.0 {
        rest(m) + (OVERHEAD - rest(m)) * m.giant_windup.clamp(0.0, 1.0)
    } else {
        let t = 1.0 - attack;
        if t < GIANT_SMASH {
            let q = t / GIANT_SMASH;
            OVERHEAD + (SMASH - OVERHEAD) * q * q
        } else if t < GIANT_HOLD {
            SMASH
                - 0.06
                    * ((t - GIANT_SMASH) / (GIANT_HOLD - GIANT_SMASH) * std::f32::consts::PI).sin()
        } else {
            SMASH - 0.05 * smoothstep(GIANT_HOLD, 1.0, t)
        }
    }
}

/// The club's angle and fist: the angle table above, the fist's rise from `GIANT_FIST` to
/// `(0.45, -2.02)` through the shader's reversed-edge `smoothstep(rest - 0.1, -2.2, a)`
/// (`:2486`), and both dropped to the eating pose while `more.z` is 2..3.
fn pose(m: &Motion) -> (f32, [f32; 2]) {
    let a = raw_angle(m);
    let fist = mix(
        GIANT_FIST,
        FIST_OVERHEAD,
        smoothstep(rest(m) - 0.1, -2.2, a),
    );
    let eating = eating(m);
    (a + (EAT_ANGLE - a) * eating, mix(fist, EAT_FIST, eating))
}

/// The front arm the club is gripped in: `ogreArm(acc, g, vec2(0.36, -1.22), grip,
/// 0.32, 0.27, base, ...)` (`:2502`), painted after the club so it lies over the handle.
fn arm(shape: &mut rune::Shape, f: &Frame, fist: [f32; 2], skin: (f32, f32, f32)) {
    let mut pts = Vec::with_capacity(32);
    taper(&mut pts, ARM_SHOULDER, fist, 0.32, 0.27 * 0.9);
    circle_pts(&mut pts, fist, 0.27);
    let pts: Vec<[f32; 2]> = pts.iter().map(|&p| f.at(p[0], p[1])).collect();
    fill(shape, &Path::new().polygon(pts), skin);
}

fn fill(shape: &mut rune::Shape, path: &Path, c: (f32, f32, f32)) {
    *shape = std::mem::take(shape).fill_path_with(
        path,
        FillRule::NonZero,
        rune::Color {
            r: c.0,
            g: c.1,
            b: c.2,
            a: 1.0,
        },
    );
}

/// The Giant's club in its fist, drawn over its layers: an uprooted tree while `m.tree` is set,
/// otherwise the plain wooden club the bundle draws for every Giant (`:2238-2243`). The front
/// arm is painted last, over the handle, as in `giantBean` (`:2501-2502`).
pub(crate) fn club(shape: &mut rune::Shape, f: &Frame, m: &Motion) {
    // The shader draws the club in the living branch only (`if (undead) .. else ..`),
    // `:22213`: a risen Giant carries none.
    if m.undead {
        return;
    }
    let charred = m.tree == 2;
    let (a, fist) = pose(m);
    let (s, c) = a.sin_cos();
    // `w = rot(g - fist, a)` inverted: `g = fist + rot(w, -a)`.
    let at = |w: [f32; 2]| {
        let g = [fist[0] + c * w[0] - s * w[1], fist[1] + s * w[0] + c * w[1]];
        f.at(g[0], g[1])
    };
    let mut wood = Vec::with_capacity(64);
    if m.tree != 0 {
        // Trunk, three roots and two boughs, as one union.
        taper(&mut wood, [-0.3, 0.0], [1.7, 0.0], 0.22, 0.14);
        taper(&mut wood, [-0.3, 0.0], [-0.72, -0.2], 0.1, 0.03);
        taper(&mut wood, [-0.3, 0.05], [-0.7, 0.24], 0.09, 0.03);
        taper(&mut wood, [-0.25, 0.0], [-0.62, 0.02], 0.08, 0.025);
        taper(&mut wood, [1.3, 0.0], [1.85, -0.32], 0.07, 0.03);
        taper(&mut wood, [1.42, 0.0], [1.95, 0.28], 0.07, 0.03);
    } else {
        // The plain club: a handle poking out the back of the fist, and three twigs at its end.
        taper(&mut wood, [-0.48, 0.0], [1.7, 0.0], 0.1, 0.24);
        taper(&mut wood, [1.1, -0.1], [1.42, -0.42], 0.045, 0.045);
        taper(&mut wood, [1.38, 0.12], [1.7, 0.4], 0.045, 0.045);
        taper(&mut wood, [0.85, 0.05], [1.05, 0.28], 0.045, 0.045);
    }
    let mut path = Path::new();
    // Each piece is its own loop of one compound path: NonZero unions the overlaps.
    for piece in wood.chunks(TAPER_PTS) {
        path = path.polygon(piece.iter().map(|&p| at(p)).collect::<Vec<_>>());
    }
    let bark = if m.tree == 0 {
        PLAIN_WOOD
    } else if charred {
        CHARRED_BARK
    } else {
        TREE_BARK
    };
    fill(shape, &path, bark);
    if m.tree != 0 && !charred {
        let canopy: Vec<[f32; 2]> = club_canopy_loop().iter().map(|&p| at(p)).collect();
        fill(shape, &Path::new().polygon(canopy), TREE_LEAF);
    }
    arm(shape, f, fist, m.skin);
}
