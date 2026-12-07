//! One unit stamped at a point, split from [`super::spawn`] so the stroke walk
//! and the entity literal each stay under the repo's per-file cap.

use super::defs::UNIT_DEFS;
use super::world::Unit;
use crate::types::Vec2;

pub fn push_unit(
    out: &mut Vec<Unit>,
    id: &mut u32,
    team: u8,
    brush: usize,
    pos: Vec2,
    facing: f32,
) {
    let def = &UNIT_DEFS[brush];
    out.push(Unit {
        id: *id,
        team,
        def: brush,
        pos,
        vel: Vec2 { x: 0.0, y: 0.0 },
        z: 0.0,
        vz: 0.0,
        facing,
        hp: def.hp,
        max_hp: def.hp,
        alive: true,
        cooldown: 0.0,
        ammo: def.projectile.as_ref().map_or(0.0, |p| p.magazine()),
        reload: 0.0,
        radius: def.radius,
        strength: def.strength.unwrap_or(1.0),
        water_pace: 1.0,
        state: super::state::IDLE,
        sub_state: 0,
        timer: 0.0,
        state_time: 0.0,
        morale: super::morale::for_unit(&def.name).baseline,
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
        kind: super::world::kind_of(&def.name),
        death_dropped: false,
        bravery: 1.0,
        plague: 0.0,
        plague_at: 0.0,
        plague_free: false,
        react: 0.0,
        burning: 0.0,
        react_target: None,
        next_think: 0,
        last_think: 0,
        target: None,
        stance: super::stance::Stance::default(),
        corpse: super::unit::Corpse::default(),
        haul: None,
        necro: super::necromancer_state::Necro::default(),
        anim: super::anim::Anim::seeded(*id),
        generation: 0,
    });
    *id += 1;
}
