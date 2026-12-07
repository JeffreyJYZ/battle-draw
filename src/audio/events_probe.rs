//! Test-only readers on [`super::Events`]: what a ring slot actually stored.
//!
//! Split from `events.rs` so the ring stays under the repo's per-file cap. An
//! inherent impl may live in a child module, and a child sees the parent's
//! private fields, so these read the slots without widening them.

use super::{CAPACITY, Events};

impl Events {
    /// The source position stored for sequence `seq`, while the ring still holds it.
    pub(crate) fn position(&self, seq: u64) -> Option<(f32, f32)> {
        let slot = self.slot(seq)?;
        Some((self.x[slot], self.width[slot]))
    }

    /// The routing draw stored for sequence `seq`, while the ring still holds it.
    pub(crate) fn random(&self, seq: u64) -> Option<f32> {
        Some(self.random[self.slot(seq)?])
    }

    /// The reference event stored for `seq`, by its name, while the ring still
    /// holds it: lets a sim test say which event its emitter queued.
    pub(crate) fn kind_name(&self, seq: u64) -> Option<String> {
        Some(format!("{:?}", self.kind[self.slot(seq)?]))
    }

    /// The magnitude stored for `seq`, while the ring holds it: lets a sim test
    /// say how loud its emitter asked an event to be.
    pub(crate) fn size(&self, seq: u64) -> Option<f32> {
        Some(self.size[self.slot(seq)?])
    }

    fn slot(&self, seq: u64) -> Option<usize> {
        if seq >= self.written || self.written - seq > CAPACITY as u64 {
            return None;
        }
        Some((seq % CAPACITY as u64) as usize)
    }
}
