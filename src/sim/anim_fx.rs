//! Per-unit draw state behind the remaining `Jt` terms of `writeUnits`.
//!
//! Bundle source `c3e6031.pretty.js`: look spring `:26006-26028`, slip/stagger
//! springs `:23884-23922`, gait lean `:26154-26158`, stun tilt `:26171-26172`,
//! throw spin `:26174`, slip/Bt `:26175-26176`, hit jolt `:26178-26199`,
//! AntHill zero `:26200` and cough tilt `:26201-26204`. The `Ge` integrator is
//! `:25163-25168`, `Ie` is `:25137-25146` and angle wrap `c` is `:10780-10791`.
//!
//! The springs step once per sim tick with the existing `Anim` clock, as mood,
//! sway and walk already do, so the golden trajectory (positions and health
//! only) cannot move from this state.

use crate::sim::plague;
use crate::sim::rng::Rng;
use crate::sim::unit::Unit;
use crate::sim::world::World;
use crate::types::Vec2;
use std::f32::consts::PI;

#[path = "anim_fx_math.rs"]
mod math;
pub use math::{angle_diff, cough_pulse, spring, wrap_angle};

#[path = "anim_fx_step.rs"]
mod step;

/// Step one unit's turn state with `env`; called from `anim::step_march_env`.
pub fn step_unit(u: &mut Unit, dt: f32, env: Env) {
    step::step(u, dt, env);
}

/// The render environment the turn step reads for one unit this tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct Env {
    /// World clock in seconds (`V` at `:25880`), for the cough curve.
    pub time: f32,
    /// Live ice under the unit (`ice.cells > 0 && ice.at(x, y) > 0`, `:23887-23893`).
    pub ice: bool,
    /// Plague past its 4 s onset (`w.e`, `:25985`).
    pub plague: bool,
}

impl Env {
    /// Read the environment for unit `i` from the world.
    pub fn of(w: &World, i: usize) -> Self {
        let u = &w.units[i];
        Self {
            time: w.time,
            ice: w.ice.cells() > 0 && w.ice.hp_at(u.pos) > 0.0,
            plague: plague::past_onset(w, i),
        }
    }
}

/// Per-unit draw state and the sim inputs the turn terms read.
#[derive(Clone, Copy, Debug)]
pub struct Fx {
    /// Generation the springs were reset for (`U !== D`, `:25920`).
    pub gen_id: u32,
    /// Look spring value and velocity (`this.look`, `this.lookV`, `:26006-26015`).
    pub look: f32,
    pub look_v: f32,
    /// Facing sign `wt` (`X[i]`, `:26018-26023`).
    pub wt: f32,
    /// Look angle `kt` clamped to +-1.1 (`:26024-26028`), NaN until stepped.
    pub aim: f32,
    /// Ant/Piranha look-tilt spring (`this.tilt`, `:26101-26103`).
    pub tilt: f32,
    /// Ice slip target smooth (`this.slips`, `:23907`).
    pub slip: f32,
    /// Stun speed stagger smooth (`this.staggers`, `:23921-23922`).
    pub stagger: f32,
    /// Hit jolt spring (`this.jolt`/`joltV`, `:26181`, `:26185`).
    pub jolt: f32,
    pub jolt_v: f32,
    /// Hit squash spring (`this.squashA`/`squashV`, `:26182`, `:26186`).
    pub squash_a: f32,
    pub squash_v: f32,
    /// Last `hitAt` seen (`this.seenHit`, `:26178-26179`).
    pub seen_hit: f32,
    /// The non-daze `Jt` sum for this tick (lean, stun, slip, Bt, jolt, cough).
    pub lean: f32,
    /// Sim `hitPow[i]` (`:11014`) and `hitDx[i]` (`:11015`).
    pub hit_pow: f32,
    pub hit_dx: f32,
    /// Sim `spin[i]` and `thrownAt[i]` (`:11346-11347`, `:21456-21457`).
    pub spin: f32,
    pub thrown_at: f32,
    /// Sim goal velocity (`goalX`/`goalY`) for the slip offset.
    pub goal_vel: Vec2,
}

impl Default for Fx {
    fn default() -> Self {
        Self {
            gen_id: u32::MAX,
            look: f32::NAN,
            look_v: 0.0,
            wt: 0.0,
            aim: f32::NAN,
            tilt: 0.0,
            slip: 0.0,
            stagger: 0.0,
            jolt: 0.0,
            jolt_v: 0.0,
            squash_a: 0.0,
            squash_v: 0.0,
            seen_hit: -1.0,
            lean: 0.0,
            hit_pow: 0.0,
            hit_dx: 0.0,
            spin: 0.0,
            thrown_at: 0.0,
            goal_vel: Vec2 { x: 0.0, y: 0.0 },
        }
    }
}

impl Fx {
    /// The look angle for the snapshot: the spring value when stepped, else the
    /// old steady-state look-angle helper for a hand-built snapshot.
    pub fn aim_or(&self, facing: f32) -> f32 {
        if self.aim.is_finite() {
            self.aim
        } else {
            crate::sim::snapshot::aim_angle(facing)
        }
    }
}

/// Record a hit's power and x direction (`hitPow`/`hitDx`, `:11012-11015`).
pub fn hit_stamp(u: &mut Unit, src: Vec2, dmg: f32) {
    let dx = u.pos.x - src.x;
    let dy = u.pos.y - src.y;
    let d = dx.hypot(dy);
    let fx = &mut u.anim.fx;
    fx.hit_pow = (dmg / u.max_hp.max(1.0) * crate::sim::damage::HIT_POW_SCALE).min(1.0);
    fx.hit_dx = if d > 0.001 { dx / d } else { 0.0 };
}

/// Arm a thrown body's spin and `thrownAt` (`Ot`, `:11340-11347`).
pub fn arm_toss(u: &mut Unit, dir_x: f32, h: f32, time: f32, rng: &mut Rng) {
    let g = crate::sim::toss::GRAVITY;
    let d = (u.vz + h + (u.vz * u.vz + 2.0 * g * u.z).sqrt()) / g;
    let m = if dir_x.abs() > 0.2 {
        dir_x.signum()
    } else if rng.next_f32() < 0.5 {
        -1.0
    } else {
        1.0
    };
    u.anim.fx.spin = (2.0 * m * PI) / d.max(0.2);
    u.anim.fx.thrown_at = time;
}

/// Arm a Giant hurl's spin and `thrownAt` (`:21456-21457`).
pub fn arm_throw(u: &mut Unit, dir_x: f32, l: f32, time: f32) {
    let m = if dir_x >= 0.0 { 1.0 } else { -1.0 };
    u.anim.fx.spin = (2.0 * m * PI) / l;
    u.anim.fx.thrown_at = time;
}

/// The throw spin term `u.spin * (V - u.thrownAt)` while `Mt > 0` (`:26174`).
pub fn spin_turn(u: &Unit, time: f32) -> f32 {
    if u.z > 0.0 {
        u.anim.fx.spin * (time - u.anim.fx.thrown_at)
    } else {
        0.0
    }
}

#[cfg(test)]
#[path = "anim_fx_look_tests.rs"]
mod look_tests;

#[cfg(test)]
#[path = "anim_fx_stun_tests.rs"]
mod stun_tests;

#[cfg(test)]
#[path = "anim_fx_bt_tests.rs"]
mod bt_tests;

#[cfg(test)]
#[path = "anim_fx_tilt_tests.rs"]
mod tilt_tests;

#[cfg(test)]
#[path = "anim_fx_hit_tests.rs"]
mod hit_tests;

#[cfg(test)]
#[path = "anim_fx_spin_tests.rs"]
mod spin_tests;
