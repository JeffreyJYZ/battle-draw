//! The Grenadier's own launch (`c3e6031.pretty.js:4944-5091`, launch
//! `:5028-5085`), ported exactly: a cluster-averaged, led and smoothed aim,
//! then a distance-based lob whose flight time is `0.45 + distance/420`.
//!
//! It is not the shared ranged shot. The bundle Grenadier brain computes its
//! own aim point `Le` (`:4977-5020`) and spawns with velocity
//! `((h-y)/x, (d-w)/x)` and life `x` (`:5059-5068`), so `190` in the JSON is
//! `Ee.tossSpeed` (`:4889`), the blast descriptor's toss, never a launch speed.

use crate::sim::attack_fire_geometry::angle_diff;
use crate::sim::defs::UNIT_DEFS;
use crate::sim::fmath::Det;
use crate::sim::projectile::GRENADE_BOUNCES;
use crate::sim::projectile_def::ProjectileDef;
use crate::sim::world::{Projectile, World};
use crate::types::Vec2;

#[path = "grenadier_query.rs"]
mod query;

/// Extracted `_e` (`:4894`): the Grenadier's nominal weapon reach, read from
/// the def's `attackRange` at the call site.
pub const RANGE: f32 = 200.0;
/// Extracted `je` and `Te` (`:4895-4896`): flight time `je + distance * Te`.
pub const FLIGHT_INTERCEPT: f32 = 0.45;
pub const FLIGHT_SLOPE: f32 = 1.0 / 420.0;
/// Extracted aim-cluster query (`:4980-4988`): radius 42, capped at 24.
const AIM_RADIUS: f32 = 42.0;
const AIM_CAP: usize = 24;
/// Extracted launch gates (`:5036-5045`): minimum 80, heading 0.25 rad, and
/// the friendly congestion radius `Re = Ee.radius + 8` (`:4897`).
const RANGE_MIN: f32 = 80.0;
const AIM_TOLERANCE: f32 = 0.25;
const FRIENDLY_PAD: f32 = 8.0;
/// Extracted aim smoothing constant (`:5016`): `min(1, dt/0.35)`.
const AIM_RATE: f32 = 0.35;

/// Extracted cluster aim and lead (`:4977-5013`): average position, velocity
/// and count of the shooter's enemies within 42 px of the target, capped at
/// 24, then `centroid + meanVelocity * (je + dist(centroid, shooter) * Te)`.
/// With no body in the query it falls back to the target itself as one sample.
pub fn aim_point(w: &World, i: usize, t: usize) -> Vec2 {
    let team = w.units[i].team;
    let target = w.units[t];
    let found = query::gather(w, target.pos, AIM_RADIUS, AIM_CAP, |u| u.team != team);
    let (mut sx, mut sy, mut svx, mut svy, mut n) = (0.0, 0.0, 0.0, 0.0, 0usize);
    for j in found {
        let u = w.units[j];
        sx += u.pos.x;
        sy += u.pos.y;
        svx += u.vel.x;
        svy += u.vel.y;
        n += 1;
    }
    if n == 0 {
        sx = target.pos.x;
        sy = target.pos.y;
        svx = target.vel.x;
        svy = target.vel.y;
        n = 1;
    }
    let d = n as f32;
    let (cx, cy) = (sx / d, sy / d);
    let pos = w.units[i].pos;
    let lead = FLIGHT_INTERCEPT + (cx - pos.x).det_hypot(cy - pos.y) * FLIGHT_SLOPE;
    Vec2 {
        x: cx + (svx / d) * lead,
        y: cy + (svy / d) * lead,
    }
}

/// Extracted aim smoothing (`:5014-5020`): only a tick whose previous state
/// was `Engage` lerps by `min(1, dt/0.35)`; entering the state assigns directly.
pub fn smooth_aim(old: Vec2, aim: Vec2, dt: f32, engaged_before: bool) -> Vec2 {
    if !engaged_before {
        return aim;
    }
    let k = (dt / AIM_RATE).min(1.0);
    Vec2 {
        x: old.x + (aim.x - old.x) * k,
        y: old.y + (aim.y - old.y) * k,
    }
}

/// One `Engage` tick of the Grenadier brain: compute and smooth the aim, write
/// the extracted face (`:5024`), then the launch closure (`:5028-5085`).
/// `heading` is read before the face write, as the bundle's gate and muzzle use
/// the body's heading, not the desired face.
pub fn engage(w: &mut World, i: usize, t: usize, p: &ProjectileDef, dt: f32, engaged_before: bool) {
    let aim = aim_point(w, i, t);
    let aim = smooth_aim(w.units[i].aim, aim, dt, engaged_before);
    w.units[i].aim = aim;
    let heading = w.units[i].facing;
    let pos = w.units[i].pos;
    w.units[i].facing = (aim.y - pos.y).det_atan2(aim.x - pos.x);
    launch(w, i, p, aim, heading);
}

fn launch(w: &mut World, i: usize, p: &ProjectileDef, aim: Vec2, heading: f32) {
    if w.units[i].cooldown > 0.0 || w.units[i].reload > 0.0 {
        return;
    }
    if w.units[i].ammo == 0.0 {
        w.units[i].reload = p.reload() * w.rng.range(0.9, 1.15);
        return;
    }
    let pos = w.units[i].pos;
    let dx = aim.x - pos.x;
    let dy = aim.y - pos.y;
    let o = dx.det_hypot(dy);
    if o < RANGE_MIN || o > 1.15 * RANGE {
        return;
    }
    if angle_diff(heading, dy.det_atan2(dx)).abs() > AIM_TOLERANCE {
        return;
    }
    let team = w.units[i].team;
    let radius = w.units[i].radius;
    let blast = p.blast();
    if !query::gather(w, aim, blast + FRIENDLY_PAD, 1, |u| u.team == team).is_empty() {
        return;
    }
    let def = &UNIT_DEFS[w.units[i].def];
    let morale = w.units[i].morale;
    let speed = w.units[i].vel.x.det_hypot(w.units[i].vel.y);
    let walk = def.walk_speed.unwrap_or(1.0);
    let scale = 1.0 - morale + 1.0 + speed / walk;
    let spread = (0.07 * o + 4.0) * scale;
    let h = aim.x + w.rng.tri() * spread;
    let d = aim.y + w.rng.tri() * spread;
    let m = heading.det_cos();
    let v = heading.det_sin();
    let y = pos.x + m * radius;
    let q = pos.y + v * radius;
    let x = FLIGHT_INTERCEPT + (h - y).det_hypot(d - q) * FLIGHT_SLOPE;
    let damage = p.damage(def.damage_per_hit) + w.rng.signed() * def.damage_jitter.unwrap_or(0.0);
    let bounces = w.rng.next_i32_range(0, GRENADE_BOUNCES - 1) as u8;
    w.projectiles.push(Projectile {
        pos: Vec2 { x: y, y: q },
        vel: Vec2 {
            x: (h - y) / x,
            y: (d - q) / x,
        },
        damage,
        team: w.units[i].team,
        alive: true,
        life: x,
        max_life: x,
        blast,
        min_falloff: p.min_falloff(),
        push: p.push(),
        stun: p.stun(),
        noise_radius: p.noise(),
        penetration: p.penetration(),
        passed: -1,
        bounces,
        scale: 1.0,
        plasma: false,
        trail: p.tracer(),
        owner: i as i32,
        alight: false,
        // `c3:5076`: the lob is `0.3 * dist(muzzle, post-spread aim)`.
        apex: 0.3 * (h - y).det_hypot(d - q),
        shuriken: false,
    });
    crate::sim::specials_blast::warn_dodge(w, Vec2 { x: h, y: d }, blast, x);
    let who = crate::sim::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::Throw, 1.0, pos.x, w.w, who);
    w.units[i].ammo -= 1.0;
    w.units[i].stance.attack = 1.0;
    w.units[i].cooldown = def.attack_cooldown_s.unwrap_or(1.7)
        + w.rng.next_f32() * def.attack_cooldown_jitter.unwrap_or(0.0);
    w.stats.shots += 1;
}

#[cfg(test)]
#[path = "grenadier_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "grenadier_aim_tests.rs"]
mod aim_tests;
