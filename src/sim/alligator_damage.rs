//! The Alligator's damage hook (`c3e6031.pretty.js:2170-2184`), called from
//! [`super::super::damage::apply_cause_with`] after HP is subtracted, the same
//! point the bundle calls `onDamaged` from `T` (`:11005-11030`).

use super::helpers::{charge_sound, mark_victim, recruit};
use super::{HP_MIN, JAWS_LOCK, MARK_TIMER};
use crate::sim::world::World;

/// Extracted `onDamaged(t,i,e)` (`:2170-2184`): only a live, hostile attacker
/// while the Alligator keeps at least 20% HP; always locks the victim with
/// `M`, and when the lock was not already on that same attacker also recruits
/// the nearby herd with `E(..., !0)` and raises the Charge sound at size 1.
pub fn on_damaged(w: &mut World, i: usize, attacker: i32) {
    if attacker < 0 {
        return;
    }
    let a = attacker as usize;
    if a >= w.units.len() || !w.units[a].alive {
        return;
    }
    if w.units[a].team == w.units[i].team {
        return;
    }
    if w.units[i].hp < HP_MIN * w.units[i].max_hp {
        return;
    }
    let n = w.units[i].sub_state != JAWS_LOCK || w.units[i].alligator.last_victim != attacker;
    mark_victim(w, i, a, MARK_TIMER);
    if n {
        recruit(w, i, a, MARK_TIMER);
        charge_sound(w, i);
    }
}
