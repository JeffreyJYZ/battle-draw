//! Per-mine arming state, the bundle's `t.mines.fuse` (`c3:20059-20087`).
//!
//! A mine is unarmed when it has no entry here (`fuse < 0` in the bundle). The
//! table is keyed by the mine terrain's centre, not by a `terrains` index, so
//! removing one mine never shifts another mine's fuse. Snapshots stay unchanged:
//! an authored mine is unarmed until the sim arms it.

use crate::sim::specials;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::World;
use crate::types::Vec2;

/// The bundle's fixed tick `r.a = 1 / 60` (`c3:10858`), used by the mine fuse
/// step (`c3:20062`) and the terrain pass's once-per-tick call.
pub const SIM_DT: f32 = 1.0 / 60.0;

/// `t.mines.arm` (`c3:14467-14470`): arm an unarmed mine, and take the shorter
/// fuse if it is somehow armed again.
pub fn arm(w: &mut World, pos: Vec2, fuse: f32) {
    if let Some((_, f)) = w.mine_fuses.iter_mut().find(|(p, _)| *p == pos) {
        *f = f.min(fuse);
    } else {
        w.mine_fuses.push((pos, fuse));
    }
}

/// Forget one mine's state, matching `t.mines.remove` (`c3:14439-14446`).
pub fn forget(w: &mut World, pos: Vec2) {
    if let Some(k) = w.mine_fuses.iter().position(|(p, _)| *p == pos) {
        w.mine_fuses.remove(k);
    }
}

/// The armed fuse at `pos`; `None` means unarmed or no mine there.
pub fn fuse(w: &World, pos: Vec2) -> Option<f32> {
    w.mine_fuses
        .iter()
        .find(|(p, _)| *p == pos)
        .map(|(_, f)| *f)
}

/// Drop state for mines erased by an editor stroke or a snap rebuild. The
/// bundle's `remove` clears the fuse itself (`:14439-14446`), but those port
/// paths edit `terrains` directly, so the table reconciles once per pass.
pub fn prune(w: &mut World) {
    w.mine_fuses.retain(|(p, _)| {
        w.terrains
            .iter()
            .any(|t| t.kind == TerrainKind::Mines && t.pos == *p)
    });
}

/// One step of the `M` fuse loop (`c3:20059-20066`), in terrain order. A fuse
/// that reaches zero is returned for the caller to remove and detonate.
pub fn tick_fuses(w: &mut World) -> Vec<Vec2> {
    let mut expired = Vec::new();
    for tr in &w.terrains {
        if tr.kind != TerrainKind::Mines {
            continue;
        }
        let Some((_, f)) = w.mine_fuses.iter_mut().find(|(p, _)| *p == tr.pos) else {
            continue;
        };
        if *f < 0.0 {
            continue;
        }
        *f -= SIM_DT;
        if *f <= 0.0 {
            expired.push(tr.pos);
        }
    }
    expired
}

/// `E`/`nearest` (`c3:20080-20087`, `:14472-14497`): the closest unarmed mine
/// whose centre is within `reach` of a body, `None` when there is none. The
/// pad is applied by the caller: `u.radius + 13.45` for contact (`:14371`).
pub fn nearest_unarmed(w: &World, from: Vec2, reach: f32) -> Option<Vec2> {
    let mut best: Option<Vec2> = None;
    let mut best_d2 = reach * reach;
    for tr in &w.terrains {
        if tr.kind != TerrainKind::Mines || fuse(w, tr.pos).is_some() {
            continue;
        }
        let dx = tr.pos.x - from.x;
        let dy = tr.pos.y - from.y;
        let d2 = dx * dx + dy * dy;
        if d2 <= best_d2 {
            best_d2 = d2;
            best = Some(tr.pos);
        }
    }
    best
}

/// Module 615's `T` (`c3:20104-20108`), called by the one applier at `:11181`.
/// Every unarmed mine whose centre is within `radius * 1.25` is armed with
/// `0.15 + rng.signed() * 0.08`; one draw per mine in terrain order, which is
/// this port's stand-in for the bundle's grid-cell iteration order. No MineArm
/// event is emitted here: neither `T` nor `Q` emits one.
pub fn chain_arm(w: &mut World, center: Vec2, radius: f32) {
    let reach = radius * specials::MINE_CHAIN_RADIUS_MUL;
    let reach2 = reach * reach;
    let mut to_arm = Vec::new();
    for tr in &w.terrains {
        if tr.kind != TerrainKind::Mines || fuse(w, tr.pos).is_some() {
            continue;
        }
        let dx = tr.pos.x - center.x;
        let dy = tr.pos.y - center.y;
        if dx * dx + dy * dy <= reach2 {
            to_arm.push(tr.pos);
        }
    }
    for pos in to_arm {
        let delay = specials::MINE_CHAIN_DELAY + w.rng.signed() * specials::MINE_CHAIN_JITTER;
        arm(w, pos, delay);
    }
}
