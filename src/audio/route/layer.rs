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

#[cfg(test)]
mod tests {
    use super::super::super::catalog::Event;
    use super::super::super::mixer::Mixer;
    use super::super::super::names::{GATES, Id};
    use super::super::super::presets::{PRESETS, Preset};
    use super::super::super::source::{Brush, Who};
    use super::*;

    /// One routed event's live priority and started gain, from the mixer's own
    /// seeded stream so a gated name's first draw is reproducible.
    fn level(event: Event, who: Who, size: f32, random: f32) -> (u8, f32) {
        let mut m = Mixer::new();
        m.set_state(0);
        m.set_recording(true);
        m.play_event_from(event, who, size, random, 1.0, 0.0);
        (m.live_priorities()[0], m.last_voice().unwrap().0)
    }

    /// `gator-hiss` is a broadband hiss, not the 680 ms falling Roar growl
    /// (`:7277`, `:7517`). Its gate row and `perSecond .3` stay exact.
    #[test]
    fn gator_hiss_is_a_hiss_with_its_own_row() {
        let layer = Layer::new(Voice::GatorHiss);
        assert_eq!(layer.preset, Preset::Hiss);
        assert_ne!(layer.preset, Preset::Roar, "the old growl mapping is back");
        assert_eq!(layer.gain, 1.0);
        assert_eq!(layer.rate, 1.0);
        let row = GATES[Id::GatorHiss as usize].row;
        assert_eq!(row.volume, 0.15);
        assert_eq!(row.priority, 6);
        let spec = &PRESETS[Preset::Hiss as usize];
        assert_eq!(spec.volume, 0.15);
        assert_eq!(spec.priority, 6);
        assert!(spec.noise >= 0.85, "hiss noise {}", spec.noise);
        assert!(spec.hz0 >= 2000.0, "hiss register {} Hz", spec.hz0);
        assert_eq!(spec.sustain, 0.0, "a hiss has no vocal hold");

        let who = Who::new(Brush::Alligator);
        let route = Event::Charge.route(who, 1.0, 0.0, 0.0);
        assert_eq!(route.voices()[0].preset, Preset::Hiss);
        let (priority, gain) = level(Event::Charge, who, 1.0, 0.0);
        assert_eq!(priority, 6);
        assert!(
            (0.15 * 0.85..=0.15 * 1.15).contains(&gain),
            "gator-hiss gain {gain}"
        );
    }

    /// `scream` gets the bundle's `.12/6` row instead of the `.055/3` grunt,
    /// a +6.8 dB lift, and a high short cry instead of a 158 ms grunt (`:7237`).
    #[test]
    fn scream_has_its_own_level_priority_and_family() {
        let layer = Layer::new(Voice::Scream);
        assert_eq!(layer.preset, Preset::Scream);
        assert_ne!(layer.preset, Preset::Voice, "the old grunt mapping is back");
        assert_eq!(layer.gain, 1.0);
        assert_eq!(layer.rate, 1.0);
        let spec = &PRESETS[Preset::Scream as usize];
        assert_eq!(spec.volume, 0.12);
        assert_eq!(spec.priority, 6);
        assert_eq!(spec.jitter, 0.08);
        let grunt = &PRESETS[Preset::Voice as usize];
        let db = 20.0 * (spec.volume / grunt.volume).log10();
        assert!((db - 6.8).abs() < 0.2, "scream level {db} dB over grunt");
        assert!(spec.hz0 >= 700.0 && spec.hz1 < spec.hz0);
        assert!(spec.attack + spec.sustain + spec.decay >= 0.35);

        let who = Who::new(Brush::Soldier);
        let route = Event::Ignite.route(who, 1.0, 0.1, 0.0);
        assert_eq!(route.voices().len(), 1, "ignite is empty upstream");
        assert_eq!(route.voices()[0].voice, Some(Voice::Scream));
        assert_eq!(route.voices()[0].preset, Preset::Scream);
        let (priority, gain) = level(Event::Ignite, who, 1.0, 0.1);
        assert_eq!(priority, 6);
        assert!(
            (0.12 * 0.85..=0.12 * 1.15).contains(&gain),
            "scream gain {gain}"
        );
    }

    /// `lightning` and `lightning-water` are electric, not the spell chime the
    /// bundle's `from: "lightning"` alias rules out (`:7238-7243`). The burst's
    /// gain, rate, delay stream and its own row stay intact.
    #[test]
    fn lightning_is_electric_and_the_water_burst_keeps_its_arm() {
        let layer = Layer::new(Voice::LightningWater);
        assert_eq!(layer.preset, Preset::Electric);
        assert_ne!(layer.preset, Preset::Spell, "the old chime mapping is back");
        let gated = &GATES[Id::LightningWater as usize];
        assert_eq!(gated.row.volume, 0.2);
        assert_eq!(gated.row.priority, 7);
        assert!(gated.burst);
        let spec = &PRESETS[Preset::Electric as usize];
        assert!(spec.noise >= 0.8, "electric noise {}", spec.noise);
        assert!(spec.attack <= 0.005, "electric attack {}", spec.attack);

        let direct = Event::Lightning.route(Who::NONE, 1.0, 0.0, 0.0);
        assert_eq!(direct.preset(), Preset::Electric);
        assert_ne!(direct.preset(), Preset::Spell);
        let shock = Event::WaterShock.route(Who::NONE, 1.0, 0.37, 0.0);
        assert!(shock.voices().iter().all(|v| v.preset == Preset::Electric));
        assert!(shock.voices().iter().all(|v| (0.6..1.0).contains(&v.gain)));
        assert!(shock.voices().iter().all(|v| (0.85..1.2).contains(&v.rate)));
    }
}
