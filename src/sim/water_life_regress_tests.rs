use super::*;
use crate::sim::battle;
use crate::sim::defs;
use crate::sim::dust::DustEvent;
use crate::sim::water_life::HILL_DROWN_PER_SEC;
use crate::sim::world::{mk_terrain, mk_unit};
use crate::types::Drawing;

fn started(seed: u64) -> battle::Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    b
}
fn pond(b: &mut battle::Battle, at: Vec2) {
    b.world.terrains.push(mk_terrain(
        crate::sim::terrain::TerrainKind::Water,
        at,
        120.0,
    ));
    b.world.rebuild_water();
}
fn puffs(b: &battle::Battle, from: u64) -> Vec<DustEvent> {
    (from..b.world.dust.written())
        .filter_map(|s| b.world.dust.get(s))
        .collect()
}
fn hill_battle() -> (battle::Battle, usize) {
    let mut b = battle::Battle::new_normal(
        &Drawing {
            strokes: vec![crate::types::Stroke {
                points: vec![Vec2 { x: 200.0, y: 360.0 }, Vec2 { x: 260.0, y: 360.0 }],
                width: 14.0,
                brush: defs::index_of("Ant") as u32,
            }],
        },
        &Drawing::default(),
        11,
    );
    b.started = true;
    let i = b.colonies[0].hill_unit.unwrap();
    let at = b.world.units[i].pos;
    pond(&mut b, at);
    (b, i)
}

#[test]
fn wet_hill_nonburning_loses_hp() {
    let (mut b, i) = hill_battle();
    b.world.units[i].burning = 0.0;
    b.world.units[i].kindled = false;
    let hp0 = b.world.units[i].hp;
    let at = b.world.units[i].pos;
    let depth = b.world.depth_at(at);
    b.tick(1.0 / 60.0);
    let exp = HILL_DROWN_PER_SEC * depth.min(1.0) * (1.0 / 60.0);
    assert!((hp0 - b.world.units[i].hp - exp).abs() < 1e-3);
}

#[test]
fn dry_hill_no_damage() {
    let mut b = battle::Battle::new_normal(
        &Drawing {
            strokes: vec![crate::types::Stroke {
                points: vec![Vec2 { x: 200.0, y: 360.0 }, Vec2 { x: 260.0, y: 360.0 }],
                width: 14.0,
                brush: defs::index_of("Ant") as u32,
            }],
        },
        &Drawing::default(),
        11,
    );
    b.started = true;
    let i = b.colonies[0].hill_unit.unwrap();
    let hp0 = b.world.units[i].hp;
    b.tick(1.0 / 60.0);
    assert_eq!(b.world.units[i].hp, hp0);
}

#[test]
fn burning_kindled_quench_one_burn_puff() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = started(3);
    pond(&mut b, at);
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), at);
    u.stun = 10.0;
    u.burning = 10.0;
    u.kindled = true;
    u.hp = 1e4;
    u.max_hp = 1e4;
    let r = u.radius;
    b.world.units.push(u);
    let pf = b.world.dust.written();
    b.tick(1.0 / 60.0);
    let made = puffs(&b, pf);
    let burn = made
        .iter()
        .filter(|p| (p.size - (1.0 + r / 12.0)).abs() < 1e-4)
        .count();
    let kd = made.iter().filter(|p| (p.size - 0.8).abs() < 1e-4).count();
    assert_eq!(burn, 1);
    assert_eq!(kd, 1);
}

#[test]
fn kindled_only_one_08_puff() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = started(3);
    pond(&mut b, at);
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), at);
    u.stun = 10.0;
    u.kindled = true;
    u.hp = 1e4;
    u.max_hp = 1e4;
    b.world.units.push(u);
    let pf = b.world.dust.written();
    b.tick(1.0 / 60.0);
    let made = puffs(&b, pf);
    let kd = made.iter().filter(|p| (p.size - 0.8).abs() < 1e-4).count();
    assert_eq!(kd, 1);
}
