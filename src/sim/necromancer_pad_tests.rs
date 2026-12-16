//! 2026-12-16 finding 23.1: `D()` pads every query by `r.h = 46`, so the
//! evade scan reaches 346 px and the landing clearance reaches 166 px.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::world::mk_unit;
use crate::types::Vec2;

fn narrow_world() -> World {
    let mut w = World::new(340.0, 80.0, 5);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Necromancer"),
        Vec2 { x: 40.0, y: 40.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 20.0, y: 40.0 },
    ));
    w
}

#[test]
fn the_enemy_query_includes_the_bundle_padding() {
    let mut w = narrow_world();
    // 150 px from the Necromancer: outside a bare 120 px query, inside 120+46.
    w.units[1].pos = Vec2 { x: 190.0, y: 40.0 };
    assert!(
        seek::nearest_enemy(&w, 0, Vec2 { x: 40.0, y: 40.0 }, 120.0).is_some(),
        "the 46 px D() pad is missing"
    );
    w.units[1].pos = Vec2 { x: 240.0, y: 40.0 };
    assert!(seek::nearest_enemy(&w, 0, Vec2 { x: 40.0, y: 40.0 }, 120.0).is_none());
}

/// A 260 px hop in a narrow field has only one legal landing. An enemy 150 px
/// from it blocks the bundle's 166 px clearance but not a bare 120 px one.
/// Fail-on-old: the hop succeeded.
#[test]
fn an_enemy_near_the_only_landing_rejects_the_evade_hop() {
    let mut w = narrow_world();
    w.units.push(mk_unit(
        2,
        1,
        index_of("Soldier"),
        Vec2 { x: 450.0, y: 40.0 },
    ));
    let before = w.units[0].pos;
    assert!(!seek::evade_hop(&mut w, 0, 1), "the hop should be rejected");
    assert_eq!(w.units[0].pos.x, before.x, "a rejected hop moved the body");
    assert_eq!(w.units[0].necro.hop_start, -6.0, "a rejected hop restamped");
}
