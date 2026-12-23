//! The Flamethrower's per-shot rolls, split from `attack_fire.rs` so the fire
//! path stays under the repo's per-file cap.
//!
//! The bundle's flame weapon is its own shot function (`c3:4844-4871`), not
//! `Lt`. In roll order:
//!
//! ```text
//! angle = heading + 0.22 * rng.tri()          // 4849
//! speed = 300 * rng.range(0.85, 1.1)          // 4850
//! life  = 0.5 * rng.range(0.85, 1.1)          // 4859
//! ```
//!
//! The two ranges are independent draws: a fast flame is not a long one. The
//! port's generic `1.3*range/speed` life and the JSON's old fixed speed 255
//! were both wrong for this brush.

use super::projectile_def::ProjectileDef;
use super::world::World;

pub(super) const FLAME_SPEED_BASE: f32 = 300.0;
pub(super) const FLAME_LIFE_BASE: f32 = 0.5;
pub(super) const FLAME_ROLL_LO: f32 = 0.85;
pub(super) const FLAME_ROLL_HI: f32 = 1.1;
/// The Flamethrower's empty-magazine reload is a fixed literal, not the block's
/// `reloadTime` jittered: `u.reload[i] = 2.2` with no RNG draw (`c3:4847`). Its
/// idle gate uses the same 2.2 (`:4877`).
pub(super) const EMPTY_RELOAD: f32 = 2.2;

/// The two rolls, called after the angle roll so the battle RNG advances in
/// the bundle's order (`c3:4849`, `:4850`, `:4859`).
pub(super) fn roll(w: &mut World, p: &ProjectileDef) -> (f32, f32) {
    let speed = p.speed.unwrap_or(FLAME_SPEED_BASE) * w.rng.range(FLAME_ROLL_LO, FLAME_ROLL_HI);
    let life = p.flame_life.unwrap_or(FLAME_LIFE_BASE) * w.rng.range(FLAME_ROLL_LO, FLAME_ROLL_HI);
    (speed, life)
}
