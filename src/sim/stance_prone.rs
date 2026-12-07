//! The prone pass: a Sniper that has room lies down and gets up when the fight closes.
//!
//! Extracted from the Sniper brain (`c3e6031.pretty.js:20515-20724`), which is the only brain that
//! runs it. The Barrel's `prone[i] = 1` (`:18257`) is a tipping barrel, not a body going to ground,
//! and this port has no barrel unit.

use crate::sim::stance::{hash01, in_water, is_still, target_distance};
use crate::sim::world::World;

/// Extracted: a unit about to lie down wants at least this much room, px (`:20711`, `o >= 300`).
const ENTER: f32 = 300.0;
/// Extracted: once down it stands again inside this, px (`:20707`, `o < 260`).
const KEEP: f32 = 260.0;
/// Extracted: seconds to go down (`:20720`, `dt / 0.7`).
const DOWN_S: f32 = 0.7;
/// Extracted: seconds to get up (`:20721`, `dt / 0.55`).
const UP_S: f32 = 0.55;
/// Extracted: an idle unit that has stood this long gets up (`:20706`, `stateTime > 4`).
const IDLE_S: f32 = 4.0;
/// Reconstructed dwell, standing in for the extracted roll: the bundle re-scans on
/// `(tick + i) % 20 == 0` behind a `hash < 10 / 60` gate (`:20650-20653`) and then lies down on
/// `rng.next() < 0.4 * dt` (`:20715`). The two dice are kept as their average dwell rather than
/// drawn, so a lull in the fight settles a sniper within about a second and a half and the pass
/// never touches the shared rng stream.
const SETTLE_S: f32 = 1.5;
/// The same dwell for a unit that is already on its way down but lost its nerve.
const HOLD_OFF_S: f32 = 1.5;

/// Extracted `:20645` / `:20594`: the Sniper's own pass, skipped while it is up a tree.
pub(super) fn applies(w: &World, i: usize) -> bool {
    crate::sim::defs::UNIT_DEFS[w.units[i].def].name == "Sniper"
}

pub(super) fn tick(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    // Extracted `:20594-20595`: a climbing unit is not prone, and drops both flags on the way up.
    if w.units[i].stance.perch > 0 {
        w.units[i].stance.prone = 0.0;
        w.units[i].stance.prone_want = false;
        w.units[i].stance.settle = 0.0;
        return;
    }
    let dist = target_distance(w, i, target);
    let u = &w.units[i];
    let state = u.state;
    let still = is_still(u);
    let settled = u.burning <= 0.0 && u.stun <= 0.0 && u.z <= 0.0;
    let armed = u.stance.prone_want;
    let dwell = u.stance.settle;
    let id = u.id as usize;
    // Extracted `:20706`: `Idle` for more than 4 s gives up the position.
    let idle_long = state == crate::sim::state::IDLE && u.state_time > IDLE_S;
    let tick = w.tick;

    let mut want = armed;
    if armed {
        // Extracted `:20707`, the keep rule, which is the *whole* of what cancels a wish already
        // made: a target inside 260 px, a goal, a long idle, a rout. Nothing else stands it up.
        want = !(dist < KEEP || !still || idle_long || state == crate::sim::state::FLEE);
    } else if target.is_some()
        && dist >= ENTER
        && (state == crate::sim::state::ENGAGE || state == crate::sim::state::ALERT)
        && still
        && settled
    {
        // Extracted `:20709-20716`: the roll is gated on `Engage` or `Alert`, which excludes a rout
        // without naming it, and on a target at least 300 px away.
        let stagger = hash01(id, tick) * (SETTLE_S / 2.0);
        if dwell + dt >= SETTLE_S / 2.0 + stagger * 0.5 {
            want = true;
        }
    }
    let wet = want && in_water(w, i);
    let s = &mut w.units[i].stance;
    s.settle = if want {
        0.0
    } else {
        (dwell + dt).min(HOLD_OFF_S)
    };
    // Extracted `:20717`: wet ground is no place to lie.
    if wet {
        want = false;
    }
    s.prone_want = want;
    if want {
        s.prone = (s.prone + dt / DOWN_S).min(1.0);
    } else if s.prone > 0.0 {
        s.prone = (s.prone - dt / UP_S).max(0.0);
    }
    // Extracted `:20722-20724`: going down pins the body in place, and while it is still on the way
    // down its cooldown cannot run (the bundle holds it at `dt`).
    if w.units[i].stance.prone > 0.0 {
        w.units[i].vel.x = 0.0;
        w.units[i].vel.y = 0.0;
    }
}
