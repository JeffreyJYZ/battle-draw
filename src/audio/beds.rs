//! The public bridge to the held bed engine.
//!
//! [`FlameBed`] is one owner's request for a continuous voice. The sim derives
//! the list from its own units each tick (`sim::voices::flame_beds`) and hands
//! it here; no battle state is stored on the audio side.

/// Most beds the reference holds at once (`c3e6031.pretty.js:8312`).
pub const MAX_FLAME_BEDS: usize = 4;

/// One held bed: a unit id and the source x its pan follows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlameBed {
    pub owner: u32,
    pub x: f32,
}

impl super::Engine {
    /// Reconcile the bed engine with this tick's live owners, then pan them over
    /// a battlefield `width` wide. An empty list releases every held bed.
    pub fn set_flame_beds(&self, beds: &[FlameBed], width: f32) {
        if let Ok(mut m) = self.mixer.try_lock() {
            m.set_flame_beds(beds, width);
        }
    }

    #[cfg(test)]
    pub fn held_beds(&self) -> usize {
        self.mixer.try_lock().map(|m| m.held_beds()).unwrap_or(0)
    }

    #[cfg(test)]
    pub fn live_beds(&self) -> usize {
        self.mixer.try_lock().map(|m| m.live_beds()).unwrap_or(0)
    }

    #[cfg(test)]
    pub fn bed_starts(&self) -> u64 {
        self.mixer.try_lock().map(|m| m.bed_starts()).unwrap_or(0)
    }
}
