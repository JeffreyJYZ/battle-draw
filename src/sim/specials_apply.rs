//! The lifecycle special effects themselves, one function per extracted
//! behaviour: infection, the rise, and the Boar's water heal.
//!
//! Numbers come from [`super::specials`]; this module only routes them. The
//! explosive half lives in [`super::specials_blast`] and the split/peel half in
//! [`super::specials_split`], re-exported here so callers keep their paths.

use super::defs::{UNIT_DEFS, index_of};
use super::dust::DustKind;
use super::specials::{BOAR_HEAL_BELOW, BOAR_HEAL_PUFF_SIZE, BOAR_HEAL_PUFF_TICKS, BOAR_HEAL_RATE};
use super::world::{World, mk_unit};

pub use super::specials_blast::{barrel_death, blast, grenadier_death_drop};
pub use super::specials_split::{peel_slip, split_slime};

fn unit_name(w: &World, i: usize) -> String {
    super::defs::UNIT_DEFS[w.units[i].def].name.clone()
}

/// Zombie bite: infect on a hit (extracted `c3e6031:11041-11056`, called from
/// `:15320` with `0.8 * c`, where `c` is the bite's shield/water multiplier).
///
/// `infection = 1/0` because a zombifying unit sets `turnsWhenKilled`
/// (`11049`), so the timer never reaches zero on its own. The per-kind risen
/// type (`infectType`, `:11052`) stays row 22's accepted divergence: this port
/// raises every corpse as one Zombie def.
pub fn infect(w: &mut World, target: usize, attacker: usize, chance: f32) {
    let (alive, infectable, undead, infected) = {
        let u = &w.units[target];
        (
            u.alive,
            UNIT_DEFS[u.def].infectable,
            u.undead || u.skeleton,
            u.infection > 0.0,
        )
    };
    if !alive || infected || !infectable || undead {
        return;
    }
    // Bundle `skeleton[n] === 1` gate (`c3:11047`): a raised body has no bite.
    if w.units[attacker].skeleton {
        return;
    }
    if w.rng.next_f32() >= chance {
        return;
    }
    w.units[target].infection = f32::INFINITY;
    w.units[target].infect_team = w.units[attacker].team;
    w.stats.infections += 1;
}

/// Raise an infected corpse as a Zombie on the infecting team, then clear it
/// (the extracted lifecycle pass, `c3e6031.pretty.js:6606-6630`).
pub fn raise_if_infected(w: &mut World, i: usize) {
    let (alive, infection, team, pos) = {
        let u = &w.units[i];
        (u.alive, u.infection, u.infect_team, u.pos)
    };
    if alive || infection <= 0.0 {
        return;
    }
    w.units[i].infection = 0.0;
    w.stats.turned += 1;
    let mut z = mk_unit(0, team, index_of("Zombie"), pos);
    z.id = w.units.len() as u32;
    w.units.push(z);
}

/// Boar water heal (`c3e6031.pretty.js:1082`, gate `893-906`): Idle, wet, not
/// frozen, shallower than the deep threshold and below 85% HP; it puffs Dust
/// every 30 ticks, offset by its unit index.
pub fn water_heal(w: &mut World, i: usize, dt: f32) {
    let (alive, state, hp, max, pos) = {
        let u = &w.units[i];
        (u.alive, u.state, u.hp, u.max_hp, u.pos)
    };
    if !alive || state != super::state::IDLE || unit_name(w, i) != "Boar" {
        return;
    }
    if hp >= max * BOAR_HEAL_BELOW {
        return;
    }
    // The outer water pass's guards are `wetAt` and `!frozenAt` (`:850`), and the
    // heal adds `depthAt < 0.75` (`:894`). `depth_at` is already zero under a
    // live ice cell, so a frozen pond heals nothing and a dry dab is no water.
    let depth = w.depth_at(pos);
    if depth < super::terrain_mask::WET_LEVEL || depth >= super::terrain_mask::DEEP_LEVEL {
        return;
    }
    w.units[i].hp = (w.units[i].hp + BOAR_HEAL_RATE * dt).min(max);
    if (w.tick + i as u64).is_multiple_of(BOAR_HEAL_PUFF_TICKS) {
        let dx = 4.0 * w.rng.signed();
        let angle = w.rng.next_f32() * std::f32::consts::TAU;
        w.dust.add(
            pos.x + dx,
            pos.y,
            angle,
            BOAR_HEAL_PUFF_SIZE,
            DustKind::Dust,
        );
    }
}

#[cfg(test)]
#[path = "specials_apply_tests.rs"]
mod tests;
