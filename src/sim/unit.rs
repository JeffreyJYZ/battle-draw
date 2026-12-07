//! The unit body: its extracted per-unit state and the small constructors.
//!
//! Split from `world.rs` so the entity and the container stay separate; the
//! extracted field comments live here with the fields they explain.

use crate::types::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub id: u32,
    pub team: u8,
    pub def: usize,
    pub pos: Vec2,
    pub vel: Vec2,
    /// Extracted vertical height in px (`c3e6031:13325`, `this.z`). A thrown body
    /// rises, travels and lands; `TOSS_GRAVITY` pulls it back.
    pub z: f32,
    /// Vertical speed, px/s (`this.vz`, `c3e6031:2597`). Positive is up.
    pub vz: f32,
    pub facing: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub alive: bool,
    pub cooldown: f32,
    pub radius: f32,
    pub strength: f32,
    pub water_pace: f32,
    pub state: u8,
    pub sub_state: u8,
    pub timer: f32,
    /// Seconds in the current state. The extracted morale pass reads `stateTime`
    /// before rallying out of Flee (`c3e6031:6142`).
    pub state_time: f32,
    pub morale: f32,
    /// Extracted `bravery[i]`, stamped once at spawn from
    /// `rng.range(0.85, 1.15)` (`c3e6031.pretty.js:6934`) and multiplied into
    /// the morale baseline (`:6111`). A braver unit's morale sits higher before
    /// any odds, fear or wound term pulls it down.
    pub bravery: f32,
    /// Extracted `fear[i]`, a sample of the fear field at the unit's feet
    /// (`c3e6031:6092`). Feeds `-fear*fearWeight` in the morale target.
    pub fear: f32,
    pub flash: f32,
    pub hit_at: f32,
    /// Seconds of the extracted `stun` timer; a stunned unit is not steered or
    /// allowed to attack (`c3e6031:6164`, `17106`).
    pub stun: f32,
    /// Seconds of infection left, `f32::INFINITY` while it never expires (the
    /// extracted `turnsWhenKilled` case, `c3e6031:11049`).
    pub infection: f32,
    /// Team the infection will raise the corpse for (`infectTeam`).
    pub infect_team: u8,
    /// Slime split generation, 0 for a whole slime (`c3e6031:19002`).
    pub split: u8,
    pub colony: i32,
    pub colony_state: u8,
    /// Extracted `group[i]` (`c3e6031:6921`): the cohort id, `-1` when ungrouped.
    /// Casualties in a cohort lower its living members' morale (`casualtyRatio`).
    pub cohort: i32,
    /// The extracted unit kind (`Y.e`), resolved once from the definition name.
    pub kind: UnitKind,
    /// Set once a corpse has run its `onDeath` drop, so it fires only once
    /// (`c3e6031.pretty.js:5092`, a Grenadier's grenade).
    pub death_dropped: bool,
    /// Extracted plague timer `plague[i]`: seconds of infection left, 0 when
    /// healthy (`c3e6031.pretty.js:12480`). Past the 4 s onset it drains HP and
    /// morale, stays contagious, and multiplies incoming damage by
    /// [`super::plague::DAMAGE_MULT`].
    pub plague: f32,
    /// Extracted `plagueAt[i]`: when the current infection started
    /// (`c3e6031.pretty.js:12481`), so onset is `time - plague_at >= 4`.
    pub plague_at: f32,
    /// Extracted `plagueFree[i]`: a unit that survived the plague never catches
    /// it again (`c3e6031.pretty.js:12500`).
    pub plague_free: bool,
    /// Extracted `react[i]` (`c3e6031.pretty.js:6172`, seeded from
    /// `reactTime[i]` on a fresh sighting): seconds left before the unit acts on
    /// a target it has only just noticed.
    pub react: f32,
    /// Extracted `burn[i] > 0` gate: a burning body's plague is suppressed
    /// (`c3e6031.pretty.js:12495`).
    pub burning: f32,
    /// The target the current reaction pause was armed for, so a *changed*
    /// target re-arms it (`c3e6031.pretty.js:6155-6174`).
    pub react_target: Option<usize>,
    /// Extracted `target[i]` (`c3e6031.pretty.js:6160`): the unit's current
    /// target, held between perception scans.
    pub target: Option<usize>,
    /// Extracted `nextThink[i]` (`c3e6031.pretty.js:6043`): the tick at which
    /// this unit re-runs its perception scan. A unit does **not** look for a
    /// target every tick; it thinks on a staggered cadence.
    pub next_think: u64,
    /// Extracted `lastThink[i]` (`:6042`), kept for the morale pass which only
    /// runs for units that thought this tick.
    pub last_think: u64,
}

/// Extracted unit kinds this port needs to name. `Y.e` in the bundle is a larger
/// enum; only the members with behaviour here are named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind {
    Ant,
    SoldierAnt,
    Boar,
    Cavalry,
    Grenadier,
    Zombie,
    Other,
}

impl Unit {
    /// Extracted `T(u, i)` immunity test (`c3e6031.pretty.js:12466-12473`): the
    /// undead, props and declared carriers never catch the plague.
    pub fn extracted_undead(&self) -> bool {
        matches!(self.kind, UnitKind::Zombie)
    }

    pub fn hp_ratio(&self) -> f32 {
        if self.max_hp > 0.0 {
            self.hp / self.max_hp
        } else {
            0.0
        }
    }

    /// Extracted `Et(units, i)` (`c3e6031:11322`): a body is airborne while it is
    /// above the ground or still rising.
    pub fn airborne(&self) -> bool {
        self.z > 0.0 || self.vz > 0.0
    }
}

/// Resolve a unit kind from its definition name.
pub fn kind_of(name: &str) -> UnitKind {
    match name {
        "Ant" => UnitKind::Ant,
        "SoldierAnt" => UnitKind::SoldierAnt,
        "Boar" => UnitKind::Boar,
        "Cavalry" => UnitKind::Cavalry,
        "Grenadier" => UnitKind::Grenadier,
        "Zombie" => UnitKind::Zombie,
        _ => UnitKind::Other,
    }
}

/// Small constructor shared by sim internals and tests.
pub fn mk_unit(id: u32, team: u8, def: usize, pos: Vec2) -> Unit {
    let d = &super::defs::UNIT_DEFS[def];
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
        radius: d.radius,
        strength: d.strength.unwrap_or(1.0),
        water_pace: 1.0,
        state: super::state::IDLE,
        sub_state: 0,
        timer: 0.0,
        state_time: 0.0,
        morale: super::morale::for_unit(&d.name).baseline,
        bravery: 1.0,
        fear: 0.0,
        flash: 1.0,
        hit_at: -1.0,
        stun: 0.0,
        infection: 0.0,
        infect_team: team,
        split: 0,
        colony: -1,
        colony_state: 0,
        cohort: -1,
        kind: kind_of(&d.name),
        death_dropped: false,
        plague: 0.0,
        plague_at: 0.0,
        plague_free: false,
        react: 0.0,
        burning: 0.0,
        react_target: None,
        target: None,
        next_think: 0,
        last_think: 0,
    }
}
