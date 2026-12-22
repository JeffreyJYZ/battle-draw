//! The rendering half of the mixer: summing the voice pool into interleaved stereo,
//! then running the master bus.

use super::super::SAMPLE_RATE;
use super::Mixer;
use super::fades::RELEASE_TAU;

impl Mixer {
    /// Sum live voices into interleaved stereo `out`: the pre-master signal. The
    /// bundle adds voices plainly (`c3e6031.pretty.js:8538`, `:7921`) and has no
    /// pre-master shaper. Extreme sums are bounded only by the master compressor
    /// and its final clamp in `master.rs`, never by a curve inserted here.
    pub fn mix_into(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        let frames = out.len() / 2;
        let clips = &self.clips;
        for v in self.voices.iter_mut().filter(|v| v.live) {
            let clip = &clips[v.clip as usize];
            for f in 0..frames {
                // A delayed layer holds its slot but is silent until its start time.
                if v.wait > 0.0 {
                    v.wait -= 1.0;
                    continue;
                }
                if v.pos as usize >= clip.len() {
                    v.live = false;
                    break;
                }
                // Linear interpolation, as a resampled `AudioBufferSource` does.
                let i = v.pos as usize;
                let next = clip.get(i + 1).copied().unwrap_or(0.0);
                let s = (clip[i] + (next - clip[i]) * v.pos.fract()) * v.gain;
                out[f * 2] += s * v.left;
                out[f * 2 + 1] += s * v.right;
                v.pos += v.step;
            }
            if v.pos as usize >= clip.len() {
                v.live = false;
            }
        }
        // A stolen source keeps rendering its tail: the bundle's 0.015 s
        // `setTargetAtTime(0, ...)` decay, ending in exact silence at 0.08 s
        // when the source stops (`c3e6031.pretty.js:8558-8560`).
        let dt = 1.0 / SAMPLE_RATE as f32;
        let decay = (-dt / RELEASE_TAU).exp();
        let mut i = 0;
        while i < self.release_len {
            let mut rel = self.releases[i];
            let clip = &clips[rel.voice.clip as usize];
            let mut fade = 1.0f32;
            let mut done = false;
            for f in 0..frames {
                rel.tail -= dt;
                if rel.tail <= 0.0 {
                    done = true;
                    break;
                }
                if rel.voice.wait > 0.0 {
                    rel.voice.wait -= 1.0;
                    fade *= decay;
                    continue;
                }
                if rel.voice.pos as usize >= clip.len() {
                    done = true;
                    break;
                }
                let j = rel.voice.pos as usize;
                let next = clip.get(j + 1).copied().unwrap_or(0.0);
                let s =
                    (clip[j] + (next - clip[j]) * rel.voice.pos.fract()) * rel.voice.gain * fade;
                out[f * 2] += s * rel.voice.left;
                out[f * 2 + 1] += s * rel.voice.right;
                rel.voice.pos += rel.voice.step;
                fade *= decay;
            }
            if done {
                self.releases[i] = self.releases[self.release_len - 1];
                self.release_len -= 1;
            } else {
                self.releases[i] = rel;
                i += 1;
            }
        }
        self.mix_beds(out, frames);
        self.mix_ambience(out, frames);
        self.clock += frames as f32 / SAMPLE_RATE as f32;
    }

    /// Fill a device buffer: the pre-master mix, then the sfx lowpass, ramped master
    /// gain and the reference's peak compressor (`:7905-7919`), then a final clamp.
    /// Mute and unmute ramp the gain over 0.05 s (`:7990-7993`); once the ramp
    /// reaches exact zero the bus is reset and the output is exactly 0.0.
    pub fn render(&mut self, out: &mut [f32]) {
        self.mix_into(out);
        for frame in out.as_chunks_mut::<2>().0 {
            let gain = self.ramp.step();
            if gain == 0.0 {
                if !self.silent_reset {
                    self.bus.reset();
                    self.silent_reset = true;
                }
                frame[0] = 0.0;
                frame[1] = 0.0;
            } else {
                self.silent_reset = false;
                let (l, r) = self.bus.process(frame[0], frame[1], gain);
                frame[0] = l;
                frame[1] = r;
            }
        }
    }
}

#[cfg(test)]
#[path = "mix_tests.rs"]
mod mix_tests;
