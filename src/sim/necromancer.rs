//! The Necromancer's brain: the extracted corpse-driven raise.
//!
//! The bundle's Necromancer does not conjure a Zombie out of nothing. Its
//! brain (`c3e6031.pretty.js:18240-18620`) looks for a *corpse* (a ghost
//! record), walks or hops to it, and after a wind-up raises the bodies lying
//! around it:
//!
//! - **role gate** (`c3:18483-18525`): it only raises once no blow has landed
//!   for 8 s (`lastBlow`, `:18486`), or after 1.5 s when every living
//!   combatant shares one faction (`:18487-18504`). The role is a latch: once
//!   set it holds until no corpse is left (`:18525`), and is cleared then.
//! - **corpse choice** (`c3:18507-18524`): the nearest corpse with no range
//!   cap, skipping one another mid-raise Necromancer has reserved
//!   (`H`, `:18635-18649`).
//! - **hop** (`c3:18526-18536`): a corpse farther than 120 px is teleported to,
//!   landing 28 px from it, at most once per 6 s (`hopStart`, `:18362`) and
//!   only when no enemy is within 120 px of the corpse.
//! - **seek** (`c3:18541-18550`): a corpse farther than 320 px is walked to at
//!   `walkSpeed`; inside that the raise starts at once.
//! - **raise wind-up** (`c3:18399-18482`): the aim is the corpse slot and its
//!   death stamp; the wind-up is 1.2 s and is dropped if the corpse is gone or
//!   an enemy comes within 120 px.
//! - **raise** (`c3:18413-18478`): every raiseable body within 90 px of the
//!   target rises as the corpse's brush at its position and facing, owned by
//!   the Necromancer's team, sized `radius = min(46, corpse size)`,
//!   `area = (radius / def.radius)^2`, `hp = maxHp = def.maxHp * area`. Each
//!   corpse rises once (`raised[b] = 1`) and the raise costs a 0.5 s cooldown.
//! - **shock** (`c3:18441-18462`): every non-prop, non-undead body within
//!   240 px loses `r * (1 - d / 240)`, `r = min(1, 0.8 + 0.05 * (bodies - 1))`.
//!
//! Our port models a corpse as the dead unit itself, so the bundle's ghost
//! settling (`L`, `:18588-18595`) has no counterpart. The extracted teleport
//! sound and six-puff ring are emitted on both hops, and the raise wind-up
//! queues its own `Raise` voice. The enemy-evade hop (`:18376-18395`) is ported
//! beside the corpse hop, sharing its `hopStart` cooldown.

use super::state;
use super::world::{UnitKind, World};
use crate::types::Vec2;

use super::necromancer_consts::{
    ENEMY_SIGHT, EVADE_TRIGGER, HOP_CLEAR, HOP_COOLDOWN, HOP_GAP, MAX_RISEN_RADIUS, RAISE_COOLDOWN,
    RAISE_RADIUS, RAISE_TIME, RAISING, RESERVE, ROLE_GRACE, ROLE_QUIET, SEEK_RANGE, SHOCK_BASE,
    SHOCK_MAX, SHOCK_PER_BODY, SHOCK_RADIUS,
};

#[path = "necromancer_raise.rs"]
mod raise_impl;
#[path = "necromancer_seek.rs"]
mod seek;

pub use raise_impl::{nearest_corpse, reserved_by_other, reserved_corpse};

/// The extracted role gate (`c3:18483-18525`): a Necromancer raises once no
/// blow has landed for 8 s, or after a 1.5 s grace when the field holds one
/// faction. Factions are this port's teams; strays and the undead do not count.
fn role_ready(w: &World, i: usize) -> bool {
    let quiet = w.time - w.records.last_blow;
    if quiet >= ROLE_QUIET {
        return true;
    }
    if quiet < ROLE_GRACE {
        return false;
    }
    let mut faction = None;
    for (j, u) in w.units.iter().enumerate() {
        if j == i
            || !u.alive
            || u.hp <= 0.0
            || u.extracted_undead()
            || u.is_prop()
            || matches!(u.kind, UnitKind::Necromancer)
        {
            continue;
        }
        match faction {
            None => faction = Some(u.team),
            Some(f) if f != u.team => return false,
            Some(_) => {}
        }
    }
    true
}

/// Begin the wind-up over corpse `s` (`c3:18551-18557`).
fn start_raise(w: &mut World, i: usize, s: usize) {
    w.units[i].sub_state = RAISING;
    w.units[i].necro.raise_at = w.time + RAISE_TIME;
    w.units[i].aim = Vec2 {
        x: s as f32,
        y: w.units[s].hit_at,
    };
    seek::face(w, i, w.units[s].pos);
    // Extracted `Raise` voice (`c3:18557`): emitted at the corpse, size 1, as
    // the wind-up starts.
    let (at, who) = (w.units[s].pos, super::voices::who(&w.units[i]));
    w.sounds
        .emit_source(crate::audio::Sfx::Raise, 1.0, at.x, w.w, who);
}

/// Run one Necromancer's brain. Called from the step for every alive
/// Necromancer, because its brain is corpse-driven and does not need an enemy
/// target the way an attack does.
pub fn brain(w: &mut World, i: usize, target: Option<usize>, goal: Option<Vec2>, dt: f32) {
    // Extracted `D(t, i, u.x[i], u.y[i], 300)` (`c3:18374`).
    let enemy = seek::nearest_enemy(w, i, w.units[i].pos, ENEMY_SIGHT);
    // Extracted enemy-evade hop (`c3:18376-18395`): a fleeing Necromancer, or
    // one with an enemy inside 150 px, tries to hop 260 px away once its 6 s
    // gap has passed. A successful hop clears its work and returns at once.
    let fleeing = w.units[i].state == state::FLEE;
    if let Some(e) = enemy {
        let d = raise_impl::dist(w.units[e].pos, w.units[i].pos);
        if (fleeing || d < EVADE_TRIGGER)
            && w.time - w.units[i].necro.hop_start >= HOP_COOLDOWN
            && seek::evade_hop(w, i, e)
        {
            w.units[i].sub_state = 0;
            return;
        }
    }
    // Extracted flee arm (`c3:18375`, `:18396-18397`): the morale pass already
    // chose Flee, so the brain only drops its work and moves away.
    if fleeing {
        w.units[i].sub_state = 0;
        seek::flee(w, i, target, goal, dt);
        return;
    }
    if w.units[i].sub_state == RAISING {
        // The wind-up survives only while no enemy is within 120 px and the
        // aimed corpse is still the same raiseable one (`c3:18401-18408`).
        let close =
            enemy.is_some_and(|e| raise_impl::dist(w.units[e].pos, w.units[i].pos) < HOP_CLEAR);
        if !close && let Some(s) = reserved_corpse(w, i) {
            w.units[i].state = state::ENGAGE;
            seek::face(w, i, w.units[s].pos);
            if w.time >= w.units[i].necro.raise_at {
                raise_impl::raise(w, i, s);
            }
            return;
        }
        w.units[i].sub_state = 0;
    }
    // Extracted `role` latch (`c3:18483-18506`, `:18525`).
    if w.units[i].necro.role == 0 && role_ready(w, i) {
        w.units[i].necro.role = 1;
    }
    let s = if w.units[i].necro.role == 1 {
        nearest_corpse(w, i)
    } else {
        None
    };
    if w.units[i].necro.role == 1 && s.is_none() {
        w.units[i].necro.role = 0;
    }
    let mut want = Vec2 { x: 0.0, y: 0.0 };
    if let Some(s) = s {
        // Extracted hop (`c3:18526-18536`): a far corpse, no enemy near it,
        // and the 6 s gap since the last hop.
        let d = raise_impl::dist(w.units[i].pos, w.units[s].pos);
        if d > HOP_CLEAR
            && w.time - w.units[i].necro.hop_start >= HOP_COOLDOWN
            && seek::nearest_enemy(w, i, w.units[s].pos, HOP_CLEAR).is_none()
        {
            seek::hop_to(w, i, s);
        }
        let d = raise_impl::dist(w.units[i].pos, w.units[s].pos);
        w.units[i].state = state::ADVANCE;
        if d > SEEK_RANGE {
            want = seek::walk(w, i, s);
            seek::face(w, i, w.units[s].pos);
        } else if w.units[i].cooldown <= 0.0 {
            start_raise(w, i, s);
        } else {
            seek::face(w, i, w.units[s].pos);
        }
    } else {
        w.units[i].state = state::IDLE;
    }
    seek::push_away(w, i, enemy, &mut want);
    seek::move_with(w, i, want, dt);
}

#[cfg(test)]
#[path = "necromancer_fx_tests.rs"]
mod fx_tests;
#[cfg(test)]
#[path = "necromancer_pad_tests.rs"]
mod pad_tests;
#[cfg(test)]
#[path = "necromancer_raise_fixture_tests.rs"]
mod raise_fixture_tests;
#[cfg(test)]
#[path = "necromancer_seek_tests.rs"]
mod seek_tests;
#[cfg(test)]
#[path = "necromancer_tests.rs"]
mod tests;
