//! The small unit constructor, shared by sim internals and tests.
//!
//! Split from [`super::unit`] so the entity's field list and the literal that fills it stay under
//! the repo's per-file cap. `spawn.rs` fills the same shape from a brush stroke.

use crate::sim::unit::{Unit, kind_of};
use crate::types::Vec2;

/// A unit of `def` at `pos`, at rest, with its extracted defaults.
pub fn mk_unit(id: u32, team: u8, def: usize, pos: Vec2) -> Unit {
    let d = &crate::sim::defs::UNIT_DEFS[def];
    Unit {
        id,
        team,
        def,
        pos,
        vel: Vec2 { x: 0.0, y: 0.0 },
        z: 0.0,
        vz: 0.0,
        facing: 0.0,
        hp: d.hp,
        max_hp: d.hp,
        alive: true,
        cooldown: 0.0,
        ammo: d.projectile.as_ref().map_or(0.0, |p| p.magazine()),
        reload: 0.0,
        radius: d.radius,
        strength: d.strength.unwrap_or(1.0),
        water_pace: 1.0,
        state: crate::sim::state::IDLE,
        sub_state: 0,
        timer: 0.0,
        state_time: 0.0,
        morale: crate::sim::morale::for_unit(&d.name).baseline,
        bravery: 1.0,
        fear: 0.0,
        noise: 0.0,
        flash: 1.0,
        hit_at: -1.0,
        last_attacker: -1,
        stun: 0.0,
        infection: 0.0,
        infect_team: team,
        split: 0,
        colony: -1,
        colony_state: 0,
        aim: pos,
        forage_timer: 0.0,
        cohort: -1,
        kind: kind_of(&d.name),
        death_dropped: false,
        plague: 0.0,
        plague_at: 0.0,
        plague_free: false,
        cough_at: 0.0,
        react: 0.0,
        burning: 0.0,
        react_target: None,
        target: None,
        next_think: 0,
        last_think: 0,
        stance: crate::sim::stance::Stance::default(),
        corpse: crate::sim::unit::Corpse::default(),
        haul: None,
        necro: crate::sim::necromancer_state::Necro::default(),
        slime: crate::sim::slime::Slime::default(),
        giant: crate::sim::giant_attack::Giant::default(),
        skeleton: false,
        anim: crate::sim::anim::Anim::seeded(id),
        generation: 0,
        held: None,
        hurled: false,
    }
}
