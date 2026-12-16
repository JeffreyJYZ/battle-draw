//! What the Giant's tree club changes in a blow (`c3e6031.pretty.js:21509-21567`):
//! the reach and damage multiplier `role > 0` carries, and the crowd bench.

use super::*;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::mk_unit;

const DT: f32 = 1.0 / 60.0;

fn club_fight(role: u8, dx: f32) -> battle::Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, 11);
    b.started = true;
    let mut g = mk_unit(0, 0, defs::index_of("Giant"), Vec2 { x: 300.0, y: 300.0 });
    g.state = state::ENGAGE;
    g.state_time = 1.0;
    g.target = Some(1);
    g.react_target = Some(1);
    g.react = 0.0;
    g.next_think = u64::MAX;
    g.facing = 0.0;
    g.giant.role = role;
    b.world.units.push(g);
    // A heavy victim so the 20% grab-and-eat branch cannot take it (`:21768`).
    let mut v = mk_unit(
        1,
        1,
        defs::index_of("Cavalry"),
        Vec2 {
            x: 300.0 + dx,
            y: 300.0,
        },
    );
    v.hp = 1e6;
    v.max_hp = 1e6;
    v.stun = 1e9;
    v.next_think = u64::MAX;
    b.world.units.push(v);
    b
}

#[test]
fn a_tree_club_hits_harder_and_reaches_farther() {
    let loss = |role: u8, dx: f32| {
        let mut b = club_fight(role, dx);
        for _ in 0..40 {
            b.tick(DT);
        }
        1e6 - b.world.units[1].hp
    };
    let near_bare = loss(0, 40.0);
    let near_club = loss(1, 40.0);
    assert!(near_bare > 0.0, "the bare Giant never landed its swing");
    assert!(
        (near_club / near_bare - 1.6).abs() < 0.05,
        "club {near_club} vs bare {near_bare}"
    );
    // Re-recorded 2026-12-16 for the motion fix: the Giant now accelerates at
    // its full 220 px/s² and closes about 10 px before the 0.09 s swing, so the
    // old 55 px fixture let the bare swing land too. Measured: bare lands up to
    // 70 px and club up to 80 px. At 78 px the bare reach (22 + both radii)
    // misses and the club (32 + both) still lands.
    assert_eq!(loss(0, 78.0), 0.0);
    assert!(loss(1, 78.0) > 0.0, "the club did not reach 78 px");
}

#[test]
#[ignore]
fn bench_giant_tree_1000() {
    use std::time::Instant;
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, 1);
    let giant = defs::index_of("Giant");
    for i in 0..1000u32 {
        let mut u = mk_unit(
            i,
            if i % 2 == 0 { 0 } else { 1 },
            giant,
            Vec2 {
                x: (i as f32) * 1.01 % 1280.0,
                y: (i as f32) * 0.61 % 720.0,
            },
        );
        u.id = i;
        b.world.units.push(u);
    }
    for k in 0..1000u32 {
        b.world.terrains.push(world::mk_terrain(
            TerrainKind::Tree,
            Vec2 {
                x: 40.0 + (k as f32) * 1.2 % 1200.0,
                y: 30.0 + (k as f32) * 0.7 % 680.0,
            },
            5.5,
        ));
    }
    let t = Instant::now();
    for _ in 0..300 {
        b.tick_force(DT);
    }
    let carried = b.world.units.iter().filter(|u| u.giant.role > 0).count();
    println!(
        "BENCH GIANT TREE 1000x300: {:?} ({carried} carrying)",
        t.elapsed()
    );
}
