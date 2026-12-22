//! Presentation effects: hit flashes, death ghosts and puffs.
//!
//! Nothing here is sim state. Every effect is read back out of the world snapshot or the
//! sim's own event ring, so a frame's visuals cannot change the fight. All storage is
//! fixed-size arrays, so a burst costs a bounded loop and never an allocation.
//!
//! What the reference bundle gives us, and what it does not:
//! - Hit flash decay is extracted: `flash -= dt / 0.12` (`c3e6031.pretty.js:6158`), set to
//!   `1` on a clean hit and `0.4` on a blocked one (`:11004`); the shader only brightens
//!   fills whose luminance clears `0.28` (`:22213`).
//! - A death draws a **ghost sprite** (`v_shape == 16`), not a fading silhouette: a sheet
//!   with a wavy hem, hollow eyes, the white highlight the shader turns, and the hat it died in
//!   (`:22209`, the `v_shape == 16` branch).
//! - The body is drawn for `1.1 s` (`:27206`) with the `0.75 s`/`0.35 s` fade
//!   (`:27634-27636`), and the ghost rises `0.35 s` after death for `1.2 s` (`:27198-27246`),
//!   so ages `0..0.35` show the body alone.
//! - Puffs store no velocity: position is recomputed from age with trigonometry, per kind
//!   (`:27010-27026`, `:27106-27134`, `:27818-27862`), and every one is drawn with the `Smoke`
//!   sprite, a lumpy disc whose five lobes a depth key turns (`:25013`).
//! - There is **no camera shake and no impact-mark ring in the bundle**. The old mark pool
//!   here was invented and has been removed.
//!
//! Damage is never re-derived. The sim's event ring is the damage stream: this module keeps
//! its own read cursor on [`Events::written`], so a frame with nothing new raises no flash,
//! and the ring's own magnitude sizes it. Only each unit's *position* and health come from
//! the snapshot, because a ring entry carries no unit.

mod accents;
mod blasts;
mod body;
pub mod draw;
mod dust;
mod ghost;
pub mod hats;
mod headgear;
mod headgear_fancy;
mod headgear_metal;
mod kinds;
mod particles;
pub mod peels;
mod place;
mod pool;
mod puffs;
mod spawn;
mod squash;
mod state;
mod terrain;

pub use kinds::{Pop, Puff};
pub use state::Effects;

/// Extracted: flash lives `0.12 s` (`c3e6031.pretty.js:6158`).
pub const FLASH_TTL: f32 = 0.12;
/// Extracted: a death's body is drawn for `1.1 s` (`:27206`) and its fade runs `0.35 s`
/// (`:25038`, `:27635`).
pub const POP_TTL: f32 = 1.1;
/// Timing within a pop at which the fade begins: full `0.75 s`, then `0.35 s` of fade
/// (`:27635`).
pub const POP_FADE_FROM: f32 = 0.75;
/// Extracted: the fade length after [`POP_FADE_FROM`] (`:25038`).
pub const POP_FADE: f32 = 0.35;

/// Extracted: the ghost sprite starts `0.35 s` after death (`:27220`) and spans `1.2 s`
/// (`:27221-27222`), so its fade must run to `w = 1` at `1.55 s`, past the body's `1.1 s`.
pub const GHOST_DELAY: f32 = 0.35;
/// Extracted: the ghost's own window, `y > 1.2` (`:27221`).
pub const GHOST_SPAN: f32 = 1.2;
/// Extracted: rise height is `10 * size * w^1.6` px (`:27224`).
pub const GHOST_RISE: f32 = 10.0;
/// Extracted: the rise exponent (`:27224`).
pub const GHOST_RISE_POW: f32 = 1.6;
/// Extracted: horizontal sway `size * 0.4 * min(1, 3w)` (`:27226`).
pub const GHOST_SWAY: f32 = 0.4;
/// Extracted: the ghost fades in over `y / 0.18` (`:27227`).
pub const GHOST_FADE_IN: f32 = 0.18;
/// Extracted: the ghost starts fading at `w = 0.55` (`:27228`).
pub const GHOST_FADE_FROM: f32 = 0.55;
/// Extracted: the ghost rocks by `0.12 * cos(A)` (`:27234`).
pub const GHOST_TILT: f32 = 0.12;
/// Extracted: the ghost's centre sits `1.3 * size` above the death point (`:27233`).
pub const GHOST_LIFT: f32 = 1.3;
/// Extracted: the ghost's overall alpha is `* 0.85` (`:22209`, `v_shape == 16`).
pub const GHOST_ALPHA: f32 = 0.85;
/// Extracted: the shader's ink, `INK` in the palette (`:22213`): outlines and pupils.
pub const INK: (f32, f32, f32) = (0.114, 0.102, 0.133);
/// Extracted: quad scale `0.75 + 0.25 * M` (`:27230`), read by `place::ghost_scale`.
pub const GHOST_GROW_BASE: f32 = 0.75;
/// Extracted: the quad's grow term (`:27230`), read by `place::ghost_scale`.
pub const GHOST_GROW: f32 = 0.25;
/// Extracted: ghost quads span `+-2` body radii (`:22209`).
pub const GHOST_EXTENT: f32 = 2.0;
/// Extracted: hem line `0.78` (`:22209`, `v_shape == 16`).
pub const HEM_BASE: f32 = 0.78;
/// Extracted: hem amplitude `0.1` (`:22209`).
pub const HEM_AMP: f32 = 0.1;
/// Extracted: hem spatial frequency `9.0` (`:22209`).
pub const HEM_FREQ: f32 = 9.0;
/// Extracted: hem temporal phase rate `10.0` (`:22209`).
pub const HEM_RATE: f32 = 10.0;

/// Terrain slots tracked, so a blast that removes a barrel or mine is seen.
pub(crate) const TERRAIN_SLOTS: usize = 256;
/// Unit slots tracked for flashes and death bodies.
pub(crate) const UNIT_SLOTS: usize = 8192;

#[cfg(test)]
#[path = "alloc.rs"]
mod alloc;
#[cfg(test)]
#[path = "bench.rs"]
mod bench;
#[cfg(test)]
#[path = "blast_tests.rs"]
mod blast_tests;
#[cfg(test)]
#[path = "body_tests.rs"]
mod body_tests;
#[cfg(test)]
#[path = "colour_tests.rs"]
mod colour_tests;
#[cfg(test)]
#[path = "corpse_tests.rs"]
mod corpse_tests;
#[cfg(test)]
#[path = "dust_tests.rs"]
mod dust_tests;
#[cfg(test)]
#[path = "emitters.rs"]
mod emitters;
#[cfg(test)]
#[path = "ghost_tests.rs"]
mod ghost_tests;
#[cfg(test)]
#[path = "headgear_tests.rs"]
mod headgear_tests;
#[cfg(test)]
#[path = "puff_tests.rs"]
mod puff_tests;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[cfg(test)]
#[path = "world_index_tests.rs"]
mod world_index_tests;

thread_local! {
    static FRAME: std::cell::RefCell<Option<Effects>> = const { std::cell::RefCell::new(None) };
}

/// Run `f` against this thread's effects: one window per thread, so this is the window's.
pub fn frame<R>(f: impl FnOnce(&mut Effects) -> R) -> R {
    FRAME.with(|slot| {
        let mut slot = slot.borrow_mut();
        f(slot.get_or_insert_with(Effects::new))
    })
}

/// Drop every effect, for a new battle or a clean headless test.
pub fn reset() {
    FRAME.with(|slot| *slot.borrow_mut() = None);
}
