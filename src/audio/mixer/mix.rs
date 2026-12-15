//! The rendering half of the mixer: summing the voice pool into interleaved stereo,
//! then running the master bus.

use super::super::SAMPLE_RATE;
use super::Mixer;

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
        self.mix_beds(out, frames);
        self.clock += frames as f32 / SAMPLE_RATE as f32;
    }

    /// Fill a device buffer: the pre-master mix, then the sfx lowpass, master gain and
    /// the reference's peak compressor (`:7905-7919`), then a final clamp.
    pub fn render(&mut self, out: &mut [f32]) {
        self.mix_into(out);
        if self.muted {
            out.fill(0.0);
            self.bus.reset();
            return;
        }
        for frame in out.as_chunks_mut::<2>().0 {
            let (l, r) = self.bus.process(frame[0], frame[1], self.master);
            frame[0] = l;
            frame[1] = r;
        }
    }
}

#[cfg(test)]
#[path = "mix_tests.rs"]
mod mix_tests;
