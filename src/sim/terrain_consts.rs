//! Terrain hazard numbers: the extracted constants a per-tick pass reads.
//!
//! Split from `terrain.rs` so the kind table and the numbers stay separate.
//! Effects live in [`super::terrain_hazards`].

/// Ice friction, the multiplier a sliding body keeps (`c3e6031:6479-6560`).
pub const ICE_FRICTION: f32 = 0.3;
/// The ripple height field's texel, its step rate and its per-step damping
/// (`c3e6031.pretty.js:24783`, `:24831-24840`): 3 px, 40 Hz, 0.979.
pub const RIPPLE_CELL: f32 = 3.0;
pub const RIPPLE_RATE: f32 = 40.0;
pub const RIPPLE_DAMP: f32 = 0.979;
/// How far a step is smoothed toward its neighbours' mean (`:22236`), and the
/// height clamp the shader writes with (`clamp(h, -4.0, 4.0)`).
pub const RIPPLE_SMOOTH: f32 = 0.04;
pub const RIPPLE_CLAMP: f32 = 4.0;
/// Ice sheet hp per cell (`c3e6031.pretty.js:1276-1278`, module 1081 `c = 1`):
/// a painted cell is full, a blast cracks it down toward 0.
pub const ICE_HP: f32 = 1.0;
/// Banana slip factor, the reverse kick the peel applies (`:1075`).
pub const BANANA_SLIP: f32 = -0.4;
/// The peel's entry splash size `S = 0.35` (`c3e6031.pretty.js:44`, `:63`).
pub const PEEL_SPLASH_SIZE: f32 = 0.35;
/// The peel's own speed gate: a body slower than 20 px/s is not kicked and
/// starts no slip sound (`c3e6031.pretty.js:38` `v = 20`, `:88-89`
/// `if (h < v) continue`).
pub const PEEL_SLIP_SPEED: f32 = 20.0;
/// Extracted mine trigger radius (`MINE_R`, `c3e6031:14367`).
pub const MINE_RADIUS: f32 = 9.45;
/// Extracted mine plate radius (`MINE_PLATE_R`, `c3e6031:14368`).
#[allow(dead_code)]
pub const MINE_PLATE: f32 = 5.46;
/// Mine blast damage (`c3:20043`), now the descriptor's 130 rather than the
/// old flat barrel-class 110. Kept as an alias so hazard tests name one value.
pub const MINE_DAMAGE: f32 = super::specials::MINE_BLAST_DAMAGE;
/// Barrel blast radius and damage (`c3e6031.pretty.js:18086-18095`).
pub const BARREL_RADIUS: f32 = 70.0;
/// The Barrel's extracted `density: 2` (`c3e6031.pretty.js:18109`), the
/// threshold a shot's penetration must exceed for the 4.5 s fuse (`c3:6362`).
pub const BARREL_DENSITY: f32 = 2.0;
pub const BARREL_DAMAGE: f32 = 110.0;
/// Barrel blast falloff floor (`minFalloff: 0.2`, `:18090`).
pub const BARREL_MIN_FALLOFF: f32 = 0.2;
