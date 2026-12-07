//! Puff geometry: every kind's sub-quads recomputed from age, exactly as the bundle draws them.
//!
//! The bundle stores one entry per emission - an anchor, an angle, a size and a spawn time -
//! and never a velocity. `writeMuzzleSmoke` then dispatches on kind and each writer builds its
//! sub-quads from the normalized age (`:27010-27026`):
//! - `writeLandingDust` (`:27818-27837`),
//! - `writeExitSpray` for Splash/Steam (`:27839-27862`),
//! - `writeSmokeTrail` for Trail (`:27106-27134`).

/// One drawn sub-quad: centre, half-size and an alpha factor over the kind's base alpha.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quad {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub alpha: f32,
}

/// Dust sub-quads per entry: two sides, three rings (`:27823-27824`).
pub const DUST_QUADS: usize = 6;
/// Exit-spray sub-quads per entry (`:27846`).
pub const SPRAY_QUADS: usize = 6;
/// Most trail sub-quads one entry may draw (`:27108`).
pub const TRAIL_MAX: usize = 16;
/// Trail length per sub-puff (`:27108`).
pub const TRAIL_SPACING: f32 = 2.5;

/// Landing dust at `age` seconds: `writeLandingDust` (`:27818-27837`).
///
/// `c = 1-(1-o)^2`, `h = (4+5q+14c)*n`, `y = -(2+1.5q+5c)*n`, size `(3.5+4c-0.8q)*n`
/// (`:27820-27835`), alpha `1-o` (`:27821`).
pub fn dust(x: f32, y: f32, size: f32, age: f32, out: &mut [Quad]) -> usize {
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
/// `1-r^2` (`:27844`). `c` is the ring-slot hash `fract(43758.5453*sin(12.9898*(l+1)+78.233q))`
/// (`:27847`).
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
        };
    }
    SPRAY_QUADS
}

/// Smoke trail at `age` seconds: `writeSmokeTrail` (`:27106-27134`).
///
/// Count `min(16, max(1, round(size/2.5)))` (`:27108`); sub-puff `n = ((q+0.5)/count)*size`
/// along the stored angle (`:27119-27121`); lateral `w = 3*sin(0.09x + 0.07y)*sqrt(r)`
/// (`:27122`); drop `-8 - 8*sqrt(r)` (`:27125`); size `1.6*(1+1.2*sqrt(r))` (`:27112`);
/// alpha `(1-r)^2 * min(1, 20r)` (`:27113-27116`).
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
        };
    }
    count
}
