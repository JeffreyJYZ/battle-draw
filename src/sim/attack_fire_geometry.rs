//! Muzzle offset and shortest-angle helper, split from `attack_fire.rs` so the
//! fire path stays under the repo's per-file cap.

use crate::sim::fmath::Det;

/// The drawn muzzle of a ranged brush, in body radii: forward distance along
/// the aim, and height above the feet (negative is up, the painter's frame).
///
/// The sim owns this offset because the sim owns the projectile position: the
/// same `pos` is drawn and collides, and the snapshot carries no owner for the
/// painter to find a muzzle from. Forward is the foremost point of the
/// brush's weapon layer in `assets/data/unit-geometry.json` (the rifle tip,
/// the bow front, the bomb, the staff orb), and height is the hand the weapon
/// pivots on (`HAND.y` -0.795 in the painter's frame): every held weapon sits
/// at that height, so a flat shot's path stays inside the target's hit circle
/// (centred on its feet, one radius across) instead of passing a full weapon
/// height over it. Two exceptions are measured, not guessed: a prone Sniper's
/// rifle lies at its drawn tip height, and a Mage's orb rides 2.7 radii up,
/// which would put a plasma bolt's whole path outside every hit circle, so
/// its forward distance is the orb's and its height is the hand's. A brush
/// with no drawn weapon layer (the Flamethrower) keeps the extracted 1.6.
/// A Grenadier never reaches this helper: its launch muzzle is one radius
/// along the heading (`grenadier.rs`, `c3e6031.pretty.js:5054-5058`).
pub(super) fn muzzle_offset(name: &str, prone: bool) -> (f32, f32) {
    match name {
        "Soldier" => (1.61, -0.80),
        "Sniper" if prone => (2.39, -0.44),
        "Sniper" => (1.89, -0.75),
        "Archer" => (1.95, -0.80),
        "Mage" => (1.35, -0.80),
        _ => (1.6, -0.80),
    }
}

/// The extracted shortest angular difference `r.b` (`c3e6031.pretty.js:380`).
pub(super) fn angle_diff(a: f32, b: f32) -> f32 {
    (a - b + std::f32::consts::PI).det_rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
