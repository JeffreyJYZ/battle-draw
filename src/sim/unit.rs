//! The unit body: its extracted per-unit state and the small constructors.
//!
//! Split from `world.rs` so the entity and the container stay separate; the
//! extracted field comments live here with the fields they explain.

use crate::types::Vec2;

pub use super::corpse::Corpse;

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
    /// A ranged weapon's magazine and reload (`c3e6031.pretty.js:12870-12878`):
    /// while `reload` is positive the unit does not fire. 0 for a melee body.
    pub ammo: f32,
    pub reload: f32,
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
    /// Extracted `noise[i]`, a sample of the shared noise layer (`c3e6031:6093`),
    /// read by the Boar brain as an Alert trigger (`:22582`).
    pub noise: f32,
    pub flash: f32,
    pub hit_at: f32,
    /// The unit that dealt the last blow, `-1` for a hazard or none yet. The
    /// hill's `onDamaged` (`module527.txt:445-452`) reads it to remember its
    /// foe; `damage::apply` writes it and the hill tick clears it.
    pub last_attacker: i32,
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
    /// Extracted `aimX[i]`/`aimY[i]` (`module527.txt:4694`, `:4750`): the point
    /// an ant is walking to — its forage patch, a dig site, a corpse. Only the
    /// colony's ants read it.
    pub aim: Vec2,
    /// The colony's own deadline for an ant, the extracted `u.timer[i]`
    /// (`module527.txt:4694`, `:477`) read from the ant brain. It is a separate
    /// field from `Unit::timer` because this port runs the combat state machine
    /// and the colony loop as two paths, and `state::entry_timer` rewrites
    /// `timer` on every combat state change.
    pub forage_timer: f32,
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
    /// Extracted `coughAt[i]` (`c3e6031.pretty.js:12510`, `:12517`): when the
    /// infected body last coughed, so the next one waits `O = 0.8` s.
    pub cough_at: f32,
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
    /// Extracted body-stance ramps: `prone`, `perch`/`climb` and the attack pose.
    /// [`super::stance`] owns the rules; the pose mapping and the shader read it.
    pub stance: super::stance::Stance,
    /// Extracted ghost bookkeeping (`c3e6031.pretty.js:4419-4428`): whether this
    /// corpse has been eaten, and which colony claimed it (`ghosts.colony[s]`,
    /// `:6729`). Only a dead unit reads as a claimable body.
    pub corpse: Corpse,
    /// The body a `Carrying` ant is hauling, the extracted `aimX`/`aimY` pair
    /// (`module527.txt:4674`) held as the corpse's index. `None` for every other
    /// ant.
    pub haul: Option<usize>,
    /// Extracted Necromancer `role[i]`/`hopStart[i]` (`c3e6031.pretty.js:18361-18362`).
    pub necro: super::necromancer_state::Necro,
    /// Extracted Slime `hopStart[i]`/`leaping[i]`/`timer[i]` (`c3e6031.pretty.js:13402`, `:13333`), plus the published arc.
    pub slime: super::slime::Slime,
    /// Extracted `skeleton[i] = 1` (`c3e6031.pretty.js:18439`): a body a
    /// Necromancer raised from a corpse, which draws as a rib cage rather than
    /// a whole brush. Only the raise sets it.
    pub skeleton: bool,
    /// The render-facing animation channels stepped every tick: mood, sway, walk
    /// phase and the Giant's meal timer ([`super::anim`]).
    pub anim: super::anim::Anim,
    /// Extracted `gen[i]`: how many times this unit slot has been reused
    /// (`c3e6031.pretty.js:14314`, `u.gen[killer]` in the kill record). With
    /// [`Unit::id`] it tells two ants poured into the same slot apart.
    pub generation: u32,
}

/// Extracted unit kinds this port needs to name. `Y.e` in the bundle is a larger
/// enum; only the members with behaviour here are named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind {
    Ant,
    SoldierAnt,
    /// Extracted `Y.e.AntHill` (`module527.txt:409`): a colony's own hill body.
    AntHill,
    Boar,
    Cavalry,
    Grenadier,
    /// Extracted `Y.e.Giant`: the one-eyed ogre that eats what it brings down.
    Giant,
    Zombie,
    /// Extracted `Y.e.Necromancer`: its brain raises corpses instead of
    /// attacking (`c3e6031.pretty.js:18240-18620`).
    Necromancer,
    Other,
}

impl UnitKind {
    /// Extracted `prop`: the hill is one (`module527.txt:413`), so it is a
    /// scenery body that can be damaged but never steered.
    pub fn is_prop(self) -> bool {
        matches!(self, UnitKind::AntHill)
    }
}

#[path = "unit_impl.rs"]
mod unit_impl;

/// Resolve a unit kind from its definition name.
pub fn kind_of(name: &str) -> UnitKind {
    match name {
        "Ant" => UnitKind::Ant,
        "SoldierAnt" => UnitKind::SoldierAnt,
        "AntHill" => UnitKind::AntHill,
        "Boar" => UnitKind::Boar,
        "Cavalry" => UnitKind::Cavalry,
        "Grenadier" => UnitKind::Grenadier,
        "Giant" => UnitKind::Giant,
        "Zombie" => UnitKind::Zombie,
        "Necromancer" => UnitKind::Necromancer,
        _ => UnitKind::Other,
    }
}

#[path = "unit_mk.rs"]
mod unit_mk;

pub use unit_mk::mk_unit;
