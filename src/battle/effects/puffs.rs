//! Puff geometry: every kind's sub-quads recomputed from age, exactly as the bundle draws them,
//! and the `Smoke` quad sprite they are drawn with.
//!
//! The bundle stores one entry per emission - an anchor, an angle, a size and a spawn time - and
//! never a velocity. `writeMuzzleSmoke` then dispatches on kind and each writer builds its
//! sub-quads from the normalized age (`:27010-27026`):
//! - `writeLandingDust` (`:27818-27837`),
//! - `writeExitSpray` for Splash/Steam (`:27839-27862`),
//! - `writeSmokeTrail` for Trail (`:27106-27134`).
//!
//! Every one of them pushes `j.c.Smoke` (`:25013`, `Shape.Smoke = 14`), and the shader's
//! `v_shape == 14` branch is a soft, slightly lumpy disc, not a square:
//!
//! ```text
//! float d = length(v_local) + 0.08 * sin(atan(v_local.y, v_local.x) * 5.0 + v_extra * 6.0);
//! float a = (1.0 - smoothstep(0.35, 1.0, d)) * v_color.a;
//! ```
//!
//! `v_local` is the fragment's position inside the quad, `-1..1` either way, so the sprite fills
//! its quad and its edge is the `smoothstep`. `v_extra` is the entry's own depth key, the third
//! argument each writer passes (`(0.37*l + q)` and friends), which is what gives each lumpy puff
//! a different wobble and is therefore also its **orientation**: the sprite is radial, so the
//! only thing that turns it is that phase.

/// One drawn sub-quad: centre, half-size and an alpha factor over the kind's base alpha.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quad {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub alpha: f32,
    /// The entry's depth key, `v_extra` in the sprite (`:25013`'s `Smoke` branch). It turns the
    /// sprite's five lobes, so two quads with the same phase look identical.
    pub phase: f32,
}

/// Dust sub-quads per entry: two sides, three rings (`:27823-27824`).
pub const DUST_QUADS: usize = 6;
/// Exit-spray sub-quads per entry (`:27846`).
pub const SPRAY_QUADS: usize = 6;
/// Most trail sub-quads one entry may draw (`:27108`).
pub const TRAIL_MAX: usize = 16;
/// Trail length per sub-puff (`:27108`).
pub const TRAIL_SPACING: f32 = 2.5;
/// Sub-quads the generic smoke arm draws per entry (`:27057`).
pub const SMOKE_QUADS: usize = 3;
/// The sprite's lumpiness, `0.08` in the shader (`:25013`).
pub const LUMP: f32 = 0.08;
/// The sprite's lobe count, `5.0` in the shader (`:25013`).
pub const LOBES: f32 = 5.0;
/// The phase's speed in the sprite, `6.0` (`:25013`).
pub const PHASE_RATE: f32 = 6.0;
/// Where the sprite's edge starts easing, `0.35` (`:25013`).
pub const EDGE_IN: f32 = 0.35;

/// The `Smoke` sprite's boundary at a quad-local angle, in quad units (`-1..1`): the radius where
/// the shader's `1 - smoothstep(0.35, 1.0, d)` reaches half, i.e. `d = 0.675` (`:25013`).
///
/// The shader is `d = length(v_local) + 0.08 * sin(atan(y,x)*5 + phase*6)`, so the half-alpha
/// contour is `r = 0.675 - 0.08*sin(5a + 6*phase)`: a disc with five lobes, turned by `phase`.
pub fn smoke_radius(ang: f32, phase: f32) -> f32 {
    const HALF: f32 = 0.675;
    (HALF - LUMP * (ang * LOBES + phase * PHASE_RATE).sin()).max(0.05)
}

/// The `Smoke` sprite's own alpha at a quad-local reading `(x, y)` in `-1..1` (`:25013`).
/// The draw pass fills the sprite's half-alpha contour instead, so this is what a test reads it by.
#[cfg_attr(not(test), allow(dead_code))]
/// `1 - smoothstep(0.35, 1.0, length(v_local) + 0.08*sin(5*atan + 6*phase))`.
pub fn smoke_alpha(x: f32, y: f32, phase: f32) -> f32 {
    let d = (x * x + y * y).sqrt() + LUMP * (y.atan2(x) * LOBES + phase * PHASE_RATE).sin();
    (1.0 - smoothstep(EDGE_IN, 1.0, d)).max(0.0)
}

/// `smoothstep(e0, e1, x)`, as GLSL defines it.
#[cfg_attr(not(test), allow(dead_code))]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Landing dust at `age` seconds: `writeLandingDust` (`:27818-27837`).
///
/// `c = 1-(1-o)^2`, `h = (4+5q+14c)*n`, `y = -(2+1.5q+5c)*n`, size `(3.5+4c-0.8q)*n`
/// (`:27820-27835`), alpha `1-o` (`:27821`), depth key `.37*r + q + o` with `r` the ring slot
/// (`:27826`).
pub fn dust(x: f32, y: f32, size: f32, age: f32, seed: u32, out: &mut [Quad]) -> usize {
    let o = age / 0.55;
    if !(0.0..=1.0).contains(&o) {
        return 0;
    }
    let c = 1.0 - (1.0 - o) * (1.0 - o);
    let alpha = 1.0 - o;
    let mut n = 0;
    for side in [-1.0f32, 1.0] {
        for q in 0..3 {
            let q = q as f32;
            out[n] = Quad {
                x: x + side * (4.0 + 5.0 * q + 14.0 * c) * size,
                y: y - (2.0 + 1.5 * q + 5.0 * c) * size,
                size: (3.5 + 4.0 * c - 0.8 * q) * size,
                alpha,
                phase: 0.37 * f64::from(seed) as f32 + q + o,
            };
            n += 1;
        }
    }
    n
}

/// Exit spray at `age` seconds: `writeExitSpray` (`:27839-27862`).
///
/// `h = 1-(1-r)^2`, radial `f = (3+(10+10c)h)*size`, angle `m = angle + 0.9(q/5-0.5) +
/// 0.3(c-0.5)`, size `(1.4+1.4c)*size*(1-0.6r)`, drop `-8+10r^2*size` (`:27841-27860`), alpha
/// `1-r^2` (`:27844`), depth key `(0.37*l + q)` (`:27861`). `c` is the ring-slot hash
/// `fract(43758.5453*sin(12.9898*(l+1)+78.233q))` (`:27847`).
#[allow(clippy::too_many_arguments)] // mirrors the bundle emitter's scalar set (writeExitSpray)
pub fn spray(
    x: f32,
    y: f32,
    angle: f32,
    size: f32,
    age: f32,
    ttl: f32,
    seed: u32,
    out: &mut [Quad],
) -> usize {
    let r = age / ttl.max(1e-4);
    if !(0.0..=1.0).contains(&r) {
        return 0;
    }
    let h = 1.0 - (1.0 - r) * (1.0 - r);
    let alpha = 1.0 - r * r;
    for (q, slot) in out.iter_mut().enumerate() {
        let qf = q as f32;
        // The bundle hashes in doubles (`:27847`); f32 would land on a different fract.
        let arg = 12.9898f64 * (f64::from(seed) + 1.0) + 78.233 * f64::from(qf);
        let raw = 43758.5453f64 * arg.sin();
        let c = (raw - raw.floor()) as f32;
        let f = (3.0 + (10.0 + 10.0 * c) * h) * size;
        let m = angle + (0.9 * (qf / 5.0 - 0.5) + 0.3 * (c - 0.5));
        *slot = Quad {
            x: x + m.cos() * f,
            y: y + m.sin() * f - 8.0 + 10.0 * r * r * size,
            size: (1.4 + 1.4 * c) * size * (1.0 - 0.6 * r),
            alpha,
            phase: 0.37 * f64::from(seed) as f32 + qf,
        };
    }
    SPRAY_QUADS
}

/// Smoke trail at `age` seconds: `writeSmokeTrail` (`:27106-27134`).///
/// Count `min(16, max(1, round(size/2.5)))` (`:27108`); sub-puff `n = ((q+0.5)/count)*size`
/// along the stored angle (`:27119-27121`); lateral `w = 3*sin(0.09x + 0.07y)*sqrt(r)`
/// (`:27122`); drop `-8 - 8*sqrt(r)` (`:27125`); size `1.6*(1+1.2*sqrt(r))` (`:27112`);
/// alpha `(1-r)^2 * min(1, 20r)` (`:27113-27116`); depth key `(.13*r + .29*v) % 7` (`:27128`).
pub fn trail(x: f32, y: f32, angle: f32, size: f32, age: f32, out: &mut [Quad]) -> usize {
    let r = age / 1.4;
    if !(0.0..=1.0).contains(&r) {
        return 0;
    }
    let count = ((size / TRAIL_SPACING).round() as i32).clamp(1, TRAIL_MAX as i32) as usize;
    let (sn, cs) = angle.sin_cos();
    let d = r.sqrt();
    let size_out = 1.6 * (1.0 + 1.2 * d);
    let alpha = (1.0 - r) * (1.0 - r) * (20.0 * r).min(1.0);
    if alpha <= 0.0 {
        return 0;
    }
    for (q, slot) in out.iter_mut().enumerate().take(count) {
        let n = ((q as f32 + 0.5) / count as f32) * size;
        let px = x + cs * n;
        let py = y + sn * n;
        let w = 3.0 * (0.09 * px + 0.07 * py).sin() * d;
        *slot = Quad {
            x: px - sn * w,
            y: py + cs * w - 8.0 - 8.0 * d,
            size: size_out,
            alpha,
            phase: (0.13 * px + 0.29 * py) % 7.0,
        };
    }
    count
}

/// The generic smoke arm at `age` seconds (`c3e6031.pretty.js:27053-27077`):
/// three sub-quads fanning out along the stored angle, each delayed by `0.07`
/// and normalised over `0.9`, alpha `(1-t) * min(1, 12t)` and depth key
/// `0.37*seed + q`. Unlike the exit spray it has no ttl argument: the arm's own
/// window is the literal `1.1`.
pub fn smoke_quads(
    x: f32,
    y: f32,
    angle: f32,
    size: f32,
    age: f32,
    seed: u32,
    out: &mut [Quad],
) -> usize {
    if !(0.0..=1.1).contains(&age) {
        return 0;
    }
    let (sn, cs) = angle.sin_cos();
    let mut n = 0;
    for q in 0..SMOKE_QUADS {
        let qf = q as f32;
        let t = (age - 0.07 * qf) / 0.9;
        if !(0.0..=1.0).contains(&t) {
            continue;
        }
        let along = (3.0 + 3.0 * qf + 9.0 * t.sqrt()) * size;
        let across = 2.0 * (qf - 1.0) * size * t;
        out[n] = Quad {
            x: x + cs * along - sn * across,
            y: y + sn * along + cs * across - 8.0 - 12.0 * t * size,
            size: (3.0 + 6.0 * t) * size * (1.0 - 0.15 * qf),
            alpha: (1.0 - t) * (12.0 * t).min(1.0),
            phase: 0.37 * seed as f32 + qf,
        };
        n += 1;
    }
    n
}
