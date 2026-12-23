//! Dust and splash the sim raised: [`crate::sim::dust`] into the puff pool.
//!
//! The bundle emits into its puff ring from inside the simulation; this port keeps
//! the request in the sim and draws it here, so the 1024-slot pool
//! (`c3e6031.pretty.js:11649`) is filled from what the fight actually did and
//! never from a guess about it.

use super::{Effects, Puff};
use crate::sim::dust::DustKind;
use crate::sim::world::World;

/// Drain the sim's request ring into the pool, bounded like every other emitter.
///
/// The cursor advances on every frame, the priming one included, so a battle's
/// backlog can never burst into a fresh window; an entry the ring overwrote is
/// simply gone, as the bundle's own reader clamps to its ring
/// (`c3e6031.pretty.js:8147-8148`).
pub(super) fn from_sim(e: &mut Effects, w: &World, emit: bool) {
    let mut budget = super::spawn::BUDGET;
    let unseen = w.dust.unseen(e.seen_dust);
    let first = w.dust.written() - unseen;
    if emit {
        for seq in first..w.dust.written() {
            if budget == 0 {
                break;
            }
            let Some(d) = w.dust.get(seq) else {
                continue;
            };
            let kind = match d.kind {
                DustKind::Dust => Puff::Dust,
                DustKind::Splash => Puff::Splash,
                DustKind::Steam => Puff::Steam,
                DustKind::Spark => Puff::Spark,
                DustKind::Smoke => Puff::Smoke,
            };
            e.particles.spawn(d.x, d.y, d.angle, d.size, kind);
            budget -= 1;
        }
    }
    e.seen_dust = w.dust.written();
}
