//! Pure math helpers for `anim_fx`: the bundle's angle wrap, `Ge` spring and
//! cough pulse (`c3e6031.pretty.js:10780-10791`, `:25137-25146`, `:25163-25168`).

use std::f32::consts::PI;

/// The bundle's angle wrap `c` (`:10780-10791`).
pub fn wrap_angle(a: f32) -> f32 {
    let tau = 2.0 * PI;
    if a >= PI {
        if a < 3.0 * PI {
            return a - tau;
        }
    } else if a >= -PI {
        return a;
    } else if a >= -3.0 * PI {
        return a + tau;
    }
    let mut x = (a + PI) % tau;
    if x < 0.0 {
        x += tau;
    }
    x - PI
}

/// `d.b(t, e)` (`:10789-10791`): the signed angle from `a` to `b`.
pub fn angle_diff(a: f32, b: f32) -> f32 {
    wrap_angle(b - a)
}

/// The bundle's `Ge` spring integrator (`:25163-25168`): at most eight
/// semi-implicit Euler steps of at most `1/120` s.
pub fn spring(x: &mut f32, v: &mut f32, target: f32, k: f32, d: f32, dt: f32) {
    if dt <= 0.0 {
        return;
    }
    let n = (dt / (1.0 / 120.0)).ceil().min(8.0);
    let c = if n > 0.0 { dt / n } else { 0.0 };
    for _ in 0..n as u32 {
        *v += (k * (target - *x) - d * *v) * c;
        *x += *v * c;
    }
}

/// The cough pulse envelope `Ie` (`:25137-25146`), `Pe = [0.05, 0.36, 0.62]`.
pub fn cough_pulse(t: f32) -> f32 {
    let mut e = 0.0f32;
    for n in [0.05f32, 0.36, 0.62] {
        let a = t - n;
        if (0.0..0.18).contains(&a) {
            let pulse = if a < 0.03 {
                a / 0.03
            } else {
                1.0 - (a - 0.03) / 0.15
            };
            e = e.max(pulse);
        }
    }
    e * (1.0 - 0.3 * t)
}
