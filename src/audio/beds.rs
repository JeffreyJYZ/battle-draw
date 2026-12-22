//! The public bridge to the held bed engine.
//!
//! [`FlameBed`] is one owner's request for a continuous voice. The sim derives
//! the list from its own units each tick (`sim::voices::flame_beds`) and hands
//! it here; no battle state is stored on the audio side. The two global
//! `amb-march` beds go through [`Engine::set_march_beds`] instead, since they
//! have no owner and never stop.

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

    /// Set the two global march beds' on/off targets (`amb-march` at four
    /// marching Romans, `amb-march-crowd` at eleven, `c3e6031.pretty.js:8638-8639`).
    pub fn set_march_beds(&self, march: bool, crowd: bool) {
        if let Ok(mut m) = self.mixer.try_lock() {
            m.set_march_beds(march, crowd);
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

    /// The two global march beds' targets and gains, for the threshold test.
    #[cfg(test)]
    pub fn march_gains(&self) -> ((f32, f32), (f32, f32)) {
        self.mixer
            .try_lock()
            .map(|m| {
                (
                    (m.amb_target(0), m.amb_target(1)),
                    (m.amb_gain(0), m.amb_gain(1)),
                )
            })
            .unwrap_or(((0.0, 0.0), (0.0, 0.0)))
    }
}
