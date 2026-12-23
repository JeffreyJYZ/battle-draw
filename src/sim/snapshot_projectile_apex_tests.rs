//! The arc channel on the published snapshot (`SnapProjectile`): height, the
//! flight clock that normalises it, and the arrow tag the renderer reads.

use super::super::Snapshot;
use crate::sim::defs::index_of;
use crate::sim::world::{Projectile, World, mk_unit};
use crate::types::Vec2;

fn w_with(brush: &str) -> World {
    let mut w = World::new(800.0, 600.0, 5);
    w.units
        .push(mk_unit(0, 0, index_of(brush), Vec2 { x: 100.0, y: 100.0 }));
    w
}

fn shot(owner: i32, apex: f32, life: f32, max_life: f32) -> Projectile {
    Projectile {
        pos: Vec2 { x: 200.0, y: 200.0 },
        vel: Vec2 { x: 30.0, y: 0.0 },
        damage: 10.0,
        alive: true,
        life,
        max_life,
        blast: 50.0,
        owner,
        apex,
        ..Projectile::default()
    }
}

#[test]
fn a_zero_penetration_default_shot_is_not_a_shuriken() {
    // A default shot has penetration 0, the property the old heuristic read as
    // "shuriken", and this one even has a live Ninja owner, the other wrong
    // marker. Neither is identity: it is not tagged, so it is not drawn as one.
    let mut w = w_with("Ninja");
    w.projectiles.push(shot(0, 0.0, 1.0, 1.0));
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert_eq!(
        s.projectiles[0].kind, 0,
        "a plain shot was tagged a shuriken"
    );
}

#[test]
fn a_grenade_publishes_its_apex_and_flight_clock() {
    let mut w = w_with("Grenadier");
    w.projectiles.push(shot(0, 24.0, 4.0, 10.0));
    let mut s = Snapshot::default();
    s.rebuild(&w);
    let p = &s.projectiles[0];
    assert_eq!(p.apex, 24.0);
    assert_eq!(p.life, 4.0);
    assert_eq!(p.max_life, 10.0);
    assert_eq!(p.kind, 0, "a grenade is not an arrow");
}

#[test]
fn an_arrow_is_tagged_and_a_foreign_owner_is_not() {
    let mut w = w_with("Archer");
    w.projectiles.push(shot(0, 21.0, 0.5, 0.5));
    // A dead owner is not the Archer any more (`isCurrent`), so no tag.
    w.projectiles.push(shot(-1, 0.0, 0.5, 0.5));
    let mut s = Snapshot::default();
    s.rebuild(&w);
    assert_eq!(s.projectiles[0].kind, 1, "an arrow is not tagged");
    assert_eq!(s.projectiles[1].kind, 0);
}
