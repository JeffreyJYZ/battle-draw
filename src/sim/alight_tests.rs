//! Alight slice tests (`docs/reports/2026-12-18-full-alight.md`).

use crate::sim::attack_fire::fire;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::fire;
use crate::sim::projectile_arrow;
use crate::sim::terrain::{Shape, Terrain, TerrainKind};
use crate::sim::water_life;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn world_with(shooter: &str) -> (World, usize, usize) {
    let mut w = World::new(500.0, 500.0, 1);
    let a = mk_unit(0, 0, index_of(shooter), Vec2 { x: 100.0, y: 100.0 });
    let b = mk_unit(1, 1, index_of("Ant"), Vec2 { x: 160.0, y: 100.0 });
    w.units.push(a);
    w.units.push(b);
    (w, 0, 1)
}

/// 2026-12-23 correction: the Flamethrower closure (`c3:4844-4871`) never sets
/// `alight`, so it keeps the spawn default 0 (`:12708`); `:1986` is the
/// Dragon's fireball, not this shot.
#[test]
fn flamethrower_spawn_alight_false() {
    let (mut w, i, t) = world_with("Flamethrower");
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().unwrap();
    fire(&mut w, i, t, &p, 1.0);
    assert!(!w.projectiles.last().unwrap().alight);
}

#[test]
fn ordinary_spawn_alight_false() {
    let (mut w, i, t) = world_with("Sniper");
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().unwrap();
    fire(&mut w, i, t, &p, 1.0);
    assert!(!w.projectiles.last().unwrap().alight);
}

#[test]
fn archer_arrow_copies_spawner_kindled() {
    for kindled in [false, true] {
        let (mut w, i, t) = world_with("Archer");
        w.units[i].kindled = kindled;
        let p = UNIT_DEFS[w.units[i].def].projectile.clone().unwrap();
        fire(&mut w, i, t, &p, 1.0);
        assert_eq!(w.projectiles.last().unwrap().alight, kindled);
    }
}

#[test]
fn alight_arrow_hit_kindles_struck_unit() {
    let (mut w, i, t) = world_with("Archer");
    w.units[i].kindled = true;
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().unwrap();
    fire(&mut w, i, t, &p, 1.0);
    w.projectiles[0].life = 0.0;
    w.projectiles[0].pos = w.units[t].pos;
    w.projectiles[0].vel = Vec2 { x: 0.0, y: 0.0 };
    let before = w.units[t].burning;
    projectile_arrow::step(&mut w, 0, 0.01);
    assert!(w.units[t].burning > before, "alight arrow did not kindle");
}

#[test]
fn non_alight_arrow_hit_does_not_kindle() {
    let (mut w, i, t) = world_with("Archer");
    w.units[i].kindled = false;
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().unwrap();
    fire(&mut w, i, t, &p, 1.0);
    w.projectiles[0].life = 0.0;
    w.projectiles[0].pos = w.units[t].pos;
    w.projectiles[0].vel = Vec2 { x: 0.0, y: 0.0 };
    let before_burn = w.units[t].burning;
    let before_kindled = w.units[t].kindled;
    projectile_arrow::step(&mut w, 0, 0.01);
    assert_eq!(w.units[t].burning, before_burn);
    assert_eq!(w.units[t].kindled, before_kindled);
}

#[test]
fn kindle_sets_kindled_true() {
    let mut w = World::new(200.0, 200.0, 1);
    let u = mk_unit(0, 0, index_of("Ant"), Vec2 { x: 50.0, y: 50.0 });
    w.units.push(u);
    let ok = fire::kindle(&mut w, 0, 4.0);
    assert!(ok);
    assert!(w.units[0].kindled);
}

#[test]
fn water_quench_clears_kindled() {
    let mut w = World::new(200.0, 200.0, 1);
    let u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 50.0, y: 50.0 });
    w.units.push(u);
    w.units[0].kindled = true;
    w.units[0].burning = 1.0;
    w.terrains.push(Terrain {
        kind: TerrainKind::Water,
        pos: Vec2 { x: 50.0, y: 50.0 },
        radius: 100.0,
        hp: 1.0,
        shape: Shape::Circle,
        afloat: false,
    });
    w.rebuild_water();
    water_life::tick(&mut w, 0.1);
    assert!(!w.units[0].kindled);
}
