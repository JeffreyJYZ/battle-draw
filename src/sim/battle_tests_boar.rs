//! The Boar's water heal in play (`c3e6031.pretty.js:893-906`): only in wet,
//! unfrozen water shallower than 0.75, and with a Dust puff every 30 ticks.

use super::*;
use crate::sim::terrain::TerrainKind;
use crate::sim::terrain_mask::{DEEP_LEVEL, WET_LEVEL};
use crate::sim::world::{mk_terrain, mk_unit};

/// A battle with one pond of `radius` at (400, 360) and a stunned Boar at
/// `p` at half HP.
fn boar_at(p: Vec2, radius: f32, seed: u64) -> battle::Battle {
    let mut b = battle::Battle::new_normal(&Drawing::default(), &Drawing::default(), seed);
    b.started = true;
    b.world.terrains.push(mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 400.0, y: 360.0 },
        radius,
    ));
    b.world.rebuild_water();
    let mut u = mk_unit(0, 0, defs::index_of("Boar"), p);
    u.hp = u.max_hp * 0.5;
    // Stunned: it stays put instead of walking out of the pond.
    u.stun = 1e3;
    b.world.units.push(u);
    b
}

/// A point along +x from the pond's middle whose level is wet but not deep.
fn shallow(b: &battle::Battle) -> Vec2 {
    (0..80)
        .map(|k| Vec2 {
            x: 400.0 + k as f32,
            y: 360.0,
        })
        .find(|&p| {
            let d = b.world.depth_at(p);
            (WET_LEVEL..DEEP_LEVEL).contains(&d)
        })
        .expect("no shallow wet band")
}

fn run(b: &mut battle::Battle, n: usize) {
    for _ in 0..n {
        b.tick(1.0 / 60.0);
    }
}

#[test]
fn a_boar_heals_only_in_shallow_unfrozen_water_and_puffs_on_cadence() {
    // Shallow water: it heals, and the 30-tick cadence raises a Dust puff.
    let mut probe = boar_at(Vec2 { x: 0.0, y: 0.0 }, 60.0, 3);
    let p = shallow(&probe);
    probe.world.units[0].pos = p;
    let hp0 = probe.world.units[0].hp;
    let cursor = probe.world.dust.written();
    run(&mut probe, 31);
    assert!(
        probe.world.units[0].hp > hp0,
        "a Boar in shallow water did not heal"
    );
    let puff = probe.world.dust.get(cursor).expect("no heal puff");
    assert_eq!(puff.kind, crate::sim::dust::DustKind::Dust);
    assert!((puff.size - 0.6).abs() < 1e-6);

    // Deep water: the 0.75 gate holds it shut.
    let mut deep = boar_at(Vec2 { x: 400.0, y: 360.0 }, 60.0, 3);
    assert!(deep.world.depth_at(Vec2 { x: 400.0, y: 360.0 }) >= DEEP_LEVEL);
    let hp0 = deep.world.units[0].hp;
    run(&mut deep, 31);
    assert_eq!(deep.world.units[0].hp, hp0, "a Boar healed in deep water");

    // The same shallow spot under a live ice sheet is frozen: no heal.
    let mut frozen = boar_at(p, 60.0, 3);
    frozen
        .world
        .terrains
        .push(mk_terrain(TerrainKind::Ice, p, 16.0));
    frozen.world.rebuild_water();
    let hp0 = frozen.world.units[0].hp;
    run(&mut frozen, 31);
    assert_eq!(frozen.world.units[0].hp, hp0, "a Boar healed on ice");
}
