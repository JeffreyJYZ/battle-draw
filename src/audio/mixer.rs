//! The fixed voice pool and the master/compressor stage.

use super::gates::Gates;
use super::master::Compressor;
use super::synth::{CLIPS, SPECS, lcg, synth};
use super::{MASTER_GAIN, SAMPLE_RATE, Sfx, VOICE_PEAK, VOICES};

#[derive(Clone, Copy, Default)]
struct Voice {
    clip: u8,
    /// Fractional read position: `jitter` resamples, as `playbackRate` does (`:8530`).
    pos: f32,
    /// Read increment: `1 + (2r - 1) * jitter`.
    step: f32,
    gain: f32,
    priority: u8,
    started: f32,
    /// When the clip runs out, so the voice frees exactly as `onended` does (`:8546`).
    ends: f32,
    live: bool,
}

/// Mono mixer with every buffer allocated up front: `play` only writes the fixed voice
/// array, `mix_into` only reads it. The pre-master mix is soft-limited, so a burst cannot
/// clip however many events arrive, and `render` adds the reference's master gain and
/// compressor on top.
pub struct Mixer {
    clips: [Box<[f32]>; CLIPS],
    voices: [Voice; VOICES],
    gates: Gates,
    muted: bool,
    master: f32,
    clock: f32,
    state: u32,
    comp: Compressor,
    played: u64,
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

impl Mixer {
    /// Synthesise every clip. This and the fixed arrays are the only allocation the
    /// module ever performs.
    pub fn new() -> Self {
        Self {
            clips: std::array::from_fn(|i| synth(&SPECS[i], 0x5EED_0000 + i as u32)),
            voices: [Voice::default(); VOICES],
            gates: Gates::new(),
            muted: false,
            master: MASTER_GAIN,
            clock: 0.0,
            state: 0x1234_5678,
            comp: Compressor::new(),
            played: 0,
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn set_master(&mut self, gain: f32) {
        self.master = gain.clamp(0.0, 1.0);
    }

    /// Sounds handed to a voice since startup: the reference's `played` (`:8551`).
    pub fn played(&self) -> u64 {
        self.played
    }

    /// Ask for a sound at the reference's default gain and centre.
    pub fn play(&mut self, sfx: Sfx) {
        self.play_scaled(sfx, 1.0);
    }

    /// Ask for a sound with the event's own magnitude (`size` in
    /// [`super::events::Events::emit`]). Mirrors the reference's gates in its order: the
    /// per-frame start budget (`:8221`), the per-sound rate window (`:8238`) and the
    /// 20-voice cap with lowest-priority eviction (`:8515-8527`).
    pub fn play_scaled(&mut self, sfx: Sfx, size: f32) {
        let idx = sfx as usize;
        let spec = &SPECS[idx];
        let started = self.clock;
        if !self.gates.allow(idx, spec.max_window, started) {
            return;
        }
        // Extracted gain: `volume * gain * (0.85 + 0.3 * rand)`, capped (`:8535`), where
        // `gain` is the event's magnitude (`:8534`).
        let jitter = 0.85 + 0.3 * lcg(&mut self.state);
        let gain = (spec.volume * size.max(0.0) * jitter).min(VOICE_PEAK);
        // Extracted rate: `rate * (1 + (2r - 1) * jitter)` (`:8530-8531`).
        let step = 1.0 + (2.0 * lcg(&mut self.state) - 1.0) * spec.jitter;
        let priority = spec.priority;
        let slot = match self.voices.iter().position(|v| !v.live) {
            Some(i) => i,
            None => {
                let mut victim = 0;
                for i in 1..VOICES {
                    let (a, b) = (&self.voices[i], &self.voices[victim]);
                    if a.priority < b.priority
                        || (a.priority == b.priority && a.started < b.started)
                    {
                        victim = i;
                    }
                }
                // The reference refuses unless it outranks the quietest voice (`:8525`).
                if self.voices[victim].priority > priority {
                    return;
                }
                victim
            }
        };
        self.voices[slot] = Voice {
            clip: idx as u8,
            pos: 0.0,
            step,
            gain,
            priority,
            started,
            ends: started + self.clips[idx].len() as f32 / (SAMPLE_RATE as f32 * step),
            live: true,
        };
        self.played += 1;
    }

    /// Move the clock forward without rendering: what `--no-audio` needs to reopen the
    /// 0.1 s window and free finished voices. With a device, `mix_into` does both.
    pub fn advance(&mut self, dt: f32) {
        self.clock += dt.max(0.0);
        for v in self.voices.iter_mut().filter(|v| v.live) {
            if self.clock >= v.ends {
                v.live = false;
            }
        }
    }

    /// Sum live voices into `out` and soft-limit: the pre-master signal. Every sample
    /// lands inside `-1..1` even with all 20 voices at full gain, so nothing downstream
    /// can be pushed into hard clipping.
    pub fn mix_into(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        let clips = &self.clips;
        for v in self.voices.iter_mut().filter(|v| v.live) {
            let clip = &clips[v.clip as usize];
            for s in out.iter_mut() {
                if v.pos as usize >= clip.len() {
                    v.live = false;
                    break;
                }
                // Linear interpolation, as a resampled `AudioBufferSource` does.
                let i = v.pos as usize;
                let next = clip.get(i + 1).copied().unwrap_or(0.0);
                *s += (clip[i] + (next - clip[i]) * v.pos.fract()) * v.gain;
                v.pos += v.step;
            }
            if v.pos as usize >= clip.len() {
                v.live = false;
            }
        }
        for s in out.iter_mut() {
            *s /= 1.0 + s.abs(); // monotone and smooth: never reaches 1
        }
        self.clock += out.len() as f32 / SAMPLE_RATE as f32;
    }

    /// Fill a device buffer: the pre-master mix, then master gain, the reference's peak
    /// compressor (`:7905-7911`), and a final clamp the signal can never need.
    pub fn render(&mut self, out: &mut [f32]) {
        self.mix_into(out);
        if self.muted {
            out.fill(0.0);
            self.comp.reset();
            return;
        }
        for s in out.iter_mut() {
            *s = self.comp.apply(*s, self.master);
        }
    }
}

#[cfg(test)]
#[path = "mixer/test_impl.rs"]
mod test_impl;
