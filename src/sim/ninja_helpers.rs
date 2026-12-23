//! The Ninja brain's helper closures: the smoke bomb, the hop flee goal, the
//! dash, the melee spacing and the shared push/credit pair
//! (`c3e6031.pretty.js:22931-22949`, `:22953-22964`, `:22983-23016`,
//! `:13157-13170`, `:11236-11266`). The shuriken fan lives in
//! [`super::shuriken_impl`].

use super::{
    COOLDOWN, DASH_TIME, SHURIKEN_MARK, SMOKE_PUFFS, SMOKE_SIZE, SMOKE_USED, STEAM_LIFE,
    STEAM_RADIUS, set_state,
};
use crate::audio::Sfx;
use crate::sim::dust::DustKind;
use crate::sim::fmath::Det;
use crate::sim::motion;
use crate::sim::state;
use crate::sim::step_move;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `0.5 * M` (`:22848`): the corridor is swept halfway through the
/// dash.
pub const SWEEP_AT: f32 = 0.5 * DASH_TIME;
/// Extracted `26` (`:22985`): the dash looks this far past the two radii.
pub const DASH_PAD: f32 = 26.0;
/// The two dash distance gates (`:22981-22982`).
pub const DASH_MIN_GAP: f32 = 18.0;
pub const DASH_RANGE: f32 = 115.0;
/// The shuriken band (`:23022-23023`).
pub const SHURIKEN_RANGE: f32 = 190.0;
/// Below this distance the brain writes Charge, above it Advance (`:23059`).
pub const CHARGE_SWITCH: f32 = 172.5;
/// The dash's own recast delay and jitter (`:23013`).
pub const DASH_COOLDOWN: f32 = 6.0;
pub const DASH_AIM_SPREAD: f32 = 1.0;
/// The smoke tower's draw count (`:22937`): one `signed()` per puff.
pub const HOP_RADIUS_X: f32 = 10.0;
pub const HOP_RADIUS_Y: f32 = 8.0;
pub const HOP_SPREAD: f32 = 0.4;

/// Extracted `O.brain`'s smoke closure (`:22931-22949`).
pub(super) fn smoke(w: &mut World, i: usize) {
    w.units[i].ninja.sub_state |= SMOKE_USED;
    w.units[i].ninja.hop_start = w.time;
    let (x, y) = (w.units[i].pos.x, w.units[i].pos.y);
    w.steam.add(x, y, STEAM_RADIUS, STEAM_LIFE, w.time);
    for k in 0..SMOKE_PUFFS {
        let a =
            (k as f32 / SMOKE_PUFFS as f32) * std::f32::consts::TAU + HOP_SPREAD * w.rng.signed();
        w.dust.add(
            x + HOP_RADIUS_X * a.cos(),
            y + HOP_RADIUS_Y * a.sin(),
            a,
            SMOKE_SIZE,
            DustKind::Smoke,
        );
    }
    let who = crate::sim::voices::who(&w.units[i]);
    w.sounds.emit_source(Sfx::Steam, 1.4, x, w.w, who);
    w.units[i].target = None;
}

/// Extracted hop movement (`:22953-22964`): run from the negated threat vector,
/// falling back to away-from-target only when that vector is zero.
pub(super) fn hop_flee(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    let mut gx = -w.units[i].threat_x;
    let mut gy = -w.units[i].threat_y;
    if gx * gx + gy * gy < 1e-6
        && let Some(t) = target
    {
        gx = w.units[i].pos.x - w.units[t].pos.x;
        gy = w.units[i].pos.y - w.units[t].pos.y;
    }
    let len = gx.det_hypot(gy);
    if len < 1e-6 {
        step_move::brake(w, i, dt);
        step_move::integrate(w, i, dt);
        return;
    }
    let speed = super::run_speed(w, i);
    let goal = Vec2 {
        x: gx / len * speed,
        y: gy / len * speed,
    };
    motion::apply(w, i, goal, dt);
    step_move::integrate(w, i, dt);
}

/// Extracted dash closure (`:22983-23016`). Returns whether the dash started.
pub(super) fn dash(w: &mut World, i: usize, t: usize, nx: f32, ny: f32, dist: f32) -> bool {
    let r_i = w.units[i].radius;
    let reach = dist + w.units[t].radius + r_i + DASH_PAD;
    let dx = (w.units[i].pos.x + nx * reach).clamp(r_i, w.w - r_i);
    let dy = (w.units[i].pos.y + ny * reach).clamp(r_i, w.h - r_i);
    let wall = w
        .terrains
        .iter()
        .any(|tr| tr.kind == crate::sim::terrain::TerrainKind::Wall);
    if wall {
        let p = w.units[i].pos;
        let dest = Vec2 { x: dx, y: dy };
        let solid = w
            .terrains
            .iter()
            .any(|tr| tr.kind == crate::sim::terrain::TerrainKind::Wall && tr.contains(dest));
        if !super::super::giant_attack::line_clear(w, p, dest) || solid {
            return false;
        }
    }
    let p = w.units[i].pos;
    w.units[i].vel = Vec2 {
        x: (dx - p.x) / DASH_TIME,
        y: (dy - p.y) / DASH_TIME,
    };
    w.units[i].facing = ny.det_atan2(nx);
    w.units[i].ninja.leaping = true;
    w.units[i].ninja.timer = w.time;
    w.units[i].ninja.sub_state &= !(2 | SHURIKEN_MARK);
    set_state(w, i, state::CHARGE);
    w.units[i].ninja.home_x = p.x;
    w.units[i].ninja.home_y = p.y;
    w.dust.add(
        p.x,
        p.y,
        w.units[i].facing + std::f32::consts::PI,
        0.7,
        DustKind::Dust,
    );
    w.units[i].ninja.aim_x = w.time + DASH_COOLDOWN + DASH_AIM_SPREAD * w.rng.signed();
    true
}

/// Extracted melee spacing `x.a` (`:13157-13170`): strafe sideways by a factor
/// that shrinks as more bodies attack the same target, and back off while the
/// attack pose is still high.
///
/// The bundle reads `u.detour[i]` for the strafe sign; this port has no detour
/// field, so the extracted fallback `1 & i ? 1 : -1` is used. `attackers` is the
/// live count of bodies targeting `e`, the meaning of the bundle's array.
pub(super) fn spacing(w: &World, i: usize, e: usize, dx: f32, dy: f32, dist: f32, goal: &mut Vec2) {
    let f = if i % 2 == 1 { 1.0 } else { -1.0 };
    let attackers = w
        .units
        .iter()
        .filter(|u| u.alive && u.target == Some(e))
        .count() as f32;
    let m = (1.0 - (attackers - 2.0) / (5.0 - 2.0)).clamp(0.0, 1.0);
    let circle = 1.5;
    let a = 0.3 * circle * m * super::walk_speed(w, i) * f;
    goal.x += -dy / dist * a;
    goal.y += dx / dist * a;
    let attack = w.units[i].stance.attack;
    if attack > 0.45 {
        let t = 0.9 * super::walk_speed(w, i) * attack;
        goal.x -= dx / dist * t;
        goal.y -= dy / dist * t;
    }
}

/// The melee cooldown after a landed strike (`:23079`).
pub(super) fn melee_cooldown(w: &mut World, i: usize) {
    w.units[i].cooldown = COOLDOWN + 0.2 * w.rng.next_f32();
}

/// Extracted `l.b` angle difference, the port's [`crate::sim::motion::shortest_angle`].
pub(super) fn angle_diff(a: f32, b: f32) -> f32 {
    motion::shortest_angle(b - a)
}

/// Extracted `l.d` length, kept local so the gates read like the bundle.
pub(super) fn len(x: f32, y: f32) -> f32 {
    x.det_hypot(y)
}
