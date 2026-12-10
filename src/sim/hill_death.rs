//! Colony death: the extracted `re` release (`c3e6031.pretty.js:4520-4562`) and
//! the hill's own `onDeath` dust (`module527.txt:455-466`).
//!
//! Split from [`super::hill`] so the living hill and its death stay separate
//! files under the repo's cap.

use super::colony::Colony;
use super::defs::index_of;
use super::dust::DustKind;
use super::hill::is_hill;
use super::state;
use super::world::{World, mk_unit};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Radial speed every spilled reserve ant leaves with, the extracted
/// `u.vx[i] = 80 * cos(a)` (`c3e6031.pretty.js:4548-4549`).
pub const SPILL_SPEED: f32 = 80.0;

/// The extracted `Yt.n(size)` (`module527.txt:402-404`): `(G + B * size) * l.o`
/// with `G = 7`, `B = 5` and `l.o` module 380's `k = 1.1`
/// (`c3e6031.pretty.js:10870`), the mound's radius for a colony of `size`
/// (`:4531`, `:4574`). The audit's `7 + 5 * size` is the inner sum; the 1.1
/// scale is the bundle's own.
pub fn spill_radius(size: f32) -> f32 {
    (7.0 + 5.0 * size) * 1.1
}

/// Dust puffs the hill's `onDeath` adds (`module527.txt:457-465`).
pub const DEATH_PUFFS: usize = 4;
/// Size of each death puff, the extracted `0.9` (`module527.txt:462`).
pub const DEATH_PUFF_SIZE: f32 = 0.9;

/// Extracted colony death, `re(t, e)` (`c3e6031.pretty.js:4520-4561`): when the
/// hill body is gone the reserve spills out as live ants, every ant it owned is
/// released (`:4552-4553`), every corpse claim it held is dropped (`:4554-4560`),
/// and the reserve empties (`:4561`). `alive = 0` is what [`super::colony::tick`]
/// reads to stop pouring.
pub fn die(w: &mut World, colony: &mut Colony) {
    if !colony.alive {
        return;
    }
    if let Some(hill) = colony
        .hill_unit
        .filter(|i| *i < w.units.len() && is_hill(&w.units[*i]))
    {
        spill(w, colony, hill);
        dust(w, hill);
    }
    colony.alive = false;
    colony.workers = 0;
    colony.soldiers = 0;
    colony.eggs = 0;
    colony.food = 0.0;
    colony.hauls.clear();
    colony.state = super::colony_consts::HOME;
    for u in w.units.iter_mut() {
        if u.colony == colony.spawning {
            u.colony = 0;
            u.sub_state = state::ANT_HOME;
            u.haul = None;
        }
        if u.corpse.claimed_by == colony.spawning {
            u.corpse = super::corpse::Corpse::default();
        }
    }
}

/// The reserve spill (`c3e6031.pretty.js:4528-4550`): `indoors` ants leave the
/// hill, soldiers first, each headed radially out at [`SPILL_SPEED`].
fn spill(w: &mut World, colony: &Colony, hill: usize) {
    let indoors = colony.workers + colony.soldiers;
    if indoors == 0 {
        return;
    }
    let h = &w.units[hill];
    // `r = Yt.n(col.size[e])` (`:4531`): the spill ring is the mound's size
    // radius, not the hill body's raw radius. `aim.x` carries the size
    // (`module527.txt:4577`, grown at `c3e6031.pretty.js:4566-4578`).
    let r = spill_radius(h.aim.x);
    let (hx, hy, team) = (h.pos.x, h.pos.y, h.team);
    let mut soldiers = colony.soldiers;
    for _ in 0..indoors {
        let a = w.rng.next_f32() * std::f32::consts::TAU;
        let def = if soldiers > 0 {
            index_of("SoldierAnt")
        } else {
            index_of("Ant")
        };
        soldiers = soldiers.saturating_sub(1);
        let mut u = mk_unit(
            0,
            team,
            def,
            Vec2 {
                x: hx + a.det_cos() * r * 0.6,
                y: hy + a.det_sin() * r * 0.4,
            },
        );
        u.facing = a;
        u.vel = Vec2 {
            x: SPILL_SPEED * a.det_cos(),
            y: SPILL_SPEED * a.det_sin(),
        };
        // `u.colony[i] = 0` (`:4547`): a spilled ant belongs to no colony.
        u.colony = 0;
        u.cohort = -1;
        u.id = w.units.len() as u32;
        w.units.push(u);
    }
}

/// The hill's `onDeath` (`module527.txt:455-466`): four `Dust` puffs scattered
/// over the body.
fn dust(w: &mut World, hill: usize) {
    let h = &w.units[hill];
    let (x, y, r) = (h.pos.x, h.pos.y, h.radius);
    for _ in 0..DEATH_PUFFS {
        w.dust.add(
            x + w.rng.signed() * r,
            y + w.rng.signed() * r * 0.5,
            w.rng.next_f32() * std::f32::consts::TAU,
            DEATH_PUFF_SIZE,
            DustKind::Dust,
        );
    }
}
