//! The water pass's taint producer, from module 1079's `H`
//! (`c3e6031.pretty.js:814-924`).
//!
//! Every `j = 30` ticks the water spreads its taint one pass (`:819`). Each
//! body standing in wet, unfrozen water then either stamps its cell when it
//! carries the plague (or is a declared carrier), every `_ = 30` ticks offset
//! by its index, or - standing in already tainted water - may catch the plague
//! at `R = 0.15` per second (`:907-911`).
//!
//! One deliberate extension: the extracted loop skips dead bodies
//! (`0 === u.alive[i]` continue, `:850`), but this port keeps a plague corpse
//! seeping into the pond. Its plague stays on the body for the colony's corpse
//! feeding, and a pond a sick body died in should show the murk.

use super::defs::UNIT_DEFS;
use super::terrain_mask::WET_LEVEL;
use super::world::World;

/// Extracted `j` (`:807`): ticks between spread passes.
pub const SPREAD_TICKS: u64 = 30;
/// Extracted `_` (`:806`): ticks between one body's taint stamps.
pub const STAMP_TICKS: u64 = 30;
/// Extracted `R` (`:809`): chance per second to catch the plague in tainted
/// water, `rng.next() < R * dt`.
pub const CATCH_RATE: f32 = 0.15;

/// One tick of the water pass's taint half, after the fluid pass has run.
pub fn tick(w: &mut World, dt: f32) {
    // `t.tick % j == 0 && e.spreadTaint(t.time, T)` (`:819`).
    if w.tick.is_multiple_of(SPREAD_TICKS) {
        w.water.spread(w.time);
    }
    for i in 0..w.units.len() {
        let pos = w.units[i].pos;
        // The outer guard is `wetAt` and `!frozenAt` (`:850`); `depth_at` is
        // zero on a dry cell and under live ice.
        if w.depth_at(pos) < WET_LEVEL {
            continue;
        }
        let plagued = w.units[i].plague > 0.0 || UNIT_DEFS[w.units[i].def].plague_carrier;
        if plagued {
            // `(t.tick + i) % _ == 0 && e.taintAt(A, S, t.time + O, t.time)`
            // (`:907-908`), `O = 25` seconds of life.
            if (w.tick + i as u64).is_multiple_of(STAMP_TICKS) {
                w.water.infect(pos, w.time);
            }
        } else if w.units[i].alive
            && w.water.tainted_at(pos, w.time)
            && w.rng.next_f32() < CATCH_RATE * dt
        {
            // `e.taintedAt(...) && rng.next() < R * r.a && m.d(t, i)` (`:909-911`).
            super::plague::infect(w, i);
        }
    }
}
