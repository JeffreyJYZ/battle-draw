//! Presentation effects: hit flashes, death pops, projectile trails and marks, shake, puffs.
//!
//! Nothing here is sim state. Every effect is read back out of the world snapshot or the
//! sim's own event ring, so a frame's visuals cannot change the fight. All storage is
//! fixed-size arrays, so a burst costs a bounded loop and never an allocation.
//!
//! What the reference bundle gives us, and what it does not:
//! - Hit flash decay is extracted: `flash -= dt / 0.12` (`c3e6031.pretty.js:6158`), set to
//!   `1` on a clean hit and `0.4` on a blocked one (`:11004`); the shader only brightens
//!   fills whose luminance clears `0.28` (`:22213`).
//! - Puffs are a 1024-slot ring (`:11764-11808`) with kinds Dust/Splash/Steam/Trail
//!   (`:11753-11762`).
//! - There is **no camera shake in the bundle** (`rg -i shake` hits only the archer's
//!   bowstring, `:22213`), so every shake amplitude is `approximated` in one table.
//!
//! Damage is never re-derived. The sim's event ring is the damage stream: this module keeps
//! its own read cursor on [`Events::written`], so a frame with nothing new raises no flash,
//! and the ring's own magnitude sizes it. Only each unit's *position* and health come from
//! the snapshot, because a ring entry carries no unit.

pub mod draw;
mod kinds;
mod particles;
mod pool;
mod spawn;
mod state;
mod terrain;

pub use kinds::Puff;
pub use state::Effects;

/// Extracted: flash lives `0.12 s` (`c3e6031.pretty.js:6158`).
pub const FLASH_TTL: f32 = 0.12;
/// Presentation choice for the death pop. The reference's ghost body lasts `1.1 s` with a
/// `0.35 s` fade (`:25037-25038`); this is a shorter pop drawn over an already-dead unit.
pub const POP_TTL: f32 = 0.28;
/// Trail sample lifetime, short enough to read as a streak.
pub const TRAIL_TTL: f32 = 0.16;
/// Impact mark lifetime.
pub const MARK_TTL: f32 = 0.55;

/// Approximated: px of shake a heavy death adds. The reference has no camera shake.
pub const SHAKE_HEAVY: f32 = 6.0;
/// Approximated: peak shake at an explosion.
pub const SHAKE_BLAST: f32 = 9.0;
/// Approximated: shake oscillation, rad/s.
pub const SHAKE_RATE: f32 = 42.0;
/// Approximated: shake decay, e-foldings per second.
pub const SHAKE_DECAY: f32 = 9.0;
/// Shake below this snaps to zero, so the offset is exactly `(0, 0)` at rest.
pub const SHAKE_EPSILON: f32 = 0.05;

/// Projectile slots tracked for trails and impact marks.
pub(crate) const PROJ_SLOTS: usize = 256;
/// Terrain slots tracked, so a blast that removes a barrel or mine is seen.
pub(crate) const TERRAIN_SLOTS: usize = 256;
/// Unit slots tracked for flashes, pops and spawn dust.
pub(crate) const UNIT_SLOTS: usize = 8192;

#[cfg(test)]
#[path = "alloc.rs"]
mod alloc;
#[cfg(test)]
#[path = "bench.rs"]
mod bench;
#[cfg(test)]
#[path = "emitters.rs"]
mod emitters;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;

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
