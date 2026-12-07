//! Solids and fluids: the continuous terrain passes.
//!
//! Discreet explosions live in [`super::blasts`]; their numbers in
//! [`super::terrain_consts`].

use super::defs::UNIT_DEFS;
use super::specials_apply;
use super::terrain::{ICE_FRICTION, TerrainKind, blocks};
use super::world::World;

/// Push a body out of a blocking footprint. A wall is a ridge box, so the
/// shallow axis is what a body is shoved along; a circle pushes radially.
/// Extracted `wade` pace (`c3e6031.pretty.js:12127-12142`), in the order the
/// bundle tests it:
///
/// ```text
/// if (void 0 !== t.waterPace) return t.waterPace;        // per-unit table
/// t.swims && (depth = Math.min(depth, SWIM_DEPTH));
/// n = Math.min(1.3, Math.max(0.45, 9.5 / u.radius[i]));   // size factor
/// return Math.max(0.35, 1 - 0.8 * depth * n);
/// ```
///
/// `SWIM_DEPTH` is the bundle's `l`, the deeper of the two clamped levels; a
/// swimmer is treated as sitting in shallow water so it keeps its speed.
pub fn wade_pace(def: usize, radius: f32) -> f32 {
    if let Some(p) = UNIT_DEFS[def].water_pace() {
        return p;
    }
    let n = (9.5 / radius.max(0.1)).clamp(0.45, 1.3);
    (1.0 - 0.8 * SWIM_DEPTH * n).max(0.35)
}

/// Extracted `l` (`c3e6031.pretty.js:12118`): the depth a swimmer is clamped to.
pub const SWIM_DEPTH: f32 = 0.5;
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
        let mut on_water = false;
        let mut on_ice = false;
        let mut on_banana = false;
        let br = w.units[i].radius;
        // A body in the air is above every fluid (`c3e6031.pretty.js:17051`,
        // `12252`).
        let airborne = w.units[i].airborne();
        if !airborne {
            for tr in &w.terrains {
                match tr.kind {
                    TerrainKind::Water if tr.contains(p) => on_water = true,
                    // A broken cell no longer freezes: `frozenAt` is the ice
                    // sheet's own per-cell hp (`c3e6031.pretty.js:12019-12026`).
                    TerrainKind::Ice if w.ice.frozen_at(p) => on_ice = true,
                    TerrainKind::Banana if tr.contains_inflated(p, br) => on_banana = true,
                    _ => {}
                }
            }
        }
        if on_water {
            // Extracted `wade` (`c3e6031.pretty.js:12135-12141`): a unit that
            // declares its own `waterPace` uses it, and only a unit that does
            // not falls through to the size-based wade. Every unit in
            // `unit-stats.json` that the bundle gives a pace now carries one, so
            // the per-unit table replaces the old single global 0.6.
            w.units[i].water_pace = wade_pace(w.units[i].def, w.units[i].radius);
            // A body moving through water drags the ripple surface
            // (`makeRipples`, `c3e6031.pretty.js:28037-28048`): below the
            // threshold nothing, else a dip of `-min(0.12, 0.0012 * speed)` over
            // `max(3, 0.6 * radius)`.
            let speed = w.units[i].vel.x.hypot(w.units[i].vel.y);
            if speed >= RIPPLE_WAKE_SPEED {
                w.water.splat(
                    p,
                    (0.6 * br).max(3.0),
                    (-0.0012 * speed).max(-RIPPLE_WAKE_DEPTH),
                );
            }
        } else {
            w.units[i].water_pace = 1.0;
        }
        if on_ice {
            // Slippery: less of the velocity is bled each tick.
            w.units[i].vel.x *= ICE_FRICTION;
            w.units[i].vel.y *= ICE_FRICTION;
        }
        if on_banana {
            // The extracted peel kick stuns 0.9 and reverses motion.
            specials_apply::peel_slip(&mut w.units[i]);
        }
    }
}

/// All terrain effects in one pass.
pub fn apply(w: &mut World) {
    apply_solids(w);
    apply_fluids(w);
    super::blasts::apply_barrels(w);
    super::blasts::apply_mines(w);
}
