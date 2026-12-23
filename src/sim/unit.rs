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
    /// Extracted `flinchAt[i]` (`c3e6031.pretty.js:11228-11235`): sim time at which
    /// this body took near-miss morale suppression; 0 when none. Drives the render
    /// duck pose (sizeY and eye close) for ~0.61 s after the near miss.
    pub flinch_at: f32,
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
    /// Extracted `threatX[i]` (`c3e6031:4382`): the weighted sum of every enemy
    /// inside 110 px, pointing from this unit toward the enemy mass. The flee
    /// goal starts from its negation (`:11504`) rather than from one target.
    pub threat_x: f32,
    /// Extracted `threatY[i]` (`c3e6031:4383`): the y component of [`Self::threat_x`].
    pub threat_y: f32,
    /// Extracted `threat[i]` (`c3e6031:4384`): the scalar weight sum behind the
    /// threat vector, `sum(R)`.
    pub threat: f32,
    /// Extracted `odds[i]` (`c3e6031:4385`): enemy strength over own side's
    /// strength inside 110 px, cached by the perception think tick and read by
    /// the morale pass (`:6109`). A quiet field is 0, so no morale penalty.
    pub odds: f32,
    /// Extracted `wander[i]` (`c3e6031:13446`): a wandering angle, seeded from
    /// the spawn heading (`:6930`) and advanced by `9 * rng.signed() * dt` while
    /// the body burns (`:11513`), so a burning unit staggers and seeks water
    /// instead of marching in a straight line.
    pub wander: f32,
    /// Extracted `roamUntil[i]` and `roaming[i]` (module 510, `:13741-13789`):
    /// the per-body idle-roam timer and whether it is walking its wander angle.
    pub roam_until: f32,
    pub roaming: bool,
    /// The Snake's `link`/`linkGen`/`linkAt`/`aimY`/`lastVictim`/`aimX` slice
    /// (`c3e6031.pretty.js:20845-21053`). Its brain, carry and hooks own it;
    /// `subState`/`timer`/`cooldown`/`hurled` stay on the shared fields.
    pub snake: super::snake::Snake,
    pub flash: f32,
    pub hit_at: f32,
    /// The unit that dealt the last blow, `-1` for a hazard or none yet. The
    /// hill's `onDamaged` (`module527.txt:445-452`) reads it to remember its
    /// foe; `damage::apply` writes it and the hill tick clears it.
    pub last_attacker: i32,
    /// Sim time of this unit's last successful attack, the extracted
    /// `u.firedAt[i] = t.time` (`c3e6031.pretty.js:11492`). A holds-ground
    /// unit's `Alert` hold is measured from it (`super::step_move::
    /// HOLD_PATIENCE`), so a unit that keeps shooting never loses its hold.
    pub fired_at: f32,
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
    /// an ant is walking to — its forage patch, a dig site, a corpse. The
    /// colony's ants and the Dragon's leap read it; the leap stores its landing
    /// point here (`c3e6031.pretty.js:2020-2021`).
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
    /// Extracted `homeX/homeY` (`c3e6031:6927-6928`): spawn position, stamped once.
    pub home_x: f32,
    pub home_y: f32,
    /// Extracted `slotX/slotY` (`c3e6031:3966-4049`): laid-out formation slot.
    pub slot_x: f32,
    pub slot_y: f32,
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
    /// Extracted `reactTime[i]` (`c3e6031.pretty.js:6935`): the per-unit reaction
    /// delay, stamped at spawn as `reactionTime * rng.range(0.4, 2)`. `react` is
    /// armed from this field, not from the bare def value.
    pub react_time: f32,
    /// Extracted `burn[i] > 0` gate: a burning body's plague is suppressed
    /// (`c3e6031.pretty.js:12495`).
    pub burning: f32,
    /// Extracted `kindled[i]` (`c3e6031.pretty.js:11069`, `:22397`): set on
    /// kindle; cleared when water quenches the burn (`:870-873`). Distinct
    /// from `burning`: a body may be kindled without an active burn timer.
    pub kindled: bool,
    /// Extracted `hatless[i]` (`c3e6031.pretty.js:11290`): a hat knocked off by a
    /// blast (`:11160-11163`) stays off for this body's life. The renderer reads
    /// it as `v_shape & 64` (`:22209`, `:27239`). Re-recorded 2026-12-16 with the
    /// hat knock-off arm.
    pub hatless: bool,
    /// Extracted `blind[i]` (`c3e6031.pretty.js:3889`): an eye-shot arrow from
    /// behind blinds permanently; the slot is cleared only on reuse
    /// (`:13556-13573`). Sight then drops to 55 px (`:6058`). Re-recorded
    /// 2026-12-16 with the eye-shot blind arm.
    pub blind: bool,
    /// The target the current reaction pause was armed for, so a *changed*
    /// target re-arms it (`c3e6031.pretty.js:6155-6174`).
    pub react_target: Option<usize>,
    /// Extracted `target[i]` (`c3e6031.pretty.js:6160`): the unit's current
    /// target, held between perception scans.
    pub target: Option<usize>,
    /// Extracted `hidden`/`unseen`/`unseenBySeers`/`targetGen` (`:13339`,
    /// `:13481`, `:13489-13490`): the concealment slice and the target slot's
    /// generation. [`super::conceal_state::ConcealState`] documents each field.
    pub conceal: super::conceal_state::ConcealState,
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
    /// Extracted `dodgeX/dodgeY/dodgeDelay/dodgeTime` (`c3:11222-11225`): the
    /// grenade warning's escape direction and the delay before the run starts.
    pub dodge_x: f32,
    pub dodge_y: f32,
    pub dodge_delay: f32,
    pub dodge_time: f32,
    /// Extracted `u.pathing[i]` (`c3e6031.pretty.js:6182`, `:3964`, `:11842`,
    /// `:14001`): set while a forced goal (nav route or dodge run) owns the body,
    /// which bypasses standoff, flock and the formation force (`:16943`).
    pub pathing: bool,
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
    /// The Giant's attack sub-state and timer, the extracted `subState`/`timer`
    /// slice the two wind-ups run on (`c3e6031.pretty.js:21467-21567`).
    pub giant: super::giant_attack::Giant,
    /// The Dragon's leap/kick sub-state and timer, the extracted
    /// `subState`/`timer` slice its own brain runs on
    /// (`c3e6031.pretty.js:1555-2069`).
    pub dragon: super::dragon::Dragon,
    /// The Cheetah's pounce/bite/leap sub-state, timer, victim and leap aim
    /// (`c3e6031.pretty.js:23186-23448`).
    pub cheetah: super::cheetah::Cheetah,
    /// The Ninja's `subState` bitfield, aim clocks, hop clock and dash state
    /// (`c3e6031.pretty.js:22786-23080`).
    pub ninja: super::ninja::Ninja,
    /// The Archer's own aim and bow-draw deadline (`c3e6031.pretty.js:22350`,
    /// `:22357`). Its brain owns them; no other brush reads them.
    pub archer: super::archer::Archer,
    /// The Boar's `role[i]` (`c3e6031.pretty.js:22546`). Its brain owns it; the
    /// `subState`/`timer` slice stays on the shared fields like Cavalry's.
    pub boar: super::boar::Boar,
    /// The Alligator's `jaws`/`jawsGen`/`jawsUntil`/`lastVictim`/`aimX` slice
    /// (`c3e6031.pretty.js:2094-2218`, `:2366-2369`). Its brain and damage hook
    /// own it; `subState`/`timer` stay on the shared fields.
    pub alligator: super::alligator::Alligator,
    /// The Piranha's `lastVictim`/`aimX` slice and its spawn `heading`
    /// (`c3e6031.pretty.js:5251-5434`). Its brain owns it; `timer`/`wander` stay
    /// on the shared fields.
    pub piranha: super::piranha::Piranha,
    /// The Ape's `rage`/`aimY`/`nextThrow`/`lastVictim`/`aimX`/`perchGen` slice
    /// (`c3e6031.pretty.js:17219-17712`). Its brain and hooks own it;
    /// `subState`/`timer` stay on the shared fields.
    pub ape: super::ape::Ape,
    /// Extracted `skeleton[i] = 1` (`c3e6031.pretty.js:18439`): a body a
    /// Necromancer raised from a corpse, which draws as a rib cage rather than
    /// a whole brush. Only the raise sets it.
    pub skeleton: bool,
    /// Extracted `look.undead` (`c3e6031.pretty.js:5134`): the eye and overlays follow this flag, not the brush.
    pub undead: bool,
    /// Extracted `risenFrom` (`:5144`, `:10538`): def index of the corpse body kept on the raise.
    pub risen_from: Option<usize>,
    /// The render-facing animation channels stepped every tick: mood, sway, walk
    /// phase and the Giant's meal timer ([`super::anim`]).
    pub anim: super::anim::Anim,
    /// Extracted `gen[i]`: how many times this unit slot has been reused
    /// (`c3e6031.pretty.js:14314`, `u.gen[killer]` in the kill record). With
    /// [`Unit::id`] it tells two ants poured into the same slot apart.
    pub generation: u32,
    /// While a Giant holds this body in its hurl, the radius to put back on
    /// release (`k.c[type].radius`, `c3e6031.pretty.js:21802`, `:21887`).
    /// `None` for every body nobody is holding.
    pub held: Option<f32>,
    /// Extracted `hurled[i] = 1` (`c3e6031.pretty.js:21697`, `:21779`): a body a
    /// Giant has grabbed. It cannot be grabbed again, and when it lands it
    /// damages and knocks back what it hits (`:11392-11422`).
    pub hurled: bool,
}

pub use super::unit_kind::{UnitKind, kind_of};

#[path = "unit_impl.rs"]
mod unit_impl;

#[path = "unit_mk.rs"]
mod unit_mk;

pub use unit_mk::mk_unit;
