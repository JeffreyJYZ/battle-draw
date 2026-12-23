//! The per-unit concealment state, the bundle's `hidden`, `unseen` and
//! `unseenBySeers` arrays plus the generation of the body the current target
//! slot held when it was acquired.
//!
//! `hidden` is the persistent base the conceal pass starts from: a perching
//! Sniper or Ape writes it (`90`/`350`/`80`), and a release or teleport zeroes
//! it. `unseen` is this tick's concealment radius, `unseenBySeers` the same
//! before the `lurk` floor so a `seesLurkers` brush can see a lurker. A
//! candidate is invisible beyond its radius ([`super::combat::nearest_enemy`]).
//!
//! Grouped in one field so [`super::unit::Unit`] carries one line rather than
//! four, and so the whole concealment slice initialises together.

/// Extracted arrays `hidden[i]`, `unseen[i]`, `unseenBySeers[i]` and
/// `targetGen[i]` (`c3e6031.pretty.js:13339`, `:13481`, `:13489-13490`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ConcealState {
    /// Base concealment radius, px (`hidden[i]`): 0 unless a climb wrote it.
    pub hidden: f32,
    /// This tick's concealment radius (`unseen[i]`), written by the conceal pass.
    pub unseen: f32,
    /// The same before the `lurk` floor (`unseenBySeers[i]`), read by a
    /// `seesLurkers` searcher.
    pub unseen_by_seers: f32,
    /// Extracted `targetGen[i]` (`:6082`): the generation of the target slot at
    /// acquisition, so a reused slot is not mistaken for the same body.
    pub target_gen: u32,
}
