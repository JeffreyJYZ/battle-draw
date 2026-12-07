//! Test-only accessors for [`super::Mixer`]. A child module sees its parent's private
//! fields, so these live here instead of padding the mixer itself.

use super::super::VOICES;
use super::super::presets::{PRESETS, Preset};
use super::super::synth::VARIANTS;
use super::{Mixer, Voice};

impl Mixer {
    /// Take `take` of `preset` as synthesised at startup.
    pub(crate) fn clip(&self, preset: Preset, take: usize) -> &[f32] {
        &self.clips[preset as usize * VARIANTS + take]
    }

    pub(crate) fn live_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.live).count()
    }

    /// Gain and stereo gains of the most recently started live voice.
    pub(crate) fn last_voice(&self) -> Option<(f32, f32, f32)> {
        self.voices
            .iter()
            .filter(|v| v.live)
            .max_by(|a, b| a.started.total_cmp(&b.started))
            .map(|v| (v.gain, v.left, v.right))
    }

    /// Fill the pool without the gates, so eviction policy is tested on its own.
    pub(crate) fn fill_for_test(&mut self) {
        let spec = &PRESETS[Preset::Thud as usize];
        for slot in 0..VOICES {
            let started = self.clock - slot as f32 * 0.001;
            self.voices[slot] = Voice {
                clip: 0,
                pos: 0.0,
                step: 1.0,
                gain: spec.volume,
                left: 1.0,
                right: 1.0,
                priority: spec.priority,
                started,
                ends: started + 1.0,
                live: true,
            };
        }
    }
}
