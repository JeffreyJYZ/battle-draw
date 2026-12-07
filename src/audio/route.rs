//! Brush-conditional routing: the reference's sound switch, one arm per event.
//!
//! `L(kind, who, size, random, demand)` (`c3e6031.pretty.js:7419-7451`) resolves
//! `who` through `risenFrom`, then switches (`:7452-7698`). This port keeps the
//! event identity and collapses each arm's named voices into one [`Preset`], so
//! [`Route`] carries both the selected preset and whether the arm is audible:
//! a branch whose every named voice has an empty bank is silent (`:8511`).
//! The per-voice gain, rate and delay are not carried; one voice plays.

use super::catalog::Event;
use super::presets::Preset;
use super::source::Who;
use super::voice::Voice;

mod arms;

/// What one event resolves to: the representative preset and whether any of the
/// arm's named voices has samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Route {
    pub(crate) preset: Preset,
    pub(crate) audible: bool,
}

impl Route {
    fn plays(preset: Preset) -> Self {
        Self {
            preset,
            audible: true,
        }
    }

    fn silent(preset: Preset) -> Self {
        Self {
            preset,
            audible: false,
        }
    }
}

/// The first named voice with samples, else the first voice's preset silenced.
/// An unknown source waives the bank gate: with no brush there is no reference
/// branch to hold it to, and legacy callers must stay audible.
fn pick(voices: &[Voice], who: Who) -> Route {
    for v in voices {
        if !v.empty() || !who.known() {
            return Route::plays(v.preset());
        }
    }
    Route::silent(voices[0].preset())
}

impl Event {
    /// The preset this event plays for `who`, and whether it is audible at all.
    /// `size` is the event magnitude the reference passes as `n`.
    pub(crate) fn route(self, who: Who, size: f32) -> Route {
        use Event::*;
        match self {
            // Outside the brush-conditional set: one voice group each.
            Shot => Route::plays(Preset::Shot),
            BulletHit | Ricochet => Route::plays(Preset::Hit),
            Bow | BowDraw | ArrowHit | Throw | HatOff | Bounce => Route::plays(Preset::Arrow),
            WaterShock | Lightning | Spell | Raise | Teleport => Route::plays(Preset::Spell),
            Steam | IceCrack | IceBreak | Splash => Route::plays(Preset::Splash),
            Explosion => Route::plays(Preset::Blast),
            MineArm => Route::plays(Preset::Mine),
            Tongue => Route::plays(Preset::Bite),
            ChestBeat | Roar | Descend => Route::plays(Preset::Roar),
            TreeUproot | Flop | Land => Route::plays(Preset::Thud),
            Slip => Route::plays(Preset::Voice),
            Split => Route::plays(Preset::Slime),
            Place => Route::plays(Preset::Place),
            Ui => Route::plays(Preset::Ui),
            Win => Route::plays(Preset::Win),
            // Every named voice is empty upstream (`AUDIO.md` §2).
            Block => Route::silent(Preset::Hit),
            Curse => Route::silent(Preset::Spell),
            TreeFall => Route::silent(Preset::Heavy),
            Flap => Route::silent(Preset::Roar),
            // The nine brush-conditional arms, in `arms`.
            Step => arms::step(who),
            Cough => arms::cough(who),
            Hop => arms::hop(who),
            Hurt => arms::hurt(who),
            Charge => arms::charge(who, size),
            Flame => arms::flame(who),
            Ignite => arms::ignite(who),
            Strike => arms::strike(who),
            Trample => arms::trample(who),
            Death => arms::death(who),
        }
    }
}
