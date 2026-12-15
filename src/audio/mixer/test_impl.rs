//! Test-only accessors for [`super::Mixer`]. A child module sees its parent's private
//! fields, so these live here instead of padding the mixer itself.

use super::super::VOICES;
use super::super::presets::{PRESETS, Preset};
use super::super::synth::VARIANTS;
use super::super::voice::Voice as NamedVoice;
use super::{Mixer, Voice};

/// One voice the mixer actually started, recorded for tests.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StartedVoice {
    pub(crate) voice: Option<NamedVoice>,
    pub(crate) preset: Preset,
    pub(crate) pan: f32,
}

/// One live voice as a test can see it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct VoiceView {
    /// Frames left before the layer's delay ends.
    pub(crate) wait: f32,
    pub(crate) pos: f32,
}

impl Mixer {
    /// Take `take` of `preset` as synthesised at startup.
    pub(crate) fn clip(&self, preset: Preset, take: usize) -> &[f32] {
        &self.clips[preset as usize * VARIANTS + take]
    }

    pub(crate) fn live_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.live).count()
    }

    /// Entries currently in the stolen-voice release pool.
    pub(crate) fn release_len(&self) -> usize {
        self.release_len
    }

    /// Drive the same release push a steal uses, to test the bound directly.
    pub(super) fn push_release_for_test(&mut self, voice: Voice) {
        self.release(voice);
    }

    /// Zero every playing voice so a render isolates the stolen voice's tail.
    pub(crate) fn silence_pool(&mut self) {
        for v in &mut self.voices {
            v.gain = 0.0;
        }
    }

    pub(crate) fn started_voices(&self) -> &[StartedVoice] {
        &self.started_log
    }

    pub(crate) fn set_recording(&mut self, on: bool) {
        if on {
            self.started_log.clear();
        }
        self.recording = on;
    }

    /// Reach the mixer's own seeded stream from a test, so a budgeted gate's draw
    /// is reproducible instead of whatever the pool happens to hold.
    pub(crate) fn set_state(&mut self, state: u32) {
        self.state = state;
    }

    /// Gain and stereo gains of the most recently started live voice.
    pub(crate) fn last_voice(&self) -> Option<(f32, f32, f32)> {
        self.voices
            .iter()
            .filter(|v| v.live)
            .max_by(|a, b| a.started.total_cmp(&b.started))
            .map(|v| (v.gain, v.left, v.right))
    }

    /// Priorities of the live voices in slot order: with no eviction that is the
    /// order the frame's starts were accepted, so a test can pin rank order.
    pub(crate) fn live_priorities(&self) -> Vec<u8> {
        self.voices
            .iter()
            .filter(|v| v.live)
            .map(|v| v.priority)
            .collect()
    }

    /// Every live voice in slot order: with no eviction that is the order the
    /// layers of one event started.
    pub(crate) fn live_views(&self) -> Vec<VoiceView> {
        self.voices
            .iter()
            .filter(|v| v.live)
            .map(|v| VoiceView {
                wait: v.wait,
                pos: v.pos,
            })
            .collect()
    }

    /// Fill the pool without the gates, so eviction policy is tested on its own.
    pub(crate) fn fill_for_test(&mut self) {
        self.fill_for_test_at(PRESETS[Preset::Thud as usize].priority);
    }

    /// [`Self::fill_for_test`] with every slot at `priority`, so a refusal can be
    /// tested against a pool nothing new outranks.
    pub(crate) fn fill_for_test_at(&mut self, priority: u8) {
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
                priority,
                started,
                wait: 0.0,
                ends: started + 1.0,
                live: true,
            };
        }
    }
}
