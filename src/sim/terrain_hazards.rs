//! Solids and fluids: the continuous terrain passes. Discreet explosions live in
//! [`super::blasts`]; their numbers in [`super::terrain_consts`].

use super::defs::UNIT_DEFS;
use super::defs_table::{hopper_for, swims_for};
use super::specials_apply;
use super::terrain::{ICE_FRICTION, TerrainKind, blocks};
use super::terrain_consts::PEEL_SLIP_SPEED;
use super::terrain_mask::{SHALLOW_LEVEL, WET_LEVEL};
use super::world::World;
use crate::sim::fmath::Det;

/// Extracted `wade` pace (`c3e6031.pretty.js:12131-12138`), in the order the
/// bundle tests it:
///
/// ```text
/// if (no cells || t.hopper || u.z[i] > 0) return 1;
/// let e = this.depthAt(u.x[i], u.y[i]);
/// if (e < f) return 1;                     // f = 0.05
/// if (void 0 !== t.waterPace) return t.waterPace;
/// t.swims && (e = Math.min(e, l));         // l = 0.45
/// n = Math.min(1.3, Math.max(0.45, 9.5 / u.radius[i]));
/// return Math.max(0.35, 1 - 0.8 * e * n);
/// ```
///
/// `depth` is the cell's own [`super::world::World::depth_at`], never a constant:
/// shallow water wades fast, deep water slow, and a point with no water level
/// (off the pond, or on live ice) is not wading at all.
pub fn wade_pace(def: usize, radius: f32, depth: f32) -> f32 {
    let d = &UNIT_DEFS[def];
    if hopper_for(&d.name) || depth < WET_DEPTH {
        return 1.0;
    }
    if let Some(p) = d.water_pace() {
        return p;
    }
    let depth = if swims_for(&d.name) {
        depth.min(SWIM_DEPTH)
    } else {
        depth
    };
    let n = (9.5 / radius.max(0.1)).clamp(0.45, 1.3);
    (1.0 - 0.8 * depth * n).max(0.35)
}

/// Extracted `l` (`c3e6031.pretty.js:11953`): the depth a swimmer is clamped to,
/// module 461's shallow level.
pub const SWIM_DEPTH: f32 = SHALLOW_LEVEL;
/// Extracted `f` (`c3e6031.pretty.js:11956`): below this level a cell is not wet.
pub const WET_DEPTH: f32 = WET_LEVEL;
/// A body moving through water drags the ripple above this speed
/// (`c3e6031.pretty.js:28041`, `t < 12 ||`), and its dip is capped here
/// (`-Math.min(0.12, …)`).
const RIPPLE_WAKE_SPEED: f32 = 12.0;
const RIPPLE_WAKE_DEPTH: f32 = 0.12;
pub fn apply_solids(w: &mut World) {
    for i in 0..w.units.len() {
        // A prop is planted where it was placed; nothing pushes a hill around.
        if !w.units[i].alive || w.units[i].is_prop() {
            continue;
        }
        // A body in the air clears the wall (`c3e6031.pretty.js:17062`: wall
        // `collide` is skipped while `z > 0`).
        if w.units[i].airborne() {
            continue;
        }
        for tr in &w.terrains {
            if !blocks(tr.kind) {
                continue;
            }
            let p = w.units[i].pos;
            let br = w.units[i].radius;
            // The extracted wall collision is a swept box; push along whichever
            // axis is shallowest.
            let dx = p.x - tr.pos.x;
            let dy = p.y - tr.pos.y;
            match tr.shape {
                super::terrain::Shape::Circle => {
                    let d = (dx * dx + dy * dy).sqrt();
                    let min_d = tr.radius + br;
                    if d < min_d && d > 1e-6 {
                        let push = (min_d - d) + 0.5;
                        w.units[i].pos.x += dx / d * push;
                        w.units[i].pos.y += dy / d * push;
                    }
                }
                super::terrain::Shape::Box { aspect } => {
                    let half_w = tr.radius + br;
                    let half_h = tr.radius / aspect.max(0.01) + br;
                    let ox = half_w - dx.abs();
                    let oy = half_h - dy.abs();
                    if ox > 0.0 && oy > 0.0 {
                        // Push out along the shallower axis.
                        if ox < oy {
                            let s = if dx >= 0.0 { 1.0 } else { -1.0 };
                            w.units[i].pos.x += s * (ox + 0.5);
                        } else {
                            let s = if dy >= 0.0 { 1.0 } else { -1.0 };
                            w.units[i].pos.y += s * (oy + 0.5);
                        }
                    }
                }
            }
        }
    }
}

pub fn apply_fluids(w: &mut World) {
    for i in 0..w.units.len() {
        if !w.units[i].alive {
            continue;
        }
        let p = w.units[i].pos;
        let mut on_ice = false;
        let mut on_banana = false;
        let br = w.units[i].radius;
        // A body in the air is above every fluid (`c3e6031.pretty.js:17051`,
        // `12252`).
        let airborne = w.units[i].airborne();
        if !airborne {
            for tr in &w.terrains {
                match tr.kind {
                    // A broken cell no longer freezes: `frozenAt` is the ice
                    // sheet's own per-cell hp (`c3e6031.pretty.js:12019-12026`).
                    TerrainKind::Ice if w.ice.frozen_at(p, &w.water) => on_ice = true,
                    // A floating peel is skipped by the slip pass (`:66`).
                    TerrainKind::Banana if !tr.afloat && tr.contains_inflated(p, br) => {
                        on_banana = true;
                    }
                    _ => {}
                }
            }
        }
        // Extracted `wade` (`c3e6031.pretty.js:12131-12138`) reads the water's
        // own `depthAt`, not footprint membership: the level is 0 off the pond
        // and under live ice, so a body on the dry rim or on frozen water keeps
        // full speed.
        let depth = if airborne { 0.0 } else { w.depth_at(p) };
        w.units[i].water_pace = if depth >= WET_DEPTH {
            wade_pace(w.units[i].def, w.units[i].radius, depth)
        } else {
            1.0
        };
        // The ripple wake's source is the reference's `wetAt`
        // (`c3e6031.pretty.js:28039`, `:12250-12256`): it skips a body above
        // the water or up a tree, and reads `depthUnder` for an aquatic body
        // but `depthAt` for everyone else (so live ice still zeroes it). A dip
        // of `-min(0.12, 0.0012 * speed)` over `max(3, 0.6 * radius)` follows
        // (`:28042-28047`).
        let wakeless = airborne || w.units[i].stance.climb > 0.0;
        let aquatic = swims_for(&UNIT_DEFS[w.units[i].def].name);
        let wake_depth = if wakeless {
            0.0
        } else if aquatic {
            w.depth_under(p)
        } else {
            w.depth_at(p)
        };
        let speed = w.units[i].vel.x.det_hypot(w.units[i].vel.y);
        if wake_depth >= WET_DEPTH && speed >= RIPPLE_WAKE_SPEED {
            w.water.splat(
                p,
                (0.6 * br).max(3.0),
                (-0.0012 * speed).max(-RIPPLE_WAKE_DEPTH),
            );
        }
        if on_ice {
            // Slippery: less of the velocity is bled each tick.
            w.units[i].vel.x *= ICE_FRICTION;
            w.units[i].vel.y *= ICE_FRICTION;
        }
        if on_banana && speed >= PEEL_SLIP_SPEED {
            // The extracted peel kick stuns 0.9 and reverses motion (`c3:92`),
            // and the bundle names `slip` at the peel with the victim's type
            // and magnitude 1 (`c3:94`). No RNG draw belongs to this arm.
            let who = super::voices::who(&w.units[i]);
            specials_apply::peel_slip(&mut w.units[i]);
            w.sounds
                .emit_source(crate::audio::Sfx::Slip, 1.0, p.x, w.w, who);
        }
    }
}

/// All terrain effects in one pass.
pub fn apply(w: &mut World) {
    apply_solids(w);
    peel::apply(w);
    super::peel_pool::apply(w);
    apply_fluids(w);
    super::blasts::apply_barrels(w);
    super::blasts::apply_mines(w);
    super::ice_events::tick(w);
}

#[path = "terrain_peel.rs"]
mod peel;

#[cfg(test)]
#[path = "terrain_slip_sound_tests.rs"]
mod slip_sound_tests;
