//! The sim's sound queue: a fixed ring buffer the world writes to and the frame drains.
//!
//! Straight port of the reference's `f` class (`c3e6031.pretty.js:11650-11677`): capacity
//! `1024`, `written` a monotonic counter, no allocation on `emit`, and a reader that skips
//! whatever fell out of the ring. That is what makes 5000 hits in one tick a write to a
//! bounded array instead of 5000 voices.

use super::{Mixer, Sfx};

/// Extracted: `d = 1024` ring slots (`:11649`).
pub const CAPACITY: usize = 1024;

/// Bounded event queue. Only the newest [`CAPACITY`] events survive a burst; older ones
/// are overwritten exactly as the reference's `written % capacity` does.
pub struct Events {
    kind: [u8; CAPACITY],
    size: [f32; CAPACITY],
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
            kind: [0; CAPACITY],
            size: [1.0; CAPACITY],
            written: 0,
            read: 0,
        }
    }

    /// Queue one event. `size` is the reference's event magnitude (`0..~1.5`): it scales
    /// gain, so a heavy hit is louder than a scrape.
    pub fn emit(&mut self, sfx: Sfx, size: f32) {
        let slot = (self.written % CAPACITY as u64) as usize;
        self.kind[slot] = sfx as u8;
        self.size[slot] = size.clamp(0.0, VOICE_SIZE_MAX);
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
            let sfx = SFX[self.kind[slot] as usize];
            mixer.play_scaled(sfx, self.size[slot]);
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

/// Index by discriminant; order must match [`Sfx`].
const SFX: [Sfx; 7] = [
    Sfx::MeleeHit,
    Sfx::Death,
    Sfx::Launch,
    Sfx::Impact,
    Sfx::Spawn,
    Sfx::UiClick,
    Sfx::Victory,
];
