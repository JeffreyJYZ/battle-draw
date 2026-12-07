//! Test-only accessors for [`super::Mixer`]. A child module sees its parent's private
//! fields, so these live here instead of padding the mixer itself.

use super::super::synth::SPECS;
use super::super::{Sfx, VOICES};
use super::{Mixer, Voice};

impl Mixer {
    pub(crate) fn clip(&self, sfx: Sfx) -> &[f32] {
        &self.clips[sfx as usize]
    }

    pub(crate) fn live_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.live).count()
    }

    /// Fill the pool without the gates, so eviction policy is tested on its own.
    pub(crate) fn fill_for_test(&mut self) {
        let spec = &SPECS[Sfx::Death as usize];
        for slot in 0..VOICES {
            let started = self.clock - slot as f32 * 0.001;
            self.voices[slot] = Voice {
                clip: Sfx::Death as u8,
                pos: 0.0,
                step: 1.0,
                gain: spec.volume,
                priority: spec.priority,
                started,
                ends: started + 1.0,
                live: true,
            };
        }
    }
}
