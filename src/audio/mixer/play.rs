//! Starting voices: the public `play` entry points and the reference's event path.
//!
//! Split from the pool itself so both files stay under the repo's per-file cap.

use super::super::catalog::Event;
use super::super::presets::Preset;
use super::super::source::Who;
use super::super::synth::lcg;
use super::super::{Sfx, VOICE_PEAK};
use super::pan::gains;
use super::pan_at;
use super::{Mixer, SPECS, VARIANTS, VOICES, Voice, attenuation};

impl Mixer {
    /// Ask for a sound at the reference's default gain and centre.
    pub fn play(&mut self, sfx: Sfx) {
        self.play_scaled(sfx, 1.0);
    }

    /// Ask for a sound with the event's own magnitude (`size` in
    /// [`super::super::events::Events::emit`]), panned to the battlefield centre.
    pub fn play_scaled(&mut self, sfx: Sfx, size: f32) {
        // A direct caller has no ring slot, so the event's random draw comes
        // from the mixer's own seeded stream.
        let random = lcg(&mut self.state);
        self.play_event_from(sfx.event(), Who::NONE, size, 0.5, 1.0, random);
    }

    /// One reference event at `x` on a battlefield `width` wide, with no source
    /// identity. Test-only: the ring always goes through
    /// [`Self::play_event_from`].
    #[cfg(test)]
    pub(crate) fn play_event(&mut self, event: Event, size: f32, x: f32, width: f32) {
        let random = lcg(&mut self.state);
        self.play_event_from(event, Who::NONE, size, x, width, random);
    }

    /// One reference event from `who`, with the ring's stored `random` draw.
    /// Mirrors the reference's order: the brush switch (`:7452-7698`), demand
    /// thinning (`:8238-8239`), the per-sound rate window scaled by demand
    /// (`:8240`), then the 20-voice cap with lowest-priority eviction
    /// (`:8515-8527`) for every voice the arm named.
    pub(crate) fn play_event_from(
        &mut self,
        event: Event,
        who: Who,
        size: f32,
        x: f32,
        width: f32,
        random: f32,
    ) {
        // Extracted demand `r` (`:8150`): `clamp((demand - 8) / 22)`. The
        // reference smooths the count of voices requested per frame; the live
        // pool is that same count after the gates, which is what there is to
        // measure here. One value per event, shared by all its voices.
        let r = ((self.live() as f32 - 8.0) / 22.0).clamp(0.0, 1.0);
        let route = event.route(who, size, random, r);
        for &preset in route.voices() {
            self.start_voice(preset, size, x, width, r);
        }
    }

    /// One named voice of an event through the gates, the window and the cap.
    fn start_voice(&mut self, preset: Preset, size: f32, x: f32, width: f32, r: f32) {
        let idx = preset as usize;
        let now = self.clock;
        let recent = self.gates.recent(idx, now);
        // Extracted thinning (`:8238-8239`): a recently-started sound is randomly
        // dropped, the chance rising with `l` and demand.
        if recent > 0 && lcg(&mut self.state) * (1.0 + 0.6 * recent as f32 * r) >= 1.0 {
            return;
        }
        let spec = &SPECS[idx];
        if !self
            .gates
            .allow(idx, spec.max_window as f32 * (2.0 - r), now)
        {
            return;
        }
        // Extracted variation (`:8529-8535`): a take, a rate jitter, a gain jitter.
        let take = (lcg(&mut self.state) * VARIANTS as f32) as usize % VARIANTS;
        let step = 1.0 + (2.0 * lcg(&mut self.state) - 1.0) * spec.jitter;
        let jitter = 0.85 + 0.3 * lcg(&mut self.state);
        // Extracted recent-start attenuation `n` (`:8242`): `1 / sqrt(1 + 0.35 l)`.
        let near = attenuation(recent);
        let gain = (spec.volume * size.max(0.0) * jitter * near).min(VOICE_PEAK);
        let (left, right) = gains(pan_at(x, width));
        let priority = spec.priority;
        let clip = (idx * VARIANTS + take) as u16;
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
            clip,
            pos: 0.0,
            step,
            gain,
            left,
            right,
            priority,
            started: now,
            ends: now
                + self.clips[clip as usize].len() as f32
                    / (super::super::SAMPLE_RATE as f32 * step),
            live: true,
        };
        self.played += 1;
    }

    fn live(&self) -> usize {
        self.voices.iter().filter(|v| v.live).count()
    }
}
