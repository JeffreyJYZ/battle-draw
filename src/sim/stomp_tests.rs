//! The Giant's stomp: reach, damage split, dust, trample and the ice harm.

use super::*;
use crate::sim::defs::index_of;
use crate::sim::hill;
use crate::sim::world::mk_unit;

fn giant(x: f32, y: f32) -> World {
    let mut w = World::new(600.0, 600.0, 1);
    w.units
        .push(mk_unit(0, 0, index_of("Giant"), Vec2 { x, y }));
    w
}

#[test]
fn the_stomp_lands_ahead_of_the_giant() {
    let mut w = giant(100.0, 100.0);
    w.units[0].facing = 0.0;
    let r = w.units[0].radius;
    let p = point(&w, 0);
    assert!((p.x - (100.0 + r * 0.7)).abs() < 1e-5);
    assert!((p.y - 100.0).abs() < 1e-5);
    // Turned down the screen, the cross offset is the 0.25 one.
    w.units[0].facing = std::f32::consts::FRAC_PI_2;
    let p = point(&w, 0);
    assert!((p.x - 100.0).abs() < 1e-4);
    assert!((p.y - (100.0 + r * 0.25)).abs() < 1e-4);
}

#[test]
fn a_stomp_hits_every_enemy_in_reach_and_skips_allies() {
    let mut w = giant(100.0, 100.0);
    w.units[0].facing = 0.0;
    let at = point(&w, 0);
    // Two enemies either side of the stomp point, one ally on top of it.
    for (id, team, dx) in [(1u32, 1u8, 0.0f32), (2, 1, 6.0), (3, 0, 2.0)] {
        let mut u = mk_unit(
            id,
            team,
            index_of("Soldier"),
            Vec2 {
                x: at.x + dx,
                y: at.y,
            },
        );
        // Enough to survive one stomp, so the push is observable.
        u.hp = 500.0;
        u.max_hp = 500.0;
        w.units.push(u);
    }
    let before: Vec<f32> = w.units.iter().map(|u| u.hp).collect();
    let hit = stomp(&mut w, 0);
    assert_eq!(hit, 2, "the two enemies, not the ally");
    assert!((before[1] - w.units[1].hp - STOMP_DAMAGE).abs() < 1e-3);
    assert!((before[2] - w.units[2].hp - STOMP_DAMAGE).abs() < 1e-3);
    assert_eq!(before[3], w.units[3].hp, "the ally was hit");
    // The survivor is pushed away from the stomp point and stunned.
    assert!(w.units[2].vel.x > 0.0, "no push away from the point");
    assert!(w.units[2].stun >= STOMP_STUN);
}

#[test]
fn a_hill_takes_the_harder_stomp() {
    let mut w = giant(100.0, 100.0);
    w.units[0].facing = 0.0;
    let at = point(&w, 0);
    let h = hill::spawn_hill(&mut w, at, 1, 0);
    let before = w.units[h].hp;
    stomp(&mut w, 0);
    assert!((before - w.units[h].hp - STOMP_HILL_DAMAGE).abs() < 1e-3);
}

#[test]
fn a_stomp_raises_one_dust_and_a_trample() {
    let mut w = giant(100.0, 100.0);
    w.units[0].facing = 0.0;
    let cur = w.sounds.written();
    stomp(&mut w, 0);
    assert_eq!(w.dust.written(), 1);
    let d = w.dust.get(0).expect("no dust");
    assert_eq!(d.size, 1.6);
    assert_eq!((d.x, d.y), (point(&w, 0).x, point(&w, 0).y));
    let mut heard = Vec::new();
    for seq in cur..w.sounds.written() {
        heard.push((w.sounds.kind_name(seq), w.sounds.size(seq)));
    }
    assert!(
        heard
            .iter()
            .any(|(k, s)| k.as_deref() == Some("Trample") && *s == Some(STOMP_TRAMPLE)),
        "no Trample 1.6: {heard:?}"
    );
}

#[test]
fn a_stomp_cracks_the_ice_it_lands_on() {
    let mut w = giant(100.0, 100.0);
    w.units[0].facing = 0.0;
    let at = point(&w, 0);
    w.terrains.push(crate::sim::world::mk_terrain(
        crate::sim::terrain::TerrainKind::Ice,
        at,
        60.0,
    ));
    w.rebuild_water();
    let before = w.ice.hp_at(at);
    stomp(&mut w, 0);
    assert!(w.ice.hp_at(at) < before, "the stomp left the ice whole");
}

#[test]
fn only_a_giant_stomps() {
    let mut w = World::new(600.0, 600.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Soldier"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    assert_eq!(stomp(&mut w, 0), 0);
    assert_eq!(w.dust.written(), 0);
}
