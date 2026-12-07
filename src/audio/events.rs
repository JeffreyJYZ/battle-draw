//! The sim's sound queue: a fixed ring buffer the world writes to and the frame drains.
//!
//! Straight port of the reference's `f` class (`c3e6031.pretty.js:11650-11677`): capacity
//! `1024`, `written` a monotonic counter, no allocation on `emit`, and a reader that skips
//! whatever fell out of the ring. The reference slot also carries `x`, `y`, `size` and
//! `who`; this port keeps `x` (it feeds panning, `:8155`), `who` (it selects the
//! brush-conditional voices, `:7499-7640`) and the battlefield width that `panAt`
//! divides by (`:8499`), and drops `y` because nothing reads it yet.

use super::catalog::Event;
use super::source::Who;
use super::synth::lcg;
use super::{Mixer, Sfx};

/// Extracted: `d = 1024` ring slots (`:11649`).
pub const CAPACITY: usize = 1024;

/// The ring's own routing stream when no seed is given: a fixed constant, so a
/// default ring replays identically.
const DEFAULT_SEED: u32 = 0x2545_F491;

/// Bounded event queue. Only the newest [`CAPACITY`] events survive a burst; older ones
/// are overwritten exactly as the reference's `written % capacity` does.
pub struct Events {
    kind: [Event; CAPACITY],
    size: [f32; CAPACITY],
    /// Source x and the battlefield width it was measured against (`:11653`, `:8499`).
    x: [f32; CAPACITY],
    width: [f32; CAPACITY],
    /// The source's unit type and kind, the reference's `who` slot (`:11656`).
    who: [Who; CAPACITY],
    /// The reference's per-event `Math.random()` (`:8160`), one draw shared by
    /// every voice of the event. Drawn from the ring's own stream, never the
    /// battle RNG, so routing stays nondeterministic without perturbing the sim.
    random: [f32; CAPACITY],
    /// The ring's private routing stream.
    rand: u32,
    /// Monotonic count of every event ever emitted, as the reference's `written`.
    written: u64,
    /// How far the mixer has consumed, as the reference's `read`.
    read: u64,
}

impl Default for Events {
    fn default() -> Self {
        Self::new()
    }
}

impl Events {
    pub fn new() -> Self {
        Self {
            kind: [Event::Shot; CAPACITY],
            size: [1.0; CAPACITY],
            x: [0.5; CAPACITY],
            width: [1.0; CAPACITY],
            who: [Who::NONE; CAPACITY],
            random: [0.0; CAPACITY],
            rand: DEFAULT_SEED,
            written: 0,
            read: 0,
        }
    }

    /// A ring whose routing draws follow `seed`. The battle seed is the natural
    /// choice, so one battle replays every draw while two battles differ,
    /// exactly as the reference's `Math.random()` differs per run. It only reads
    /// the seed: the sim's own RNG stream is untouched.
    pub fn seeded(seed: u64) -> Self {
        let mut e = Self::new();
        e.rand = (seed as u32) ^ ((seed >> 32) as u32).wrapping_mul(0x9E37_79B9);
        lcg(&mut e.rand);
        e
    }

    /// Queue one event centred, as a caller with no position (battle effects, tests).
    /// `size` is the reference's event magnitude (`0..~1.5`): it scales gain, so a
    /// heavy hit is louder than a scrape.
    pub fn emit(&mut self, sfx: Sfx, size: f32) {
        self.emit_at(sfx, size, 0.5, 1.0);
    }

    /// Queue one event at a source position: `x` on a battlefield `width` wide. The
    /// width is the reference's `sim.width` (`:8499`), captured here because the mixer
    /// has no world to ask.
    pub fn emit_at(&mut self, sfx: Sfx, size: f32, x: f32, width: f32) {
        self.emit_source(sfx, size, x, width, Who::NONE);
    }

    /// [`Self::emit_at`] with the source identity the reference carries in `who`
    /// (`:11656`): the brush and the branches read off it.
    pub fn emit_source(&mut self, sfx: Sfx, size: f32, x: f32, width: f32, who: Who) {
        self.emit_event(sfx.event(), who, size, x, width);
    }

    pub(super) fn emit_event(&mut self, event: Event, who: Who, size: f32, x: f32, width: f32) {
        let slot = (self.written % CAPACITY as u64) as usize;
        self.kind[slot] = event;
        self.size[slot] = size.clamp(0.0, VOICE_SIZE_MAX);
        self.x[slot] = x;
        self.width[slot] = width;
        self.who[slot] = who;
        // One draw per event, shared by its voices, as `L(..., Math.random(), r)`.
        self.random[slot] = lcg(&mut self.rand);
        self.written += 1;
    }

    /// Events available to drain: never more than [`CAPACITY`], because a burst keeps only
    /// its newest entries. The reference clamps its reader the same way (`:8147-8148`).
    pub fn pending(&self) -> u64 {
        (self.written - self.read).min(CAPACITY as u64)
    }

    /// Hand everything new to `mixer`. Overflow is dropped silently: the ring keeps the
    /// newest entries, which is the behaviour the reference's reader has.
    pub fn drain_into(&mut self, mixer: &mut Mixer) {
        if self.written - self.read > CAPACITY as u64 {
            self.read = self.written - CAPACITY as u64;
        }
        while self.read < self.written {
            let slot = (self.read % CAPACITY as u64) as usize;
            mixer.play_event_from(
                self.kind[slot],
                self.who[slot],
                self.size[slot],
                self.x[slot],
                self.width[slot],
                self.random[slot],
            );
            self.read += 1;
        }
    }

    /// Forget everything queued, e.g. when a battle ends and a new one starts.
    pub fn clear(&mut self) {
        self.read = self.written;
    }

    /// Every event ever written: a second reader keeps its own cursor on this and never
    /// disturbs the mixer's [`pending`](Self::pending)/[`drain_into`](Self::drain_into).
    pub fn written(&self) -> u64 {
        self.written
    }

    /// How many of the newest [`CAPACITY`] events a reader at `cursor` has not seen. A burst
    /// that overflowed the ring reports only what is still there, as a reader would.
    pub fn unseen(&self, cursor: u64) -> u64 {
        self.written.saturating_sub(cursor).min(CAPACITY as u64)
    }

    /// The source position stored for sequence `seq`, while the ring still holds it.
    #[cfg(test)]
    pub(super) fn position(&self, seq: u64) -> Option<(f32, f32)> {
        let slot = self.slot(seq)?;
        Some((self.x[slot], self.width[slot]))
    }

    /// The routing draw stored for sequence `seq`, while the ring still holds it.
    #[cfg(test)]
    pub(crate) fn random(&self, seq: u64) -> Option<f32> {
        Some(self.random[self.slot(seq)?])
    }

    /// The reference event stored for `seq`, by its name, while the ring still
    /// holds it: lets a sim test say which event its emitter queued.
    #[cfg(test)]
    pub(crate) fn kind_name(&self, seq: u64) -> Option<String> {
        Some(format!("{:?}", self.kind[self.slot(seq)?]))
    }

    #[cfg(test)]
    fn slot(&self, seq: u64) -> Option<usize> {
        if seq >= self.written || self.written - seq > CAPACITY as u64 {
            return None;
        }
        Some((seq % CAPACITY as u64) as usize)
    }

    /// The loudest event written since `cursor`, `0` when none. Flash and shake read this
    /// so a light hit and a killing blow are told apart without re-deriving damage.
    pub fn peak_size_since(&self, cursor: u64) -> f32 {
        let missing = self.written.saturating_sub(cursor);
        let from = self.written.saturating_sub(missing.min(CAPACITY as u64));
        let mut peak = 0.0f32;
        let mut seq = from;
        while seq < self.written {
            let slot = (seq % CAPACITY as u64) as usize;
            peak = peak.max(self.size[slot]);
            seq += 1;
        }
        peak
    }
}

/// Extracted: `Math.min(1.5, ...)` on a voice's gain (`c3e6031.pretty.js:8535`), which is
/// also the ceiling an event's `size` may push it to.
const VOICE_SIZE_MAX: f32 = 1.5;
