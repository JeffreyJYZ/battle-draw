//! One explosion, the extracted `Q` (`c3e6031.pretty.js:11103-11205`).
//!
//! Wet non-plasma: damage/push *= 0.4, tossUp *= 1.4, tossSpeed *= 0.3,
//! tossFrom = 0; Explosion at radius / 60; noise 1.2 over noiseRadius. Inside
//! radius + body radius: falloff, shield at centre, toss/knockback, hat, mine arm.
use super::damage;
use super::kill_log::CAUSE_BLAST;
use super::motion;
use super::terrain::TerrainKind;
use super::terrain_ice::{ICE_BLAST_DAMAGE, ICE_BLAST_MIN, ICE_BLAST_REACH};
use super::world::World;
use crate::sim::fmath::Det;
use crate::types::Vec2;
/// Non-plasma deep-water damage and push factor (`c3:11112`, `:11116`).
pub const WATER_DAMAGE: f32 = 0.4;
pub const WATER_PUSH: f32 = 0.4;
/// Wet toss rewrites (`c3:11116-11118`): `tossUp * 1.4`, `tossSpeed * 0.3`,
/// and `tossFrom` set to 0 so even a low-falloff body can be thrown.
pub const WATER_TOSS_UP: f32 = 1.4;
pub const WATER_TOSS_SPEED: f32 = 0.3;
/// Sound scale `v.a = 60` (`c3:11646`): Explosion magnitude is `radius / 60`.
pub const EXPLOSION_SOUND_SCALE: f32 = 60.0;
/// Extracted blast noise splat (`c3:11183`): amount 1.2 over the noise radius.
pub const BLAST_NOISE: f32 = 1.2;
/// Extracted Mage plasma `hatChance` (`c3:19134`), rolled only on a corpse
/// because a plasma blast declares no `tossUp` (`c3:19127-19136`).
pub const PLASMA_HAT_CHANCE: f32 = 0.2;
/// Everything one blast needs, read off the projectile block or the constants
/// of a barrel/grenade.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub radius: f32,
    pub min_falloff: f32,
    pub damage: f32,
    pub push: f32,
    pub stun: f32,
    pub noise_radius: f32,
    /// Extracted `tossUp`/`tossSpeed`/`tossFrom` (`c3:4888-4890`, applier
    /// `:11147-11158`). `toss_from` 0 for a plasma bolt, which declares none.
    pub toss_up: f32,
    pub toss_speed: f32,
    pub toss_from: f32,
    /// Extracted `hatChance` (`c3:4891`, rolled at `:11160-11163`): 0.6 for a
    /// grenade, 0.2 for a plasma bolt (`c3:19134`). Re-recorded 2026-12-16 with
    /// the hat knock-off arm.
    pub hat_chance: f32,
    pub plasma: bool,
    pub owner: i32,
}
/// True when `p` lies in a water body. The bundle asks `isDeepAt`; the port has
/// no separate depth map, so any water cell counts, the same test
/// [`super::damage::wet`] uses.
pub fn in_water(w: &World, p: Vec2) -> bool {
    w.terrains
        .iter()
        .any(|t| t.kind == TerrainKind::Water && t.contains(p))
}
/// Extracted `et` (`c3:11236-11243`): knock a body by `push / max(0.25, mass)`
/// along the unit direction, and raise its stun to `stun`.
pub fn knockback(w: &mut World, i: usize, dir: Vec2, push: f32, stun: f32) {
    let mass = motion::motion_for(w.units[i].def).mass.max(0.25);
    let l = push / mass;
    w.units[i].vel.x += dir.x * l;
    w.units[i].vel.y += dir.y * l;
    if stun > w.units[i].stun {
        w.units[i].stun = stun;
    }
}
/// WaterShock magnitude (`c3:19497-19531`): `min(40, max(6, round(cells/24)))`
/// over this port's one union water field, standing in for the bundle's ponds.
fn water_shock_size(w: &World) -> f32 {
    (w.water.cells() as f32 / 24.0).round().clamp(6.0, 40.0)
}
/// Apply one blast at `center`.
pub fn explode(w: &mut World, center: Vec2, b: &Blast) {
    // The surface ripple (`c3:28015-28035`): kind 1 for plasma, 0 otherwise;
    // wet non-plasma takes eight Splash puffs and a kind-3 0.8-radius blast.
    super::water_fx::explosion(w, center, b.radius, b.plasma);
    // One Explosion per blast (`c3:11120`), before noise, ice and bodies.
    w.sounds.emit_source(
        crate::audio::Sfx::Explosion,
        b.radius / EXPLOSION_SOUND_SCALE,
        center.x,
        w.w,
        crate::audio::Who::NONE,
    );
    // A plasma bolt bursting in water is where the reference's WaterShock
    // happens here (`c3:19497-19531`); sound only, no simulation arithmetic.
    if b.plasma && w.depth_at(center) >= super::terrain_mask::WET_LEVEL {
        let size = water_shock_size(w);
        w.sounds.emit_source(
            crate::audio::Sfx::WaterShock,
            size,
            center.x,
            w.w,
            crate::audio::Who::NONE,
        );
    }
    let wet = !b.plasma && in_water(w, center);
    let damage = if wet {
        b.damage * WATER_DAMAGE
    } else {
        b.damage
    };
    let push = if wet { b.push * WATER_PUSH } else { b.push };
    // `Q` rewrites the whole toss descriptor in deep water (`c3:11113-11119`).
    let toss_up = if wet {
        b.toss_up * WATER_TOSS_UP
    } else {
        b.toss_up
    };
    let toss_speed = if wet {
        b.toss_speed * WATER_TOSS_SPEED
    } else {
        b.toss_speed
    };
    let toss_from = if wet { 0.0 } else { b.toss_from };
    if b.noise_radius > 0.0 {
        w.records
            .fear
            .splat_noise(center.x, center.y, BLAST_NOISE, b.noise_radius);
    }
    // Extracted `t.ice.harm(e, n, l.radius * V, Z, J)` (`c3e6031.pretty.js:11122`):
    // a blast cracks the ice sheet it covers, cell by cell.
    w.ice.harm(
        center,
        b.radius * ICE_BLAST_REACH,
        ICE_BLAST_DAMAGE,
        ICE_BLAST_MIN,
    );
    for k in 0..w.units.len() {
        if !w.units[k].alive {
            continue;
        }
        let pos = w.units[k].pos;
        let dx = pos.x - center.x;
        let dy = pos.y - center.y;
        let d = (dx * dx + dy * dy).sqrt();
        let reach = b.radius + w.units[k].radius;
        if d > reach {
            continue;
        }
        let fall = (1.0 - d / reach).max(b.min_falloff);
        let m = damage::apply_blast(w, k, damage * fall, b.owner, CAUSE_BLAST, center);
        let dir = if d > 0.001 {
            Vec2 {
                x: dx / d,
                y: dy / d,
            }
        } else {
            let a = w.rng.next_f32() * std::f32::consts::TAU;
            Vec2 {
                x: a.det_cos(),
                y: a.det_sin(),
            }
        };
        // Extracted toss gate (`c3:11147-11159`): a living victim at
        // `falloff * shieldMult >= tossFrom` is thrown, not merely shoved.
        let tossed = toss_up > 0.0 && fall * m >= toss_from;
        if tossed {
            super::toss::toss(
                w,
                k,
                dir.x,
                dir.y,
                toss_speed * fall * m,
                toss_up * fall * m,
            );
        } else {
            knockback(w, k, dir, push * fall * m, b.stun * fall * m);
        }
        // Extracted hat roll (`c3:11160-11163`): one `rng.next()` for a tossed
        // or killed body, after the harm and movement draws. `At` (`:11289-11291`)
        // sets the unit bit and emits `HatOff`; only its state half is kept, the
        // physical flying-hat pool (`t.hats`, `:11299-11311`) has no counterpart.
        if (tossed || !w.units[k].alive) && w.rng.next_f32() < b.hat_chance {
            if !w.units[k].hatless {
                w.units[k].hatless = true;
                w.sounds.emit_source(
                    crate::audio::Sfx::HatOff,
                    0.6 + fall,
                    pos.x,
                    w.w,
                    crate::audio::Who::NONE,
                );
            }
            super::hat_pool::spawn(w, k, pos, dir, fall);
        }
    }
    // Blast flings all peels within reach*1.2 (`c3:11182`).
    super::peel_pool::fling_all(w, center, b.radius);
    // The applier's mine chain (`c3:11181`, module 615 `T` at `:20104-20108`)
    // runs after the unit loop: one RNG draw per unarmed mine within 1.25 radii.
    super::terrain::mine_state::chain_arm(w, center, b.radius);
}
