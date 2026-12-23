//! The Ape's own brain, damage and landing hooks and its hurl
//! (`c3e6031.pretty.js:17239-17712`).
//!
//! Extracted: `init` `:17310-17312`, `onDamaged` `:17313-17315`, `onLanded`
//! `:17316-17372`, `brain` `:17373-17656`; helpers `U` `:17658-17660`,
//! `J` `:17663-17676`, `Q` `:17677-17691`, `$` `:17692-17712`, `tt` `:17713-17718`,
//! `et` `:17719-17764`, `nt` `:17765-17770`, `it` `:17771-17805`, `at`
//! `:17806-17937`. The module constants are `:17219-17236`.
//!
//! The bundle keeps `rage`, `perchGen`, `lastVictim`, `aimX` and `aimY` in the
//! shared per-unit arrays. This port keeps them in [`Ape`], reuses
//! `Unit::sub_state`/`Unit::timer` like the Boar does, and reuses
//! `Unit::target`, `Unit::hurled` and `Unit::stance`.
//!
//! Documented divergences, each because the port has no counterpart:
//! - The perch is a terrain tree, not a unit, so `perchGen`, `role[c]` and
//!   `aimY[c]` (writes onto the tree at `:17419-17423`) have no slot; the perch
//!   pass already tracks a tree by unit id. Its climbing/leaving/hidden ramp is
//!   [`super::stance::tick`]'s, not duplicated here.
//! - The bundle has separate `heading` and `face`; this port has one
//!   `Unit::facing`, so the brain never writes the bundle's `face = NaN`.
//! - `ApeCavalry` has no brush in this port (`defs_table_tests`), and no Horse
//!   is a unit either, so the mount arm `it` (`:17771-17805`) never finds one;
//!   it is carried for its walk and give-up shape only.

#[path = "ape_helpers.rs"]
mod helpers;
use super::world::World;
pub(crate) use helpers::*;
#[path = "ape_brain.rs"]
mod brain_impl;
#[path = "ape_hurl.rs"]
mod hurl;
#[path = "ape_landing.rs"]
mod landing;
#[path = "ape_perch.rs"]
mod perch;
#[path = "ape_smash.rs"]
mod smash;

/// Extracted Ape sub-states (`:17219-17223`): smash wind-up, strike, hurl
/// aim, hurl hold, mount, chest beat and landing.
pub const SUB_SMASH: u8 = 1;
pub const SUB_STRIKE: u8 = 2;
pub const SUB_HURL_AIM: u8 = 3;
pub const SUB_HURL_HOLD: u8 = 4;
pub const SUB_MOUNT: u8 = 5;
pub const SUB_BEAT: u8 = 6;
pub const SUB_LAND: u8 = 7;

/// Extracted `P = 0.45` (`:17226`): the smash wind-up.
pub const SMASH_TIME: f32 = 0.45;
/// Extracted `I = 0.6` (`:17227`): the fraction of the wind-up at which the
/// strike lands.
pub const SMASH_STRIKE_AT: f32 = 0.6;
/// Extracted `H = 46` (`:17228`): the strike's base damage.
pub const SMASH_DAMAGE: f32 = 46.0;
/// Extracted `C = 1.2` (`:17229`): the strike's trample-sound scale.
pub const SMASH_TRAMPLE: f32 = 1.2;
/// Extracted `F = 0.75` (`:17230`): the wind-up walk speed factor.
pub const SMASH_SPEED: f32 = 0.75;
/// Extracted `G = 1.2` (`:17231`): the strike's reach factor.
pub const SMASH_REACH: f32 = 1.2;
/// Extracted `B = 0.55` (`:17232`): the hurl hold.
pub const HURL_TIME: f32 = 0.55;
/// Extracted `z = 1.2` (`:17234`): the chest beat.
pub const BEAT_TIME: f32 = 1.2;
/// Extracted `Y = 140` (`:17235`): the chest beat's morale radius.
pub const BEAT_RADIUS: f32 = 140.0;
/// Extracted `W = 1.25` (`:17236`): the rage speed multiplier.
pub const RAGE_SPEED: f32 = 1.25;
/// Extracted `L = 120` (`:17224`): the perch leap's launch speed.
pub const LEAP_UP: f32 = 120.0;
/// Extracted `N = 60` (`:17225`): the landing slam's base damage.
pub const SLAM_DAMAGE: f32 = 60.0;
/// Extracted `V = 26`, `Z = 3` (`:17661-17662`): the slam's blast ring.
pub const SLAM_BLAST: f32 = 26.0;
pub const SLAM_BLAST_KIND: u8 = 3;
/// Extracted `r.h` push and stun factors (`:17348`): `190 * f`, `0.6 * f`.
pub const SLAM_PUSH: f32 = 190.0;
pub const SLAM_STUN: f32 = 0.6;
/// Extracted trample magnitude `(72 / 46) * v` (`:17355`).
pub const SLAM_TRAMPLE: f32 = 72.0 / 46.0;

/// Extracted per-Ape state: `rage[i]`, `aimY[i]` (the next chest beat),
/// `nextThrow[i]`, `lastVictim[i]` with `aimX[i]` (its generation) and
/// `perchGen[i]`.
#[derive(Clone, Copy, Debug)]
pub struct Ape {
    pub rage: f32,
    pub aim_y: f32,
    pub next_throw: f32,
    pub victim: i32,
    pub aim_gen: u32,
    pub perch_gen: u32,
}

impl Default for Ape {
    fn default() -> Self {
        Self {
            rage: 0.0,
            aim_y: 0.0,
            next_throw: 0.0,
            victim: -1,
            aim_gen: 0,
            perch_gen: 0,
        }
    }
}

/// Extracted `init` (`:17310-17312`): one cooldown draw.
pub fn init(w: &mut World, i: usize) {
    if is_ape(w, i) {
        w.units[i].cooldown = 0.7 * w.rng.next_f32();
    }
}

/// Extracted `onDamaged(t,i,e,n)` (`:17313-17315`): a blow of 5 or more enrages.
/// `damage::apply_cause_with` calls it with the shield-scaled amount `n * m`.
pub fn on_damaged(w: &mut World, i: usize, amount: f32) {
    if is_ape(w, i) && amount >= 5.0 {
        rage(w, i);
    }
}

/// Extracted `onLanded` (`:17316-17372`): a landing out of the perch leap slams
/// the ground. `toss::integrate` is the landing, so `step` calls this once it
/// reports an impact.
pub fn on_landed(w: &mut World, i: usize) {
    if is_ape(w, i) && w.units[i].sub_state == SUB_LAND {
        landing::run(w, i);
    }
}

/// The Ape's whole brain (`:17373-17656`), dispatched at the bundle's brain
/// point. It owns state, movement, smash, hurl and perch, so nothing after the
/// dispatch runs for an Ape.
pub fn brain(w: &mut World, i: usize, target: Option<usize>, dt: f32) {
    brain_impl::run(w, i, target, dt);
}

#[cfg(test)]
#[path = "ape_landing_tests.rs"]
mod landing_tests;
#[cfg(test)]
#[path = "ape_tests.rs"]
mod tests;
