//! The shot-puncture barrel fuse arm (`onPunctured`, `c3:18235-18244`), split
//! from `blasts.rs` so that file stays under the repo's 200-line cap. The blast
//! pass itself still lives in `blasts.rs`; this module only decides whether a
//! puncturing shot or arrow arms the fuse and for how long.

use super::barrel_state;
use super::barrel_state::{BARREL_SHOT_FUSE_FAST, BARREL_SHOT_FUSE_SLOW, BARREL_SHOT_GATE};
use crate::sim::terrain::TerrainKind;
use crate::sim::terrain_consts::BARREL_DENSITY;
use crate::sim::world::World;

/// A shot or arrow that punctures a Barrel arms a fuse instead of detonating
/// on impact (`onPunctured`, `c3:18235-18244`):
/// `(!e || !(o || rng.next() >= 0.6)) && (o || (aimY = time + (n ? 4.5 : 9)))`.
/// `o` is "already armed" and short-circuits both the re-arm and the RNG draw;
/// `e` is true only for a shot (`c3:6377`), so arrows skip the 60 % gate and
/// take 9 s (`c3:3866-3868`); `n` is `p.pen > density + shield` (`c3:6362`)
/// with the Barrel's density 2 (`c3:18109`) and no shield, giving 4.5 s for a
/// penetrating shot and 9 s otherwise.
pub fn apply_barrel_shot(w: &mut World, seed: usize, is_shot: bool, penetration: f32) {
    if seed >= w.terrains.len() || w.terrains[seed].kind != TerrainKind::Barrel {
        return;
    }
    let pos = w.terrains[seed].pos;
    // `o = aimY[i] > 0`: the bundle returns false without touching the timer
    // or the RNG, so a later shot never resets an already-armed barrel.
    if w.barrel_fuses.iter().any(|(p, _)| *p == pos) {
        return;
    }
    if is_shot && w.rng.next_f32() >= BARREL_SHOT_GATE {
        return;
    }
    let penetrating = is_shot && penetration > BARREL_DENSITY;
    let fuse = if penetrating {
        BARREL_SHOT_FUSE_FAST
    } else {
        BARREL_SHOT_FUSE_SLOW
    };
    barrel_state::arm(w, pos, fuse);
}
