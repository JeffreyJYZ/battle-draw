//! One named voice of an event: the reference's `l(id, gain, rate, delay)`
//! (`c3e6031.pretty.js:7422-7438`).

use super::super::catalog::Event;
use super::super::names::Key;
use super::super::presets::Preset;
use super::super::voice::Voice;

/// The per-voice parameters the arm table gives each named sound (`:7452-7698`):
/// `gain` scales the preset volume (`:8535`), `rate` multiplies playback (`:8531`), and
/// `delay` offsets the start (`:8550`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Layer {
    pub(crate) preset: Preset,
    /// The reference name this layer stands for, when the arm names one. The
    /// mixer reads its gate and row (`:7205-7356`); a case routed straight to a
    /// preset has none.
    pub(crate) voice: Option<Voice>,
    /// The name the 0.1 s limiter counts this layer under ([`Key`]): its own
    /// reference name when the arm names one, never just the preset group.
    pub(crate) key: Key,
    /// The reference bank lists this voice with zero samples (`AUDIO.md` §2), so `play`
    /// refuses it (`:8511`).
    pub(crate) empty: bool,
    pub(crate) gain: f32,
    pub(crate) rate: f32,
    pub(crate) delay: f32,
}

impl Layer {
    /// A named voice at the arm table's defaults.
    pub(super) fn new(voice: Voice) -> Self {
        Self {
            preset: voice.preset(),
            voice: Some(voice),
            key: Key::Voice(voice),
            empty: voice.empty(),
            gain: 1.0,
            rate: 1.0,
            delay: 0.0,
        }
    }

    /// A voice with no modelled reference name: a case routed straight to its
    /// preset. The event arm that selected the sound is its limiter key.
    pub(super) fn of_event(event: Event, preset: Preset) -> Self {
        Self {
            preset,
            voice: None,
            key: Key::Event(event),
            empty: false,
            gain: 1.0,
            rate: 1.0,
            delay: 0.0,
        }
    }

    /// A voice whose route picks among reference sounds itself (`step`), so the
    /// preset family is the only name identity left.
    pub(super) fn of_preset(preset: Preset) -> Self {
        Self {
            preset,
            voice: None,
            key: Key::Preset(preset),
            empty: false,
            gain: 1.0,
            rate: 1.0,
            delay: 0.0,
        }
    }

    pub(super) fn gain(mut self, gain: f32) -> Self {
        self.gain = gain;
        self
    }

    pub(super) fn rate(mut self, rate: f32) -> Self {
        self.rate = rate;
        self
    }

    pub(super) fn delay(mut self, delay: f32) -> Self {
        self.delay = delay;
        self
    }
}

/// Extracted `R(n)` (`:7416-7418`): the size-dependent playback rate many arms pass.
pub(super) fn size_rate(size: f32) -> f32 {
    (1.0 / size.max(0.2).sqrt()).clamp(0.6, 1.25)
}
