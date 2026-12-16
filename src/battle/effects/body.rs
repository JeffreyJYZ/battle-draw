//! The falling body: the reference's `writeBody` (`c3e6031.pretty.js:27603-27707`), which draws a
//! corpse's own silhouette for its first moments.
//!
//! A dead unit is drawn twice over its life: the bundle calls `writeBody` while `h < 1.1`
//! (`Zt`, `:25037`, the bridge at `:27206-27219`) and `writeGhosts` always draws a ghost from
//! `h = 0.35` (`:27220`). So for the first `0.35 s` **only the body is on screen**, and this port
//! drew only the ghost: ages `0..0.35` were blank.
//!
//! The body's animation is the reference's own: it topples over `0.24 s` (`:27615-27618`,
//! `R = min(1, e/fallTime)`, `L = R^2`), tips by `1.45 * fall * L`, squashes, and settles with
//! `sin(PI*N/Vt)*(1 - N/Vt)` over `Vt = 0.16 s` (`:25036`, `:27620-27622`); it then fades over
//! `0.75`+`0.35 s` and by the remaining-meat factor `(0.3 + 0.7*H)` (`:27634-27636`). Its quad is
//! `3*r` across and `2*r` up, centred `1.345*r` above the feet (`:27693-27694` with `zt` at
//! `:25019`) — the same quad the living unit used. A slot the bundle marks `raised` skips
//! `writeBody` altogether (`:27206`).

use super::POP_FADE;
use super::place::Frame;
use crate::visuals::Loop;

/// Extracted: the topple's length, `0.24 * (giant ? 1.6 : 1)` (`:27615`).
pub const FALL_TIME: f32 = 0.24;
/// Extracted: how much longer a giant takes to fall (`:27615`).
pub const FALL_GIANT: f32 = 1.6;
/// Extracted: the settling-bounce window, `Vt` (`:25036`).
pub const SETTLE: f32 = 0.16;
/// Extracted: `BEAN_LIFT`, the bean's centre over its feet in body radii (`:25019`).
pub const BEAN_LIFT: f32 = 1.345;
/// Extracted: `UNIT_EXTENT`, the unit quad's half-size in body radii (`:22213`).
pub const UNIT_EXTENT: (f32, f32) = (3.0, 2.0);
/// Extracted: a humanoid's tip, `1.45 * fall * L` (`:27651`).
pub const TIP: f32 = 1.45;
/// Extracted: a beast's tip, `0.06 * fall * L` (`:27649`).
pub const TIP_BEAST: f32 = 0.06;

/// The brush indices the bundle's `be()` calls four-legged (`:25033`): Cavalry, Boar, Rat, Ant,
/// Alligator, Piranha, Cheetah and Dragon. They take the beast branch, which barely turns.
pub const BEAST_BRUSHES: [u32; 8] = [6, 8, 9, 10, 12, 13, 15, 20];
/// The Giant brush, which falls `1.6` times slower (`:27615`).
const GIANT_BRUSH: u32 = 19;
/// The Slime brush, which squashes instead of toppling (`:27644-27647`).
const SLIME_BRUSH: u32 = 17;

/// Where a corpse lies at `age` seconds.
pub struct Body {
    pub frame: Frame,
}

/// Whether `brush` topples with the beast branch (`be(v) || Ape`, `:27637`).
pub fn is_beast(brush: u32) -> bool {
    BEAST_BRUSHES.contains(&brush)
}

/// The corpse's quad at `age` seconds, or `None` past the body's `1.1 s` window.
///
/// `radius` is the dead unit's body radius; `facing` decides which way it topples, which is this
/// sim's nearest field to the bundle's `fall[i]` (`+-1`, `:15489`).
pub fn pose(age: f32, x: f32, y: f32, radius: f32, facing: f32, brush: u32) -> Option<Body> {
    if !(0.0..super::POP_TTL).contains(&age) {
        return None;
    }
    let fall_time = FALL_TIME
        * if brush == GIANT_BRUSH {
            FALL_GIANT
        } else {
            1.0
        };
    let r = (age / fall_time).min(1.0);
    let l = r * r;
    let n = age - fall_time;
    // `sin(PI*N/Vt) * (1 - N/Vt)` over `N` in `[0, Vt)` (`:27620-27622`).
    let p = if (0.0..SETTLE).contains(&n) {
        (std::f32::consts::PI * n / SETTLE).sin() * (1.0 - n / SETTLE)
    } else {
        0.0
    };
    let fall = if facing.cos() >= 0.0 { 1.0 } else { -1.0 };
    let lift = BEAN_LIFT * radius;
    let (cx, cy, tilt, across, up) = if brush == SLIME_BRUSH {
        // A slime squashes rather than topples (`:27645-27647`).
        let z = 1.0 - 0.7 * l + 0.15 * p;
        (x, y - lift * z, 0.0, 1.0 + 0.6 * l, z)
    } else if is_beast(brush) {
        // Four legs barely turn (`:27649`).
        let z = 1.0 - 0.12 * p;
        (x, y - lift * z, TIP_BEAST * fall * l, 1.0, z)
    } else {
        // Upright: tips `1.45*fall*L`, squashes `1-0.3P`, widens `1+0.15P`, swings about the feet
        // and settles `0.15*r*L` lower (`:27651-27656`).
        let z = 1.0 - 0.3 * p;
        let wide = 1.0 + 0.15 * p;
        let b = TIP * fall * l;
        let leg = lift * z;
        (
            x + b.sin() * leg,
            y - b.cos() * leg - 0.15 * radius * l,
            b,
            wide,
            z,
        )
    };
    Some(Body {
        frame: Frame {
            cx,
            cy,
            sx: UNIT_EXTENT.0 * radius * across,
            sy: UNIT_EXTENT.1 * radius * up,
            angle: tilt,
            // A silhouette point is in body radii from the feet and the quad is centred
            // `BEAN_LIFT` radii up, so readings shift up by that much to reach quad-local units.
            offset: (0.0, BEAN_LIFT),
        },
    })
}

/// Paint a corpse: the brush's own silhouette, filled in the unit's own tint at `alpha`.
///
/// `loops` is `crate::visuals::silhouette(brush)`, so the corpse *is* the silhouette the living
/// unit drew rather than a second, hand-kept shape.
pub fn draw(
    sh: &mut rune::Shape,
    b: &Body,
    loops: &[Loop],
    facing: f32,
    tint: (f32, f32, f32),
    alpha: f32,
) {
    if alpha <= 0.0 || loops.is_empty() || b.frame.sy <= 0.0 {
        return;
    }
    let (sn, cs) = b.frame.angle.sin_cos();
    let mut all: Vec<[f32; 2]> = Vec::with_capacity(512);
    for l in loops {
        if l.pts.len() < 3 {
            continue;
        }
        for &(px, py) in l.pts {
            // Body radii into the unit quad's own units, then the quad's turn (`:22207`).
            let gx = px / UNIT_EXTENT.0;
            let gy = (py + BEAN_LIFT) / UNIT_EXTENT.1;
            let u = gx * facing * b.frame.sx;
            let v = gy * b.frame.sy;
            all.push([b.frame.cx + u * cs - v * sn, b.frame.cy + u * sn + v * cs]);
        }
    }
    if all.is_empty() {
        return;
    }
    // One compound path under the even-odd rule, so an eye socket cuts as it did in life.
    let path = rune::shape::Path::new().polygon(all);
    *sh = std::mem::take(sh).fill_path_with(
        &path,
        rune::shape::FillRule::EvenOdd,
        rune::Color {
            r: tint.0,
            g: tint.1,
            b: tint.2,
            a: alpha,
        },
    );
}

/// The corpse's fade at `age`: full to `0.75 s`, gone over the last `0.35 s`, times the meat
/// factor `(0.3 + 0.7 * H)` (`c3e6031.pretty.js:27634-27636`). `H` is the remaining meat fraction
/// the sim publishes on the corpse; an untouched body stays at full alpha, a banked one keeps
/// only 30%.
const MEAT_FLOOR: f32 = 0.3;
const MEAT_SCALE: f32 = 0.7;

pub fn fade(age: f32, meat: f32) -> f32 {
    let hold = (1.0 - ((age - super::POP_FADE_FROM) / POP_FADE).max(0.0)).clamp(0.0, 1.0);
    hold * (MEAT_FLOOR + MEAT_SCALE * meat.clamp(0.0, 1.0))
}
