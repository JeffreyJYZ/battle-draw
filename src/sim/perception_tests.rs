//! The think-tick perception pass in isolation: target retention between thinks
//! and the per-unit target list it hands the brain loop.

use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::sim::step::perception;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;

fn battle_with_foe() -> Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, 1);
    b.started = true;
    b.world.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 200.0, y: 300.0 },
    ));
    let mut f = mk_unit(1, 1, index_of("Soldier"), Vec2 { x: 260.0, y: 300.0 });
    f.next_think = u64::MAX;
    b.world.units.push(f);
    b
}

#[test]
fn a_target_is_kept_between_thinks_and_cleared_when_it_dies() {
    let mut b = battle_with_foe();
    b.tick(DT);
    let t = b.world.units[0].target;
    assert_eq!(t, Some(1));
    b.tick(DT);
    assert_eq!(b.world.units[0].target, t, "target dropped between thinks");
    // The target's alive flag is what clears it.
    b.world.units[1].alive = false;
    b.tick(DT);
    assert_eq!(b.world.units[0].target, None, "a dead target was kept");
}

#[test]
fn pass_returns_this_ticks_targets() {
    let mut b = battle_with_foe();
    b.world.tick = 1;
    let targets = perception::pass(&mut b.world);
    assert_eq!(targets, vec![Some(1), None]);
}
