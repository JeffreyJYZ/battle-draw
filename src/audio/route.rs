//! Brush-conditional routing: the reference's sound switch, one arm per event.
//!
//! `L(kind, who, size, random, demand)` (`c3e6031.pretty.js:7419-7451`) resolves
//! `who` through `risenFrom`, then switches (`:7452-7698`). Each arm returns a
//! list of named voices, each with its own gain, rate and delay, and the mixer
//! starts every one of them. This port keeps the event identity and collapses
//! each named voice into a [`Preset`], so [`Route`] carries the small fixed list
//! of presets the arm names, in order, plus whether any of them has samples
//! (`:8511`). The per-voice gain, rate and delay are not carried.
//!
//! `random` is the reference's fourth argument, one `Math.random()` per event
//! (`:8160`); `demand` is its fifth, the `r` of `:8150` that scales the rate
//! window and the `Hurt` gate. Both are routed through the arms that read them.

use super::catalog::Event;
use super::presets::Preset;
use super::source::Who;
use super::voice::Voice;

mod arms;
mod arms_combat;

/// The most voices one arm names in this port: a Giant strike or a trample
/// names three, a charge two. Bounded so a route stays a fixed array.
pub(crate) const MAX_LAYERS: usize = 4;

/// What one event resolves to: the named voices in the reference's order (only
/// the first `len` are live), and whether any of them has samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Route {
    voices: [Preset; MAX_LAYERS],
    len: u8,
    pub(crate) audible: bool,
}

impl Route {
    fn plays(preset: Preset) -> Self {
        Self::list(&[preset])
    }

    /// A list of live voices, in order.
    fn list(presets: &[Preset]) -> Self {
        let mut voices = [presets[0]; MAX_LAYERS];
        let len = presets.len().min(MAX_LAYERS);
        voices[..len].copy_from_slice(&presets[..len]);
        Self {
            voices,
            len: len as u8,
            audible: true,
        }
    }

    /// No audible voice, but the arm's first named preset is kept so a test can
    /// say which branch was silent.
    fn silent(preset: Preset) -> Self {
        Self {
            voices: [preset; MAX_LAYERS],
            len: 0,
            audible: false,
        }
    }

    /// The first named preset, audible or not. Tests read it to name a silent arm.
    #[cfg(test)]
    pub(crate) fn preset(self) -> Preset {
        self.voices[0]
    }

    /// The presets to start, in order; empty when the arm is silent.
    pub(crate) fn voices(&self) -> &[Preset] {
        &self.voices[..self.len as usize]
    }
}

/// A short fixed list of named voices built arm by arm: the reference's array
/// literal without an allocation.
pub(super) struct Named {
    voices: [Voice; MAX_LAYERS],
    len: usize,
}

impl Named {
    pub(super) fn new(first: Voice) -> Self {
        let mut n = Self {
            voices: [first; MAX_LAYERS],
            len: 0,
        };
        n.push(&[first]);
        n
    }

    pub(super) fn push(&mut self, more: &[Voice]) {
        for v in more {
            if self.len < MAX_LAYERS {
                self.voices[self.len] = *v;
                self.len += 1;
            }
        }
    }

    pub(super) fn route(&self, who: Who) -> Route {
        layered(&self.voices[..self.len], who)
    }
}

/// Every named voice with samples, in order: the reference starts each one and
/// skips only a voice whose bank is empty (`:8511`). An unknown source waives
/// the bank gate: with no brush there is no reference branch to hold it to, and
/// legacy callers must stay audible.
fn layered(voices: &[Voice], who: Who) -> Route {
    let mut presets = [voices[0].preset(); MAX_LAYERS];
    let mut len = 0;
    for v in voices {
        if v.empty() && who.known() {
            continue;
        }
        if len == MAX_LAYERS {
            break;
        }
        presets[len] = v.preset();
        len += 1;
    }
    if len == 0 {
        Route::silent(voices[0].preset())
    } else {
        Route::list(&presets[..len])
    }
}

impl Event {
    /// The voices this event plays for `who`, in the reference's order.
    /// `size` is the event magnitude the reference passes as `n`, `random` its
    /// `Math.random()` and `demand` the mixer's 0..1 `r`.
    pub(crate) fn route(self, who: Who, size: f32, random: f32, demand: f32) -> Route {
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
            // The brush-conditional arms.
            Step => arms::step(who),
            Cough => arms::cough(who),
            Hop => arms::hop(who),
            Hurt => arms::hurt(who, size, random, demand),
            Charge => arms::charge(who, size),
            Flame => arms::flame(who),
            Ignite => arms::ignite(who, random),
            Strike => arms_combat::strike(who, size),
            Trample => arms_combat::trample(who, size, random),
            Death => arms_combat::death(who, random),
        }
    }
}
