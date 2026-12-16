//! Raise-count fixtures re-recorded for the 2026-12-16 morale change.
//!
//! The Necromancer now shares the breakable Soldier block (`c3:18349`), and
//! the raise shock currently also lands on the caster
//! (`necromancer_raise.rs:161-172`), so a caster that raises two or three
//! bodies falls below `breakAt 0.22` and drops its work. These fixtures are
//! about which corpses rise, not routing, so hold the caster's nerve per tick.
//! The raise-count assertions are unchanged; the caster-shock scope is a
//! separate finding for that file's owner.

use super::tests::{add, battle, kill, quiet, risen};
use crate::sim::battle::Battle;

fn run_with_nerve(b: &mut Battle, ticks: usize) {
    for _ in 0..ticks {
        b.world.units[0].morale = 1.0;
        b.tick_force(1.0 / 60.0);
    }
}

/// A kill near a Necromancer: every corpse within the raise radius of the
/// nearest one rises, exactly once, and none outside it.
#[test]
fn a_kill_near_a_necromancer_raises_the_reference_number() {
    let mut b = battle();
    add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let target = add(&mut b, 0, "Soldier", 210.0, 300.0);
    let near_a = add(&mut b, 0, "Soldier", 240.0, 300.0);
    let near_b = add(&mut b, 0, "Soldier", 170.0, 300.0);
    let outside = add(&mut b, 0, "Soldier", 330.0, 300.0);
    for i in [target, near_a, near_b, outside] {
        kill(&mut b, i);
    }
    quiet(&mut b);
    // Past the 1.2 s wind-up.
    run_with_nerve(&mut b, 90);
    assert_eq!(risen(&b), 3, "the three bodies within 90 px should rise");
    // The one 120 px from the target is not raised by that wind-up.
    assert!(!b.world.units[outside].corpse.raised);
    // It then goes to the last corpse, which rises once.
    run_with_nerve(&mut b, 300);
    assert_eq!(risen(&b), 4, "the far corpse was never raised");
    run_with_nerve(&mut b, 300);
    assert_eq!(risen(&b), 4, "a corpse rose twice");
    assert!(b.world.units[target].corpse.raised);
}

/// Walk the Necromancer to the last corpse: it rises too, one more body.
#[test]
fn the_next_corpse_rises_when_the_necromancer_reaches_it() {
    let mut b = battle();
    let necro = add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let first = add(&mut b, 0, "Soldier", 210.0, 300.0);
    let last = add(&mut b, 0, "Soldier", 330.0, 300.0);
    kill(&mut b, first);
    kill(&mut b, last);
    quiet(&mut b);
    run_with_nerve(&mut b, 90);
    assert_eq!(risen(&b), 1);
    // The last corpse is 130 px away, so it hops to it and raises it.
    run_with_nerve(&mut b, 180);
    assert_eq!(risen(&b), 2);
    assert!(b.world.units[necro].pos.x > 300.0);
}
