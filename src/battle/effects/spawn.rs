//! Emitters: everything that puts something into a pool, from the world and its snapshot.
//!
//! Each emitter is bounded per frame, so one frame's burst cannot fill the pools and starve
//! the next frame's debris. Nothing here allocates: the world is read in place. Terrain
//! puffs live in `terrain`, and splash/steam are re-exported from there.

use super::{Effects, Puff, UNIT_SLOTS};
use crate::types::Vec2;

pub(super) use super::terrain::puffs as terrain_puffs;

/// Puffs any one frame may add beyond terrain puffs.
pub(super) const BUDGET: usize = 24;
/// A terrain is "the same one" when it moved less than this between frames.
const MATCH_PX: f32 = 48.0;
/// Units flagged with a hit flash per frame, so one huge frame can't scan forever.
const HIT_SCAN: usize = 4096;
/// The bundle's blast ring emits one splash per `U = 8` around the centre (`:11099`,
/// `:11186-11195`), each at `size 1.6` and angle `-PI/2 + 0.5*cos(a)`.
const BLAST_PUFFS: usize = 8;

/// Emit a smoke-trail entry behind each projectile.
///
/// Extracted: `it()` adds one `Trail` puff per smoky projectile per tick at its position,
/// with angle `atan2(vy, vx)` and size `hypot(vx, vy) * dt` (`:3489-3498`).
pub(super) fn track_projectiles(e: &mut Effects, world: &crate::sim::world::World, dt: f32) {
    if !e.primed || dt <= 0.0 {
        return;
    }
    let mut budget = BUDGET;
    for p in world.projectiles.iter().filter(|p| p.alive) {
        if budget == 0 {
            break;
        }
        let speed = (p.vel.x * p.vel.x + p.vel.y * p.vel.y).sqrt();
        if speed <= 1.0 {
            continue;
        }
        let angle = p.vel.y.atan2(p.vel.x);
        e.particles
            .spawn(p.pos.x, p.pos.y, angle, speed * dt, Puff::Trail);
        budget -= 1;
    }
}

/// A barrel (kind 5) or mine (kind 3) that vanished from the terrain is a blast.
///
/// Extracted: a blast emits eight `Splash` puffs around its centre, each at
/// `-PI/2 + 0.5*cos(a)` with size `1.6` (`:11099`, `:11186-11195`), not dust and not smoke.
pub(super) fn track_terrain(e: &mut Effects, world: &crate::sim::world::World) {
    if e.primed {
        for prev in e.prev_terrain.iter().filter(|s| s.alive) {
            if prev.kind != 5 && prev.kind != 3 {
                continue;
            }
            let here = world.terrains.iter().any(|t| {
                dist(
                    t.pos,
                    Vec2 {
                        x: prev.x,
                        y: prev.y,
                    },
                ) <= MATCH_PX
            });
            if here {
                continue;
            }
            for k in 0..BLAST_PUFFS {
                let a = (k as f32 / BLAST_PUFFS as f32) * std::f32::consts::TAU;
                e.particles.spawn(
                    prev.x + a.cos() * 6.0,
                    prev.y + a.sin() * 4.0,
                    -std::f32::consts::FRAC_PI_2 + 0.5 * a.cos(),
                    1.6,
                    Puff::Splash,
                );
            }
        }
    }
    e.seed_terrain(world);
}

/// Copy every kind-3 blast the sim's ring has published since the last frame into the
/// effects' own ring. The request carries its own time, so the ring's age is read at draw
/// time and a paused frame freezes it. The first frame only takes the cursor: a battle's
/// history must not replay as rings.
pub(super) fn blasts(e: &mut Effects, w: &crate::sim::world::World, emit: bool) {
    let n = w.blasts.written();
    if !emit {
        e.seen_blasts = n;
        return;
    }
    while e.seen_blasts < n {
        if let Some(b) = w.blasts.get(e.seen_blasts)
            && b.kind == 3
        {
            e.rings.add(b.x, b.y, b.radius, b.time, b.kind);
        }
        e.seen_blasts += 1;
    }
}

/// A unit alive last frame and not now leaves one ghost. The alive flag is recorded every
/// frame; `emit` gates only the ghost, so a reset's first frame cannot raise one for a unit
/// that was already dead when the fight started.
pub(super) fn deaths(e: &mut Effects, w: &crate::sim::world::World, emit: bool) {
    let n = w.units.len().min(UNIT_SLOTS);
    for i in 0..n {
        let u = &w.units[i];
        if u.alive {
            e.was_alive[i] = true;
            continue;
        }
        if !e.was_alive[i] {
            continue;
        }
        e.was_alive[i] = false;
        if !emit {
            continue;
        }
        // The bundle's `writeBody` gate is `v = 0 === d.raised[s] && ...` (`c3:27206`), and the
        // ghost is emitted behind the same gate (`:27208`), so a risen unit that dies leaves no
        // death effect at all. Our sim carries `corpse.raised` on the unit; read it here.
        if u.corpse.raised {
            continue;
        }
        let phase = i as f32;
        e.pops.spawn_death(
            u.pos.x,
            u.pos.y,
            u.facing,
            u.radius * 2.0,
            look_color(u.def),
            phase,
            u.def as u32,
            u.burning > 0.0,
            u.hatless,
            u.corpse.meat_fraction(),
            Some(i),
        );
    }
}

/// The colour a dead unit draws in: its own `look.color`, the same catalogue entry the living
/// body uses (`sim::snapshot` maps `BrushId(def)` through `BRUSHES` the same way). A def past
/// the catalogue is grey, never a panic.
fn look_color(def: usize) -> (f32, f32, f32) {
    crate::data::BRUSHES
        .get(def)
        .map_or((0.5, 0.5, 0.5), |b| b.color)
}

/// Which units dropped health this frame, and how hard they flash.
///
/// The sim's event ring is the damage stream: a frame with nothing new since our cursor
/// cannot raise a flash, so a quiet frame never invents a hit. Which units were hit comes
/// from the snapshot's health, because a ring entry carries kind and size but no unit.
///
/// The *strength* is read straight off the unit, never re-derived: the sim sets
/// `u.flash = m < 1 ? 0.4 : 1` from the shield multiplier exactly as the bundle does
/// (`c3e6031.pretty.js:11004`, mirrored at `src/sim/damage.rs:125`), so a blocked hit flashes
/// at `0.4` and a clean one at `1.0`. The decay to zero happens here, over
/// [`super::FLASH_TTL`], matching `flash -= dt / 0.12` (`:6158`).
pub(super) fn hits(
    e: &mut Effects,
    w: &crate::sim::world::World,
    sounds: &crate::audio::Events,
    emit: bool,
) {
    let seen = emit && sounds.unseen(e.seen_written) > 0;
    let n = w.units.len().min(UNIT_SLOTS).min(HIT_SCAN);
    for i in 0..n {
        let u = &w.units[i];
        let ratio = u.hp_ratio();
        if seen && ratio < e.was_hp[i] - 1e-4 {
            e.flash[i] = u.flash.max(e.flash[i]);
        }
        e.was_hp[i] = ratio;
    }
}

pub(super) fn dist(a: Vec2, b: Vec2) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}
