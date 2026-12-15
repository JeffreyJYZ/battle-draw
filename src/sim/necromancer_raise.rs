//! Corpse choice and the raise itself, split from the brain.
//!
//! The extracted corpse test `N` (`c3e6031.pretty.js:18596-18610`), the
//! reservation `H` (`:18635-18649`) and the raise loop (`:18413-18478`).

use super::super::defs::{UNIT_DEFS, index_of};
use super::super::defs_table::{has_risen_type, keeps_body_on_raise};
use super::super::world::{UnitKind, World, mk_unit};
use super::{
    MAX_RISEN_RADIUS, RAISE_COOLDOWN, RAISE_RADIUS, RAISING, RESERVE, SHOCK_BASE, SHOCK_MAX,
    SHOCK_PER_BODY, SHOCK_RADIUS,
};
use crate::sim::fmath::Det;
use crate::types::Vec2;

pub fn dist(a: Vec2, b: Vec2) -> f32 {
    (a.x - b.x).det_hypot(a.y - b.y)
}

/// The extracted corpse test `N` (`c3:18596-18610`): a dead body that is a
/// real, unclaimed, unraised, non-undead corpse on the ground, and one whose
/// brush has a risen type (`c3:18607`, `void 0 !== v.b[e.type[s]]`).
pub fn raiseable(w: &World, s: usize) -> bool {
    let u = &w.units[s];
    !u.alive
        && u.hp <= 0.0
        && u.z <= 4.0
        && !u.extracted_undead()
        && !u.corpse.eaten
        && !u.corpse.gone
        && !u.corpse.raised
        && u.corpse.claimed_by == 0
        && has_risen_type(&UNIT_DEFS[u.def].name)
}

/// The corpse a Necromancer is winding up over, if it still is: same slot,
/// same stamp, still raiseable (`c3:18564-18570`, `N(o, s) && o.time[s] === aimY`).
pub fn reserved_corpse(w: &World, i: usize) -> Option<usize> {
    let slot = w.units[i].aim.x as usize;
    let stamp = w.units[i].aim.y;
    (slot < w.units.len() && raiseable(w, slot) && w.units[slot].hit_at == stamp).then_some(slot)
}

/// The corpses another mid-raise Necromancer has claimed, the extracted `H`
/// scan targets (`c3:18635-18649`): each is off limits within `2 * k`.
fn reserved_targets(w: &World, i: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for (j, u) in w.units.iter().enumerate() {
        if j != i
            && u.alive
            && matches!(u.kind, UnitKind::Necromancer)
            && u.sub_state == RAISING
            && let Some(r) = reserved_corpse(w, j)
        {
            out.push(r);
        }
    }
    out
}

/// Another Necromancer mid-raise has this corpse within its reserve radius:
/// the extracted `H(t, i, x, y, 2k)` (`c3:18635-18649`).
pub fn reserved_by_other(w: &World, i: usize, s: usize) -> bool {
    let p = w.units[s].pos;
    reserved_targets(w, i)
        .into_iter()
        .any(|r| dist(w.units[r].pos, p) < RESERVE)
}

/// The nearest corpse worth aiming at (`c3:18507-18524`): no range cap, and a
/// corpse reserved by another mid-raise Necromancer is skipped.
pub fn nearest_corpse(w: &World, i: usize) -> Option<usize> {
    let taken = reserved_targets(w, i);
    let mut best = None;
    let mut best_d = f32::INFINITY;
    for s in 0..w.units.len() {
        if !raiseable(w, s) {
            continue;
        }
        let p = w.units[s].pos;
        if taken.iter().any(|&r| dist(w.units[r].pos, p) < RESERVE) {
            continue;
        }
        let d = dist(w.units[i].pos, p);
        if d < best_d {
            best_d = d;
            best = Some(s);
        }
    }
    best
}

/// The raise itself (`c3:18373-18470`): every raiseable body within
/// [`RAISE_RADIUS`] of the target rises, then morale takes the shock.
///
/// The bundle's `He(base, type, keep)` (`c3:5129-5173`) has two arms. Keeping kinds take
/// `{...base, ...r}` (`:5148-5158`), so the risen body is the corpse's own def with `undead`,
/// `risenFrom` and the Undead faction; template kinds take `...Ie.a` (`:5159-5172`), so only
/// the corpse's physical fields and radius survive. Both carry the corpse's radius and the
/// skeleton bit (`:18439`). `risenFrom` is a lookup key, not a stat source: `He` never reads a
/// field through it (`:10538`, `:7446`, `:7805`, `:8578`, `:18307`).
pub(super) fn raise(w: &mut World, i: usize, slot: usize) {
    let at = w.units[slot].pos;
    let n = w.units.len();
    let z_def = index_of("Zombie");
    let team = w.units[i].team;
    let cohort = w.units[i].cohort;
    let mut count = 0u32;
    for b in 0..n {
        if !raiseable(w, b) || dist(w.units[b].pos, at) > RAISE_RADIUS {
            continue;
        }
        let (pos, facing, size, base_def, base_hp) = {
            let src = &w.units[b];
            (
                src.pos,
                src.facing,
                src.radius.min(MAX_RISEN_RADIUS),
                src.def,
                src.max_hp,
            )
        };
        let keeps_body = keeps_body_on_raise(&UNIT_DEFS[base_def].name);
        let def = if keeps_body { base_def } else { z_def };
        let mut z = mk_unit(0, team, def, pos);
        z.id = w.units.len() as u32;
        // Extracted `u.skeleton[f] = 1` (`c3e6031.pretty.js:18439`): a raised
        // body is a skeleton, whatever brush it was.
        z.skeleton = true;
        // Both arms set `look.undead = true` (`:5134`), not only the template arm.
        z.undead = true;
        z.risen_from = Some(base_def);
        z.facing = if facing > 0.0 {
            0.0
        } else {
            std::f32::consts::PI
        };
        // The keeping arm is `{...base}` (`:5150`): the corpse's hp stays its own.
        // The template arm scales the Zombie template's hp by the corpse's radius (`:5168`).
        let area = (size / UNIT_DEFS[def].radius).det_powi(2);
        z.radius = size;
        z.max_hp = if keeps_body {
            base_hp
        } else {
            UNIT_DEFS[def].hp * area
        };
        z.hp = z.max_hp;
        z.cohort = cohort;
        w.units.push(z);
        if cohort >= 0 {
            w.join_cohort(cohort, team);
        }
        w.units[b].corpse.raised = true;
        count += 1;
    }
    if count == 0 {
        w.units[i].sub_state = 0;
        return;
    }
    let shock = (SHOCK_BASE + SHOCK_PER_BODY * (count as f32 - 1.0)).min(SHOCK_MAX);
    for k in 0..n {
        let (alive, prop, undead, pos) = {
            let u = &w.units[k];
            (u.alive, u.is_prop(), u.extracted_undead(), u.pos)
        };
        if !alive || prop || undead {
            continue;
        }
        let d = dist(pos, at);
        if d <= SHOCK_RADIUS {
            w.units[k].morale = (w.units[k].morale - shock * (1.0 - d / SHOCK_RADIUS)).max(0.0);
        }
    }
    w.units[i].sub_state = 0;
    w.units[i].cooldown = RAISE_COOLDOWN;
}

#[cfg(test)]
#[path = "necromancer_raise_tests.rs"]
mod tests;
