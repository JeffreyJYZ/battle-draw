//! One tick of the `Jt` state in [`super::Fx`], exact to the bundle's draw pass.

use super::{Env, angle_diff, cough_pulse, spring};
use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::unit_kind::UnitKind;
use crate::sim::world::Unit;
use std::f32::consts::PI;

#[path = "anim_fx_reset.rs"]
mod reset_mod;

/// Look spring stiffness and damping (`:26012-26013`).
const LOOK_K: f32 = 260.0;
const LOOK_D: f32 = 26.0;
/// Jolt spring (`:26185`), squash spring (`:26186`), sway spring (`:26194-26195`).
const JOLT_K: f32 = 260.0;
const JOLT_D: f32 = 13.0;
const SQUASH_K: f32 = 320.0;
const SQUASH_D: f32 = 12.0;
const SWAY_K: f32 = 90.0;
const SWAY_D: f32 = 6.0;
/// Cough span `w.a` (`:26202`, module 489 `O = 0.8`, `:12460`).
pub const COUGH_SPAN: f32 = 0.8;

pub(super) fn step(u: &mut Unit, dt: f32, env: Env) {
    let fresh = u.anim.fx.gen_id != u.generation;
    if fresh {
        reset_mod::reset(u);
    }
    let name = UNIT_DEFS[u.def].name.as_str();
    let kind = u.kind;
    let facing = u.facing;
    let walk = UNIT_DEFS[u.def].walk_speed.unwrap_or(60.0).max(1.0);
    let run = UNIT_DEFS[u.def].run_speed.unwrap_or(1.0).max(1e-3);
    let speed = u.vel.x.det_hypot(u.vel.y);

    // Look spring and facing sign (`:26006-26028`). The port has one drawn angle
    // (`facing`), so it is the `vt` target for every brush.
    let (mut look, mut look_v) = if fresh {
        (facing, 0.0)
    } else {
        (u.anim.fx.look, u.anim.fx.look_v)
    };
    if !look.is_finite() {
        look = facing;
    }
    let target = look + angle_diff(look, facing);
    spring(&mut look, &mut look_v, target, LOOK_K, LOOK_D, dt);
    let bt = look;
    let yt = bt.cos();
    let prev = if fresh {
        if yt >= 0.0 { 1.0 } else { -1.0 }
    } else {
        u.anim.fx.wt
    };
    let mut wt = if yt > 0.2 {
        1.0
    } else if yt < -0.2 {
        -1.0
    } else {
        prev
    };
    if kind == UnitKind::AntHill {
        wt = 1.0;
    }
    if !fresh && prev != wt {
        u.anim.sway_v += 5.0 * wt;
    }
    let kt = if wt > 0.0 { bt } else { PI - bt };
    let aim = kt.sin().atan2(kt.cos()).clamp(-1.1, 1.1);

    // Bt look tilt (`:26092-26104`).
    let mut tilt = 0.0f32;
    if reset_mod::is_bt(u) {
        let raw = if wt > 0.0 {
            angle_diff(0.0, bt)
        } else {
            angle_diff(PI, bt)
        };
        let e = (speed / run * 3.0).min(1.0);
        let mut b = raw.clamp(-1.75, 1.75) * e;
        if reset_mod::smooths_bt(u) {
            let tilt_prev = u.anim.fx.tilt;
            let mut tilt_s = tilt_prev;
            tilt_s += (b - tilt_s) * (8.0 * dt).min(1.0);
            u.anim.fx.tilt = tilt_s;
            b = tilt_s;
        }
        tilt = b;
    }

    // Ice slip and stun stagger (`:23884-23922`): bounded to the state this
    // sim carries (`goal_vel` from motion::apply, current velocity).
    let (def, heading) = (&UNIT_DEFS[u.def], u.facing);
    let prop = u.is_prop();
    let aquatic = def.name == "Piranha";
    let hopper = def.name == "Slime";
    let mut r = 0.0f32;
    let mut l = 0.0f32;
    if env.ice && !prop && !aquatic && !hopper && def.ice_grip.unwrap_or(0.2) < 0.5 && u.z <= 0.0 {
        let tx = u.vel.x - u.anim.fx.goal_vel.x;
        let ty = u.vel.y - u.anim.fx.goal_vel.y;
        r = (tx.det_hypot(ty) / (0.8 * walk)).clamp(0.0, 1.0);
        l = ((tx * heading.cos() + ty * heading.sin()) / walk).clamp(-1.0, 1.0);
    }
    let slip_prev = u.anim.fx.slip;
    let slip = slip_prev + (r - slip_prev) * (8.0 * dt).min(1.0);
    let slip_tilt = 0.35 * -l * slip;
    let h_t = if u.stun > 0.0 && u.z <= 0.0 && !u.hurled && !prop {
        ((speed - 8.0).max(0.0) / (0.6 * walk)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let stagger = u.anim.fx.stagger + (h_t - u.anim.fx.stagger) * (8.0 * dt).min(1.0);

    // Gait lean (`:26154-26158`). `Wt` is the published strideSize, `Kt` the
    // stridePhase, and `Xt` the gait.heavy weight (Dragon `:1504`, Giant `:21413`).
    let kt_phase = u.anim.walk_phase;
    let stride = u.anim.stride_size;
    let heavy = if matches!(name, "Dragon" | "Giant") {
        1.0
    } else {
        0.0
    };
    let xt = heavy * stride.min(1.0);
    let mut lean =
        (kt_phase.sin() * (0.07 + 0.09 * xt) * stride + (0.05 * stride).min(0.12) + 0.08 * xt) * wt;
    // Stun velocity tilt (`:26171-26172`).
    if u.stun > 0.0 {
        let t = u.vel.x * wt;
        lean += (t / 300.0).clamp(-0.45, 0.45) * wt;
    }
    lean += slip_tilt;
    lean += tilt;

    // Hit impulse and springs (`:26178-26199`).
    if u.hit_at > u.anim.fx.seen_hit {
        u.anim.fx.seen_hit = u.hit_at;
        let pow = u.anim.fx.hit_pow;
        let dx = u.anim.fx.hit_dx;
        u.anim.fx.jolt_v += dx * pow * 9.0;
        u.anim.fx.squash_v -= 6.0 * pow;
        u.anim.sway_v -= dx * pow * 9.0 * 1.5;
    }
    let (mut jolt, mut jolt_v) = (u.anim.fx.jolt, u.anim.fx.jolt_v);
    spring(&mut jolt, &mut jolt_v, 0.0, JOLT_K, JOLT_D, dt);
    let (mut sq, mut sq_v) = (u.anim.fx.squash_a, u.anim.fx.squash_v);
    spring(&mut sq, &mut sq_v, 0.0, SQUASH_K, SQUASH_D, dt);
    u.anim.sway_v -= 0.045 * (u.vel.x - u.anim.last_vx);
    u.anim.last_vx = u.vel.x;
    let sway_target = (2.0 * kt_phase).sin() * stride * 0.12;
    let (mut sway, mut sway_v) = (u.anim.sway, u.anim.sway_v);
    spring(&mut sway, &mut sway_v, sway_target, SWAY_K, SWAY_D, dt);
    sway = sway.clamp(-0.9, 0.9);
    lean += jolt;
    if kind == UnitKind::AntHill {
        lean = 0.0;
    }
    // Cough tilt (`:26201-26204`), gated by `ut` past onset and `coughAt > 0`.
    if env.plague && u.cough_at > 0.0 {
        let t = (env.time - u.cough_at) / COUGH_SPAN;
        if t < 1.0 {
            lean += (0.12 * (PI * t).sin() + 0.32 * cough_pulse(t)) * wt;
        }
    }

    let fx = &mut u.anim.fx;
    fx.look = look;
    fx.look_v = look_v;
    fx.wt = wt;
    fx.aim = aim;
    fx.slip = slip;
    fx.stagger = stagger;
    fx.jolt = jolt;
    fx.jolt_v = jolt_v;
    fx.squash_a = sq;
    fx.squash_v = sq_v;
    fx.lean = lean;
    u.anim.sway = sway;
    u.anim.sway_v = sway_v;
}
