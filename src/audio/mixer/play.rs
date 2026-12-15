//! Starting voices: the public `play` entry points and the reference's event path.
//!
//! Split from the pool itself so both files stay under the repo's per-file cap.

use super::super::catalog::Event;
use super::super::names::GATES;
use super::super::route::Layer;
use super::super::source::Who;
use super::super::synth::lcg;
use super::super::voice::Voice as Name;
use super::super::{Sfx, VOICE_PEAK};
use super::pan::gains;
use super::pan_at;
use super::{Mixer, VARIANTS, VOICES, Voice, attenuation, thins};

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

    /// One reference event from `who`, with the ring's stored `random` draw, as a
    /// frame of its own. The ring drains many events in one frame instead
    /// (`begin_frame` / `queue_event_from` / `finish_frame`).
    pub(crate) fn play_event_from(
        &mut self,
        event: Event,
        who: Who,
        size: f32,
        x: f32,
        width: f32,
        random: f32,
    ) {
        self.begin_frame();
        self.queue_event_from(event, who, size, x, width, random);
        self.finish_frame();
    }

    /// One settled voice through the gates and the cap. `size` is already folded
    /// into the arm's [`Layer::gain`] (`c3e6031.pretty.js:7422-7438`), so it is
    /// not read again here. `r` is the frame's demand factor, read before this
    /// frame counted its own demand (`:8150`).
    pub(super) fn start_voice(&mut self, layer: Layer, _size: f32, x: f32, width: f32, r: f32) {
        let idx = layer.preset as usize;
        let spec = self.row(layer);
        let gate = layer.voice.and_then(Name::gate);
        let burst = gate.is_some_and(|g| GATES[g as usize].burst);
        let exempt = gate.is_some_and(|g| {
            let g = &GATES[g as usize];
            g.always || g.burst
        });
        let now = self.clock;
        // The 8-per-frame cap, exempt for `always` and `burst` (`:8221-8224`).
        if !self.gates.frame_open(now, exempt) {
            return;
        }
        // The per-second budget (`:8227-8237`); no flag exempts it.
        if let Some(per_second) = gate.and_then(|g| GATES[g as usize].per_second) {
            let draw = lcg(&mut self.state);
            if !self
                .gates
                .per_second_allows(gate.expect("a budgeted gate"), per_second, draw)
            {
                return;
            }
        }
        let key = layer.key;
        let recent = self.gates.recent(key, now);
        // Recent-start thinning (`:8238-8239`).
        if thins(recent, r, lcg(&mut self.state), burst) {
            return;
        }
        // The per-sound window, `max * (2 - r)` starts per 0.1 s (`:8240`, `:7704-7722`).
        if !self
            .gates
            .allow(key, spec.max_window as f32 * (2.0 - r), now)
        {
            return;
        }
        self.gates.note_frame(now);
        // Extracted variation (`:8529-8535`): a take, a rate jitter, a gain jitter.
        let take = (lcg(&mut self.state) * VARIANTS as f32) as usize % VARIANTS;
        let step = layer.rate * (1.0 + (2.0 * lcg(&mut self.state) - 1.0) * spec.jitter);
        let jitter = 0.85 + 0.3 * lcg(&mut self.state);
        // Extracted recent-start attenuation `n` (`:8242`): `1 / sqrt(1 + 0.35 l)`.
        let near = attenuation(recent);
        // The bundle's product is `volume * t.gain * n * jitter` (`:8533-8536`).
        // `size` lives inside `t.gain` (`:7422-7438`); a second factor here would
        // shift the level -9.1 dB at 0.35 and +9.5 dB at 3.
        let gain = (spec.volume * layer.gain * jitter * near).min(VOICE_PEAK);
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
                // `stop()` fades the stolen source instead of cutting it (`:8558-8560`).
                self.release(self.voices[victim]);
                victim
            }
        };
        let rate = super::super::SAMPLE_RATE as f32;
        self.voices[slot] = Voice {
            clip,
            pos: 0.0,
            step,
            gain,
            left,
            right,
            priority,
            started: now,
            // `d.start(currentTime + t.delay)` (`:8550`): the slot is held now, silent
            // until the delay has elapsed.
            wait: layer.delay * rate,
            ends: now + layer.delay + self.clips[clip as usize].len() as f32 / (rate * step),
            live: true,
        };
        #[cfg(test)]
        if self.recording {
            self.started_log
                .push(crate::audio::mixer::test_impl::StartedVoice {
                    voice: layer.voice,
                    preset: layer.preset,
                    pan: pan_at(x, width),
                });
        }
        self.played += 1;
    }
}

#[cfg(test)]
#[path = "play_tests.rs"]
mod play_tests;
