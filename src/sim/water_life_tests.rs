//! The water pass's live-body half, driven through `Battle::tick`: a burning
//! body hisses out, a drowned hill splashes, and a fast body's wake has a
//! sound. `wetAt` skips a body in the air or up a tree (`:12250-12256`).

use super::*;
use crate::sim::battle;
use crate::sim::defs;
use crate::sim::dust::DustEvent;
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

fn sounds(b: &battle::Battle, from: u64) -> Vec<String> {
    (from..b.world.sounds.written())
        .filter_map(|s| b.world.sounds.kind_name(s))
        .collect()
}

fn puffs(b: &battle::Battle, from: u64) -> Vec<DustEvent> {
    (from..b.world.dust.written())
        .filter_map(|s| b.world.dust.get(s))
        .collect()
}

#[test]
fn a_burning_body_on_water_steams() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = started(3);
    pond(&mut b, at);
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), at);
    u.stun = 10.0;
    u.burning = 10.0;
    u.hp = 1e4;
    u.max_hp = 1e4;
    b.world.units.push(u);
    let heard_from = b.world.sounds.written();
    let puff_from = b.world.dust.written();
    b.tick(1.0 / 60.0);
    assert_eq!(b.world.units[0].burning, 0.0, "the water did not quench it");
    let made = puffs(&b, puff_from);
    assert!(
        made.iter().any(|p| p.kind == DustKind::Steam),
        "no Steam puff: {made:?}"
    );
    assert!(
        sounds(&b, heard_from).iter().any(|s| s == "Steam"),
        "no Steam sound"
    );
    assert_eq!(b.world.steam.count(), 1, "no steam field puff");
}

#[test]
fn a_burning_body_on_dry_ground_keeps_burning() {
    let mut b = started(5);
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), Vec2 { x: 400.0, y: 360.0 });
    u.stun = 10.0;
    u.burning = 10.0;
    u.hp = 1e4;
    u.max_hp = 1e4;
    b.world.units.push(u);
    let heard_from = b.world.sounds.written();
    b.tick(1.0 / 60.0);
    assert!(b.world.units[0].burning > 0.0, "dry ground quenched it");
    assert!(
        !sounds(&b, heard_from).iter().any(|s| s == "Steam"),
        "a dry body hissed"
    );
    assert_eq!(b.world.steam.count(), 0, "a dry body steamed");
}

#[test]
fn a_hill_in_water_drowns_and_splashes_on_cadence() {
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
    let i = b.colonies[0].hill_unit.expect("no hill body");
    let at = b.world.units[i].pos;
    pond(&mut b, at);
    // The hill drowns when it is kindled (`c3e6031.pretty.js:870-883`).
    b.world.units[i].burning = 20.0;
    let hp0 = b.world.units[i].hp;
    let puff_from = b.world.dust.written();
    let mut splashed = false;
    for _ in 0..25 {
        b.tick(1.0 / 60.0);
        if puffs(&b, puff_from)
            .iter()
            .any(|p| p.kind == DustKind::Splash)
        {
            splashed = true;
            break;
        }
    }
    assert!(b.world.units[i].hp < hp0, "the water did no damage");
    assert!(splashed, "the hill never splashed on its cadence");
    assert!(
        b.world.units[i].burning == 0.0,
        "the hill kept its fire under water"
    );
}

/// Does a fast body over the pond raise a Splash sound? `kind` picks a Soldier,
/// one held in the air, or one up a tree.
fn wakes(seed: u64, airborne: bool, climbing: bool) -> bool {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = started(seed);
    pond(&mut b, at);
    let mut u = mk_unit(0, 0, defs::index_of("Soldier"), at);
    u.stun = 100.0;
    u.next_think = u64::MAX;
    u.hp = 1e4;
    u.max_hp = 1e4;
    if airborne {
        u.z = 1000.0;
    }
    if climbing {
        u.stance.climb = 1.0;
    }
    b.world.units.push(u);
    let from = b.world.sounds.written();
    for _ in 0..20 {
        b.world.units[0].vel = Vec2 { x: 60.0, y: 0.0 };
        b.tick(1.0 / 60.0);
        if sounds(&b, from).iter().any(|s| s == "Splash") {
            return true;
        }
    }
    false
}

#[test]
fn a_fast_body_wakes_with_its_sound() {
    assert!(wakes(19, false, false), "the wake was silent");
}

#[test]
fn an_airborne_body_does_not_wake() {
    assert!(!wakes(23, true, false), "a flyer woke the water");
}

#[test]
fn a_climbing_body_does_not_wake() {
    assert!(!wakes(29, false, true), "a climber woke the water");
}
