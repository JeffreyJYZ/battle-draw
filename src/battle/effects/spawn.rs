//! Emitters: everything that puts something into a pool, from the world and its snapshot.
//!
//! Each emitter is bounded per frame, so one frame's burst cannot fill the pools and starve
//! the next frame's debris. Nothing here allocates: the world is read in place. Terrain
//! puffs live in `terrain`, and dust/splash/frost are re-exported from there.

use super::{Effects, MARK_TTL, POP_TTL, Puff, SHAKE_BLAST, SHAKE_HEAVY, TRAIL_TTL, UNIT_SLOTS};
use crate::types::Vec2;

pub(super) use super::terrain::{dust, puffs as terrain_puffs};

/// Particles any one frame may add.
const BUDGET: usize = 24;
/// A projectile is "the same one" when it moved less than this between frames.
const MATCH_PX: f32 = 48.0;
/// A unit above this max HP counts as heavy for shake.
const HEAVY_HP: f32 = 500.0;
/// Units flagged with a hit flash per frame, so one huge frame can't scan forever.
const HIT_SCAN: usize = 4096;

/// Emit a trail sample behind each projectile, and a mark where one stopped.
pub(super) fn track_projectiles(e: &mut Effects, world: &crate::sim::world::World) {
    let mut budget = BUDGET;
    if e.primed {
        for prev in e.prev_proj.iter().filter(|s| s.alive) {
            let here = world.projectiles.iter().any(|p| {
                p.alive
                    && dist(
                        p.pos,
                        Vec2 {
                            x: prev.x,
                            y: prev.y,
                        },
                    ) <= MATCH_PX
            });
            if !here {
                e.marks.spawn(prev.x, prev.y, MARK_TTL, prev.kind);
            }
        }
    }
    for (i, p) in world.projectiles.iter().filter(|p| p.alive).enumerate() {
        if i >= super::PROJ_SLOTS {
            break;
        }
        let prev = e.prev_proj[i];
        if !prev.alive {
            continue;
        }
        let from = Vec2 {
            x: prev.x,
            y: prev.y,
        };
        let d = dist(p.pos, from);
        if budget > 0 && d > 1.5 && d <= MATCH_PX {
            let kind = if p.vel.x.abs() > p.vel.y.abs() { 0 } else { 1 };
            e.trails.spawn(prev.x, prev.y, TRAIL_TTL, kind);
            budget -= 1;
        }
    }
    e.seed_proj(world);
}

/// A barrel (kind 5) or mine (kind 3) that vanished from the terrain is a blast.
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
            for k in 0..6 {
                let a = k as f32 * 1.047;
                e.particles.spawn(
                    prev.x,
                    prev.y,
                    a.cos() * 90.0,
                    a.sin() * 60.0 - 40.0,
                    10.0,
                    0.5,
                    Puff::Smoke,
                );
            }
            e.shake = e.shake.max(SHAKE_BLAST);
        }
    }
    e.seed_terrain(world);
}

/// A unit alive last frame and not now pops once, and a heavy one shakes the screen. The
/// alive flag is recorded every frame; `emit` gates only the pop, so a reset's first frame
/// cannot pop a unit that was already dead when the fight started.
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
        e.pops.spawn(
            u.pos.x,
            u.pos.y,
            u.facing,
            u.radius * 2.0,
            u.def as u32,
            u.team,
            POP_TTL,
        );
        if u.max_hp >= HEAVY_HP {
            e.shake = e.shake.max(SHAKE_HEAVY);
        }
    }
}

/// Which units dropped health this frame. The sim's event ring is the damage stream: a frame
/// with nothing new since our cursor cannot raise a flash, so a quiet frame never invents a
/// hit. Which units were hit comes from the snapshot's health, because a ring entry carries
/// kind and size but no unit; the ring's own magnitude picks the flash strength, since a
/// blocked hit flashed `0.4` and a clean one `1` (extracted `:11004`).
pub(super) fn hits(
    e: &mut Effects,
    w: &crate::sim::world::World,
    sounds: &crate::audio::Events,
    emit: bool,
) {
    let unseen = sounds.unseen(e.seen_written);
    let strength = if unseen == 0 || !emit {
        0.0
    } else {
        0.4 + 0.6 * sounds.peak_size_since(e.seen_written).clamp(0.0, 1.0)
    };
    let n = w.units.len().min(UNIT_SLOTS).min(HIT_SCAN);
    for i in 0..n {
        let u = &w.units[i];
        let ratio = u.hp_ratio();
        if strength > 0.0 && ratio < e.was_hp[i] - 1e-4 {
            e.flash[i] = strength.max(e.flash[i]);
        }
        e.was_hp[i] = ratio;
    }
}

/// New units (a colony's ants) kick up dust where they appear. The count is recorded every
/// frame; `emit` gates the dust, so a reset does not dust the whole field on its first frame.
pub(super) fn spawn_dust(e: &mut Effects, w: &crate::sim::world::World, emit: bool) {
    let n = w.units.len().min(UNIT_SLOTS);
    if emit && n > e.seen_units {
        for u in w.units.iter().take(n).skip(e.seen_units) {
            if u.alive {
                dust(e, u.pos);
            }
        }
    }
    e.seen_units = n;
}

pub(super) fn dist(a: Vec2, b: Vec2) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}
