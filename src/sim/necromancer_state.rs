//! Per-Necromancer state the extracted unit arrays carry.
//!
//! The bundle keeps `role[i]`, `hopStart[i]` and the wind-up `timer[i]` in
//! per-unit arrays (`c3e6031.pretty.js:18361-18362`, `:18553`). The first two
//! have no other home here, and the wind-up deadline cannot use `Unit::timer`
//! because the combat state machine rewrites that on every state change, so
//! all three ride this struct.

/// Extracted `role[i]`, `hopStart[i]` and the raise deadline.
#[derive(Clone, Copy, Debug)]
pub struct Necro {
    /// `role[i] === 1` (`:18483`): the gate has let this body raise, and it
    /// keeps the role until no corpse is left to aim at (`:18525`).
    pub role: u8,
    /// `hopStart[i]` (`:18362`): when it last teleported. `init` seeds it at the
    /// absolute `-6` (`:18362`), so at time 0 the 6 s hop gap is already spent.
    pub hop_start: f32,
    /// When the wind-up ends, `timer[i] = t.time + A` (`:18553`).
    pub raise_at: f32,
}

impl Default for Necro {
    fn default() -> Self {
        Self {
            role: 0,
            hop_start: -6.0,
            raise_at: 0.0,
        }
    }
}
