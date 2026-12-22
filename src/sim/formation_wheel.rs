//! The drilled cohort's front wheel and contact reporting, split out of
//! `formation_sync.rs` to keep both files under the line cap.
//!
//! Mirrors `c3e6031.pretty.js:5916-5953` (the wheel), `reportContact`
//! `:2850-2862` and the angle helpers of module 376 (`:10776-10795`).

use crate::sim::fmath::Det;
use crate::sim::world::Cohort;
use std::f32::consts::{PI, TAU};

/// Extracted `c` (`c3e6031.pretty.js:10780-10788`): wrap an angle into
/// `[-pi, pi)`. The remainder is `det_fmod` because `%` lowers to the platform
/// `fmod`.
fn wrap_angle(a: f32) -> f32 {
    if a >= PI {
        if a < 3.0 * PI {
            return a - TAU;
        }
    } else {
        if a >= -PI {
            return a;
        }
        if a >= -3.0 * PI {
            return a + TAU;
        }
    }
    let a = (a + PI).det_fmod(TAU);
    if a < 0.0 { a + PI } else { a - PI }
}

/// Extracted `E.b` (`:10789-10791`): the signed shortest angle from `a` to `b`.
fn angle_diff(a: f32, b: f32) -> f32 {
    wrap_angle(b - a)
}

/// Extracted `E.e` (`:10792-10795`): turn `a` toward `b` by at most `step`.
fn turn_toward(a: f32, b: f32, step: f32) -> f32 {
    let d = angle_diff(a, b);
    wrap_angle(if d > step {
        a + step
    } else if d < -step {
        a - step
    } else {
        a + d
    })
}

/// Extracted `:2851`: a contact older than this restarts the streak clock.
const CONTACT_RESTART: f32 = 2.0;

/// Extracted `reportContact` (`:2850-2862`). A contact older than 2 s stamps
/// `contactSince = now` (`:2851`). While the age is fresh (<= 0.5 s) a farther
/// point is refused, so the stored point stays the nearest; an older age accepts
/// anything. The two tests are disjoint: the clock restarts only above 2 s, the
/// refusal only at or below 0.5 s.
pub(super) fn report_contact(c: &mut Cohort, x: f32, y: f32, now: f32) -> bool {
    if c.contact_age > CONTACT_RESTART {
        c.contact_since = now;
    }
    if c.contact_age <= 0.5 {
        let nx = x - c.cx;
        let ny = y - c.cy;
        let ox = c.contact_x - c.cx;
        let oy = c.contact_y - c.cy;
        if nx * nx + ny * ny > ox * ox + oy * oy {
            return false;
        }
    }
    c.contact_x = x;
    c.contact_y = y;
    c.contact_age = 0.0;
    true
}

/// Extracted drilled-formation wheel (`c3e6031.pretty.js:5916-5953`): pick the
/// object (contact point, else intel centroid), smooth the member pressure, latch
/// `wheeling` through its hysteresis, turn `front` toward the object, and set
/// `marching`.
pub(super) fn wheel(c: &mut Cohort, dt: f32) {
    let has_obj = if c.contact_age < 5.0 {
        c.obj_x = c.contact_x;
        c.obj_y = c.contact_y;
        true
    } else if c.has_intel {
        c.obj_x = c.intel_x;
        c.obj_y = c.intel_y;
        true
    } else {
        false
    };
    let ox = c.obj_x - c.cx;
    let oy = c.obj_y - c.cy;
    let obj_angle = oy.det_atan2(ox);
    let l = (dt / 0.5).min(1.0);
    c.calm_pressure_x += (c.pressure_x - c.calm_pressure_x) * l;
    c.calm_pressure_y += (c.pressure_y - c.calm_pressure_y) * l;
    c.calm_pressure_total += (c.pressure_total - c.calm_pressure_total) * l;
    let h = c.calm_pressure_x;
    let d = c.calm_pressure_y;
    let mag = (h * h + d * d).sqrt();
    let total = c.calm_pressure_total;
    let pressured = mag > 0.6;
    // The bundle writes `!(f >= 0.35 * m)` (`:5937`), which is true when
    // either side is NaN; `f < 0.35 * m` is false there, so compare explicitly.
    let weak = mag.partial_cmp(&(0.35 * total));
    if pressured && matches!(weak, None | Some(std::cmp::Ordering::Less)) {
        c.wheeling = false;
    } else if pressured || has_obj {
        let toward = if pressured { d.det_atan2(h) } else { obj_angle };
        let diff = angle_diff(c.front, toward).abs();
        if diff > 0.35 {
            c.wheeling = true;
        } else if diff < 0.04 {
            c.wheeling = false;
        }
        if c.wheeling {
            let rate = if c.in_contact { 0.4 } else { 0.9 };
            c.front = turn_toward(c.front, toward, rate * dt);
        }
    }
    let aligned = angle_diff(c.front, obj_angle).abs() < 0.3;
    c.marching = has_obj && !c.in_contact && aligned && ox * ox + oy * oy > 576.0;
}
