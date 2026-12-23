//! Puff requests the sim raises for the effects layer: landing dust and splash.
//!
//! The bundle emits puffs from inside the simulation (`t.puffs.add(...)`), into one
//! ring shared by every kind (`c3e6031.pretty.js:11649`, `:11767-11769`). This port
//! keeps that split: the sim only records the request, and the effects layer turns
//! it into a drawn `Puff`, so a headless run carries no presentation state and the
//! fight cannot depend on what is drawn.
//!
//! Extracted landing request (`_t`, `:11384-11391`), one entry per landing:
//! - on dry ground: angle `0`, size `radius / 8.63`, `Dust`;
//! - in water: angle `-PI/2`, size `0.5 + radius / 16`, `Splash`.
//!
//! The trample request is one `Dust` at angle `0`, size `1.6`, at the point the
//! stomp lands on (`:21502`, the point from `:21975-21982`).

/// What one recorded request draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DustKind {
    /// Landing dust on dry ground.
    #[default]
    Dust,
    /// The landing splash when the body comes down in water.
    Splash,
    /// Steam off a hot body standing in water (`c3e6031.pretty.js:859-881`).
    /// The reference gives steam its own particle ring; this port keeps it in
    /// the same request ring as the other puffs, drawn as the effects layer's
    /// `Puff::Steam`.
    Steam,
    /// Wall-ricochet exit spray (`c3e6031.pretty.js:6410-6420`, `:27034-27041`).
    Spark,
    /// The Ninja's smoke puff (`c3e6031.pretty.js:22936-22945`, kind `Smoke`),
    /// drawn by the effects layer's generic smoke arm (`:27053-27077`).
    Smoke,
}

/// One recorded request: anchor, fan direction, size and kind. There is no
/// velocity, exactly as the bundle stores none - the draw pass recomputes every
/// sub-puff position from age (`c3e6031.pretty.js:27010-27026`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DustEvent {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub size: f32,
    pub kind: DustKind,
}

/// Requests kept before the oldest is overwritten.
///
/// This is a port choice, not an extracted number: the bundle's own ring is 1024
/// slots for every kind (`:11649`), while this ring only carries what the sim
/// raises and the effects layer reads it within a frame or two.
pub const CAPACITY: usize = 256;

/// A fixed ring of puff requests, written by the sim and read by the effects layer.
#[derive(Clone)]
pub struct Dust {
    slots: [DustEvent; CAPACITY],
    /// Monotonic count of every request ever recorded, the bundle's `written`.
    written: u64,
}

impl Default for Dust {
    fn default() -> Self {
        Self::new()
    }
}

impl Dust {
    pub fn new() -> Self {
        Self {
            slots: [DustEvent::default(); CAPACITY],
            written: 0,
        }
    }

    /// Record one request; a burst keeps only its newest [`CAPACITY`] entries.
    pub fn add(&mut self, x: f32, y: f32, angle: f32, size: f32, kind: DustKind) {
        let slot = (self.written % CAPACITY as u64) as usize;
        self.slots[slot] = DustEvent {
            x,
            y,
            angle,
            size,
            kind,
        };
        self.written += 1;
    }

    /// Total requests ever recorded, the reader's cursor unit.
    pub fn written(&self) -> u64 {
        self.written
    }

    /// How many of the newest [`CAPACITY`] requests a reader at `cursor` has not seen.
    pub fn unseen(&self, cursor: u64) -> u64 {
        self.written.saturating_sub(cursor).min(CAPACITY as u64)
    }

    /// Request `seq`, while the ring still holds it.
    pub fn get(&self, seq: u64) -> Option<DustEvent> {
        if seq >= self.written || self.written - seq > CAPACITY as u64 {
            return None;
        }
        Some(self.slots[(seq % CAPACITY as u64) as usize])
    }
}

/// Landing request for a body of `radius` coming down at `(x, y)`: the bundle's
/// ternary (`:11375-11391`), `wet` standing in for `depthAt >= y.d`.
pub fn landing(dust: &mut Dust, x: f32, y: f32, radius: f32, wet: bool) {
    if wet {
        dust.add(
            x,
            y,
            -std::f32::consts::FRAC_PI_2,
            0.5 + radius / 16.0,
            DustKind::Splash,
        );
    } else {
        dust.add(x, y, 0.0, radius / 8.63, DustKind::Dust);
    }
}

/// The trample/stomp puff's size (`:21502`).
pub const TRAMPLE_SIZE: f32 = 1.6;

/// Trample request at the point the stomp lands on (`:21502`).
pub fn trample(dust: &mut Dust, x: f32, y: f32) {
    dust.add(x, y, 0.0, TRAMPLE_SIZE, DustKind::Dust);
}

/// The second Giant swing's puff size (`:21555`).
pub const SWING_SIZE: f32 = 2.2;

/// The second Giant swing's puff (`:21555`): one `Dust` of size 2.2 at the
/// point ahead of the body the blow lands on.
pub fn swing(dust: &mut Dust, x: f32, y: f32) {
    dust.add(x, y, 0.0, SWING_SIZE, DustKind::Dust);
}

#[cfg(test)]
#[path = "dust_tests.rs"]
mod tests;
