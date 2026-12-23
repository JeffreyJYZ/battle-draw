//! The z axis: a tossed body rises, travels and lands, per the extracted
//! `Ot`/`_t` pair (`c3e6031.pretty.js:11325-11436`).
//!
//! Extracted model:
//! ```text
//! Ot(thrower-free, i, dirX, dirY, tossSpeed, tossUp):
//!   l = 1 / sqrt(max(1, mass[i]))            // lighter bodies fly further
//!   if mass >= 8 and not a prop, or untossable:
//!     vx += dirX * tossSpeed * l * 0.5; return    // too heavy: a shove only
//!   vx = dirX * tossSpeed * l + 0.3 * vx
//!   vy = dirY * tossSpeed * l + 0.3 * vy
//!   vz = tossUp * l                          // px/s, up
//!   stun = max(stun, airtime + 0.3)
//! each tick (17029-17034):
//!   if z > 0 or vz > 0: vz -= GRAVITY * dt; z += vz * dt
//!   if z <= 0 on the way down: land (Et false again), take fall damage
//! ```
//!
//! Extracted constants (`c3e6031.pretty.js:11267-11279`): gravity 900, heavy
//! threshold 8 and shove 0.5, landing stun 0.3, fall damage `8*impact/400`,
//! landing damping `bt = 0.35`. Airborne bodies are skipped by ground hits
//! (`Et`, `:11322`).

use super::damage;
use super::defs::UNIT_DEFS;
use super::world::World;
use crate::sim::fmath::Det;

/// Extracted gravity `lt` = 900 px/s² (`c3e6031.pretty.js:11269`).
pub const GRAVITY: f32 = 900.0;
/// Extracted heavy-body toss threshold `ot` = 8 mass (`11267`).
pub const HEAVY_MASS: f32 = 8.0;
/// Extracted heavy-body shove fraction `ct` = 0.5 (`11268`).
pub const HEAVY_SHOVE: f32 = 0.5;
/// Extracted landing stun `mt` = 0.3 s (`11276`).
pub const LAND_STUN: f32 = 0.3;
/// Extracted fall damage base `gt` = 8 (`11277`).
pub const FALL_DAMAGE: f32 = 8.0;
/// Extracted fall reference speed `vt` = 400 (`11278`).
pub const FALL_REF_SPEED: f32 = 400.0;
/// Extracted landing damping `bt` = 0.35 (`c3e6031.pretty.js:11283`, applied
/// to both horizontal components at `:11358-11359`).
pub const LAND_DAMP: f32 = 0.35;

/// A body thrown with `toss_speed` horizontal and `toss_up` vertical px/s.
/// Returns when it will land (airtime seconds), per `Ot` (`11325-11351`).
///
/// Heavy and untossable bodies get only a shove, and never leave the ground, so
/// the returned airtime is 0.
pub fn toss(w: &mut World, i: usize, dir_x: f32, dir_y: f32, toss_speed: f32, toss_up: f32) -> f32 {
    let mass = super::motion::motion_for(w.units[i].def).mass;
    let light = 1.0 / mass.max(1.0).sqrt();
    let heavy = mass >= HEAVY_MASS;
    if heavy {
        // `vx += dirX * tossSpeed * l * HEAVY_SHOVE`, no z.
        w.units[i].vel.x += dir_x * toss_speed * light * HEAVY_SHOVE;
        w.units[i].vel.y += dir_y * toss_speed * light * HEAVY_SHOVE;
        return 0.0;
    }
    w.units[i].vel.x = dir_x * toss_speed * light + 0.3 * w.units[i].vel.x;
    w.units[i].vel.y = dir_y * toss_speed * light + 0.3 * w.units[i].vel.y;
    let vz = toss_up * light;
    super::anim::fx::arm_toss(&mut w.units[i], dir_x, vz, w.time, &mut w.rng);
    w.units[i].vz = vz;
    // Airtime from `vz` under gravity: `t = vz/g + sqrt(vz² + 2g·z)/g`, and
    // `z` is 0 at toss time, so it simplifies to `2·vz/g`.
    let airtime = if vz > 0.0 { 2.0 * vz / GRAVITY } else { 0.0 };
    w.units[i].stun = w.units[i].stun.max(airtime + LAND_STUN);
    airtime
}

/// Integrate one body's z under gravity for `dt`, landing it when it falls to the
/// ground (`c3e6031.pretty.js:17029-17034`). Returns the impact speed if it
/// landed this tick, else 0.
pub fn integrate(w: &mut World, i: usize, dt: f32) -> f32 {
    {
        let u = &mut w.units[i];
        if u.z <= 0.0 && u.vz <= 0.0 {
            return 0.0;
        }
        let was_airborne = u.z > 0.0 || u.vz > 0.0;
        u.vz -= GRAVITY * dt;
        u.z += u.vz * dt;
        if !(u.z <= 0.0 && was_airborne) {
            return 0.0;
        }
    }
    // Landed: zero z/vz, apply the extracted stun floor, and take the thrown
    // flag before anything else can read it.
    let (impact, pos, radius, mass, hurled) = {
        let u = &mut w.units[i];
        let impact = (-u.vz).max(0.0);
        u.z = 0.0;
        u.vz = 0.0;
        u.anim.fx.spin = 0.0;
        // Bundle `_t` damps horizontal speed to `bt = 0.35` at landing
        // (`c3e6031.pretty.js:11358-11359`); without it a 200 px/s toss slid
        // about 60 px during the 0.3 s stun instead of the bundle's 21 px.
        u.vel.x *= LAND_DAMP;
        u.vel.y *= LAND_DAMP;
        // A Giant that died mid-hurl never released its victim; the landing is
        // where the grabbed radius comes back (`k.c[type].radius`, `:21887`).
        if let Some(r) = u.held.take() {
            u.radius = r;
        }
        u.stun = u.stun.max(LAND_STUN);
        let hurled = std::mem::take(&mut u.hurled);
        (
            impact,
            u.pos,
            u.radius,
            super::motion::motion_for(u.def).mass,
            hurled,
        )
    };
    // A body a Giant threw hits what it lands on (`_t`, `:11392-11422`).
    if hurled {
        impact_hit(w, i, impact, mass);
    }
    let dmg = FALL_DAMAGE * impact / FALL_REF_SPEED;
    // `depthAt >= d` (`:11361`): the live water field, gated by the live ice
    // field, so a broken ice cell reads wet again and a whole one reads dry.
    let deep = w.depth_at(pos) >= super::terrain_mask::DEEP_LEVEL;
    if dmg > 0.0 {
        // The bundle applies the fall through `T` and then stamps Thrown
        // (`c3e6031.pretty.js:11434-11435`), so the death is a throw.
        damage::apply_cause(w, i, dmg, -1, super::kill_log::CAUSE_THROWN);
    }
    // Extracted landing sound (`c3e6031.pretty.js:11362-11374`): an aquatic
    // body splashes or flops, anyone else splashes or lands, at
    // `min(2, impact/400) * radius/9` (`v.b = 9`, `:11647`).
    let aquatic = UNIT_DEFS[w.units[i].def].name == "Piranha";
    let sfx = match (aquatic, deep) {
        (true, true) | (false, true) => crate::audio::Sfx::Splash,
        (true, false) => crate::audio::Sfx::Flop,
        (false, false) => crate::audio::Sfx::Land,
    };
    let size = impact.min(2.0 * FALL_REF_SPEED) / FALL_REF_SPEED * (radius / 9.0);
    let who = super::voices::who(&w.units[i]);
    w.sounds.emit_source(sfx, size, pos.x, w.w, who);
    // Extracted landing puff (`_t`, `c3e6031.pretty.js:11384-11391`): one entry,
    // dust on dry ground, splash when the body comes down in water. The wet
    // test is `depthAt >= d && !frozenAt` (`:11361`; `d` is module 461's
    // deep threshold, `:11955`): shallow water is dry, and a frozen surface
    // is not a splash. Both fields are the world's live ones, so a cell a
    // blast has broken is wet again and a whole one is dry.
    super::dust::landing(&mut w.dust, pos.x, pos.y, radius, deep);
    if deep {
        // The Splash puff feeds the ripple (`makeRipples`, `:28028-28035`):
        // `4 * (0.6 + size)` over `-1.2 * size`.
        super::water_fx::splash(w, pos, 0.5 + radius / 16.0);
    }
    impact
}

/// Extracted thrown-body collision (`:11394-11421`): everything within
/// `radius + its radius + 6` takes `30 * h` and a `240 * h` shove, where
/// `h = min(3, sqrt(mass)) * min(1.5, impact / 400)`.
pub const IMPACT_DAMAGE: f32 = 30.0;
pub const IMPACT_PUSH: f32 = 240.0;
pub const IMPACT_REACH: f32 = 6.0;
pub const IMPACT_STUN: f32 = 0.5;

fn impact_hit(w: &mut World, i: usize, impact: f32, mass: f32) {
    let h = mass.max(0.25).sqrt().min(3.0) * (impact / FALL_REF_SPEED).min(1.5);
    if h <= 0.0 {
        return;
    }
    let p = w.units[i].pos;
    let r = w.units[i].radius;
    for k in 0..w.units.len() {
        if k == i || !w.units[k].alive || w.units[k].hp <= 0.0 || w.units[k].airborne() {
            continue;
        }
        let q = w.units[k].pos;
        let dx = q.x - p.x;
        let dy = q.y - p.y;
        let d = dx.det_hypot(dy).max(0.001);
        if d > r + w.units[k].radius + IMPACT_REACH {
            continue;
        }
        damage::apply_cause(w, k, IMPACT_DAMAGE * h, -1, super::kill_log::CAUSE_THROWN);
        super::explosion::knockback(
            w,
            k,
            crate::types::Vec2 {
                x: dx / d,
                y: dy / d,
            },
            IMPACT_PUSH * h,
            IMPACT_STUN * h,
        );
    }
}

#[cfg(test)]
#[path = "toss_tests.rs"]
mod tests;
