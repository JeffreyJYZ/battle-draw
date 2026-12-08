//! Blast requests the sim raises for the effects layer.
//!
//! The bundle keeps a blast ring on the sim (`t.blasts`, `c3e6031.pretty.js:11649`)
//! and its draw pass turns each entry into puffs: for a kind-3 blast under 0.4 s
//! old it pushes one `Shockwave` of radius `blast.radius * (0.3 + age/0.4)` with
//! an alpha that falls as `(1 - age/0.4)^2` (`:27863-27888`). This port records
//! the same request - position, radius, time and kind - so a renderer can draw
//! that ring without re-deriving it from the fight, and a headless run carries no
//! presentation state.
//!
//! The Giant's two attacks and a water explosion's kind-3 blast publish here;
//! the other kind-3 sources are listed in `PARITY.md`.

/// One recorded blast: the bundle's `b.x[s]`, `b.y[s]`, `b.radius[s]`,
/// `b.time[s]` and `b.kind[s]`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlastEvent {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub time: f32,
    pub kind: u8,
}

/// Requests kept before the oldest is overwritten, the port's ring choice (the
/// bundle's own ring is larger, `:11649`).
pub const CAPACITY: usize = 256;

/// A fixed ring of blast requests, written by the sim and read by effects.
#[derive(Clone)]
pub struct Blasts {
    slots: [BlastEvent; CAPACITY],
    written: u64,
}

impl Default for Blasts {
    fn default() -> Self {
        Self::new()
    }
}

impl Blasts {
    pub fn new() -> Self {
        Self {
            slots: [BlastEvent::default(); CAPACITY],
            written: 0,
        }
    }

    /// Record one blast, the bundle's `t.blasts.add(x, y, radius, time, kind)`.
    pub fn add(&mut self, x: f32, y: f32, radius: f32, time: f32, kind: u8) {
        let slot = (self.written % CAPACITY as u64) as usize;
        self.slots[slot] = BlastEvent {
            x,
            y,
            radius,
            time,
            kind,
        };
        self.written += 1;
    }

    /// Total requests ever recorded, the reader's cursor unit.
    #[allow(dead_code)] // the renderer lane reads these next
    pub fn written(&self) -> u64 {
        self.written
    }

    /// Request `seq`, while the ring still holds it.
    #[allow(dead_code)] // the renderer lane reads these next
    pub fn get(&self, seq: u64) -> Option<BlastEvent> {
        if seq >= self.written || self.written - seq > CAPACITY as u64 {
            return None;
        }
        Some(self.slots[(seq % CAPACITY as u64) as usize])
    }
}
