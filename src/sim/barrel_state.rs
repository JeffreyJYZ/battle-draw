//! Per-barrel arming state, the bounded 2026-12-16 fuse slice cloned from
//! `mine_state.rs`. The table is keyed by the barrel terrain's centre, not by a
//! `terrains` index, so removing one barrel never shifts another's timer.
//! Snapshots stay unchanged: an authored barrel is unarmed until the sim arms
//! it. Touch, shot and the 70 px chain all arm through this one table.

use crate::sim::terrain::TerrainKind;
use crate::sim::terrain::mine_state;
use crate::sim::world::World;
use crate::types::Vec2;

/// The bundle's fixed barrel arm `S()` (`c3:18255-18263`): `aimY = time + 3.5`.
/// `rng.range(0.6,1.4)` belongs to `A()` (`:18249-18254`) for burn, damage and
/// landing, never to `S()`; `3.5 * range(0.6,1.4) = 2.1-4.9` is not computed.
pub const BARREL_FUSE: f32 = 3.5;

/// Arm (or shorten) the fuse at `pos`, the min rule of `A()`
/// (`c3:18252-18253`): a barrel already counting down keeps the shorter timer.
pub(super) fn arm(w: &mut World, pos: Vec2) {
    if let Some((_, f)) = w.barrel_fuses.iter_mut().find(|(p, _)| *p == pos) {
        *f = f.min(BARREL_FUSE);
    } else {
        w.barrel_fuses.push((pos, BARREL_FUSE));
    }
}

pub(super) fn forget(w: &mut World, pos: Vec2) {
    if let Some(k) = w.barrel_fuses.iter().position(|(p, _)| *p == pos) {
        w.barrel_fuses.remove(k);
    }
}

fn key(p: Vec2) -> (u32, u32) {
    (p.x.to_bits(), p.y.to_bits())
}

/// Drop fuses for barrels erased by a stroke or a snapshot rebuild. Those paths
/// edit `terrains` directly, so the table reconciles once per pass as
/// `mine_state::prune` does for mines. The live centres are collected once, so
/// a saturating field is O(terrains + fuses), not O(terrains * fuses).
pub(super) fn prune(w: &mut World) {
    let live: std::collections::BTreeSet<(u32, u32)> = w
        .terrains
        .iter()
        .filter(|t| t.kind == TerrainKind::Barrel)
        .map(|t| key(t.pos))
        .collect();
    w.barrel_fuses.retain(|(p, _)| live.contains(&key(*p)));
}

/// One step of the fuse loop, in table order. `prune` has already reconciled
/// the table, so no terrain rescan is needed: a fuse reaches zero after 211 f32
/// decrements of `SIM_DT = 1/60` (210 leaves a positive residue), and the caller
/// removes the terrain and calls `barrel_death` for each returned centre.
pub(super) fn tick_fuses(w: &mut World) -> Vec<Vec2> {
    let mut expired = Vec::new();
    for (p, f) in w.barrel_fuses.iter_mut() {
        *f -= mine_state::SIM_DT;
        if *f <= 0.0 {
            expired.push(*p);
        }
    }
    expired
}

/// Preserve the port's 70 px barrel-to-barrel chain through the same table: a
/// detonation arms every other barrel within `radius` with the fixed fuse, so
/// each chained barrel detonates on its own timer rather than in this pass.
/// The bundle's damage-killed barrel uses the shorter `A(0.15)` arm
/// (`:18220-18223`), deferred with the full trigger set.
pub(super) fn chain_arm(w: &mut World, center: Vec2, radius: f32) {
    let reach2 = radius * radius;
    let mut to_arm = Vec::new();
    for tr in &w.terrains {
        if tr.kind != TerrainKind::Barrel {
            continue;
        }
        let dx = tr.pos.x - center.x;
        let dy = tr.pos.y - center.y;
        if dx * dx + dy * dy <= reach2 {
            to_arm.push(tr.pos);
        }
    }
    for pos in to_arm {
        arm(w, pos);
    }
}

/// `BARREL_FUSE` is 3.5 ever since the fixed 3.5 s `S()` of `c3:18255-18263`;
/// the 2.1-4.9 s reading belongs to `A()` and is never computed by the bundle.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barrel_fuse_is_the_fixed_3_5_seconds_of_s() {
        assert_eq!(BARREL_FUSE, 3.5);
    }
}
