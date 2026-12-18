//! The Giant's tree carry, hoist and throw, driven through a real `Battle::tick`
//! (`c3e6031.pretty.js:21431-21464`, `:21572-21609`, `:21924-21973`,
//! `:11392-11422`).

use super::*;
use crate::sim::fmath::Det;
use crate::sim::giant_attack::{PHASE_HOIST, PHASE_NONE};
use crate::sim::terrain::TerrainKind;
use crate::sim::world::mk_unit;

const DT: f32 = 1.0 / 60.0;

fn giant_only(seed: u64) -> battle::Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    let mut g = mk_unit(0, 0, defs::index_of("Giant"), Vec2 { x: 300.0, y: 300.0 });
    g.next_think = u64::MAX;
    b.world.units.push(g);
    b
}

fn tree_at(b: &mut battle::Battle, x: f32, y: f32) {
    b.world
        .terrains
        .push(world::mk_terrain(TerrainKind::Tree, Vec2 { x, y }, 5.5));
}

fn dist_to(b: &battle::Battle, x: f32, y: f32) -> f32 {
    let p = b.world.units[0].pos;
    (p.x - x).det_hypot(p.y - y)
}

#[test]
fn a_giant_uproots_a_near_tree_into_its_club() {
    let mut b = giant_only(7);
    tree_at(&mut b, 340.0, 300.0);
    let before = dist_to(&b, 340.0, 300.0);
    let mut carried = None;
    for tick in 0..1200 {
        b.tick(DT);
        if b.world.units[0].giant.role == 1 {
            carried = Some(tick);
            break;
        }
    }
    let tick = carried.expect("the Giant never uprooted the tree");
    // The search only fires on its 30-tick cadence under the hash gate
    // (`:21572-21577`); for unit 0 the first hit is tick 450.
    assert!(
        tick >= 450,
        "carried at tick {tick}, before the scan could fire"
    );
    assert!(
        b.world.terrains.iter().all(|t| t.kind != TerrainKind::Tree),
        "the uprooted tree stayed in the world"
    );
    let after = dist_to(&b, 340.0, 300.0);
    // It walked at the tree until the 6 px gap (`:21940`): radius 19 + trunk 5.5.
    assert!(
        after <= 19.0 + 5.5 + 6.0 + 0.5,
        "stopped {after} px from the tree"
    );
    assert!(after < before, "walked {before} -> {after}");
    // Carrying widens its measured melee (`:21633-21636`): 8 px on the engage
    // range, and the club hits at all.
    let bare = mk_unit(9, 0, defs::index_of("Giant"), Vec2 { x: 0.0, y: 0.0 });
    let armed = &b.world.units[0];
    assert!(
        (crate::sim::step::engage_range(armed) - crate::sim::step::engage_range(&bare) - 8.0).abs()
            < 1e-4
    );
}

#[test]
fn an_interrupted_hoist_leaves_no_club() {
    let mut b = giant_only(7);
    tree_at(&mut b, 340.0, 300.0);
    let mut hoisting = false;
    for _ in 0..1200 {
        b.tick(DT);
        if b.world.units[0].giant.phase == PHASE_HOIST {
            hoisting = true;
            break;
        }
    }
    assert!(hoisting, "the Giant never began its hoist");
    // The tree dies in the Giant's hands: `$` sees `hp[e] <= 0` and clears.
    b.world.terrains[0].hp = 0.0;
    b.tick(DT);
    assert_eq!(b.world.units[0].giant.phase, PHASE_NONE);
    assert_eq!(b.world.units[0].giant.role, 0);
    assert!(b.world.units[0].giant.held.is_none());
    assert_eq!(b.world.terrains.len(), 1, "the dead tree was freed");
}

fn giant_fight(seed: u64) -> battle::Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    let mut g = mk_unit(0, 0, defs::index_of("Giant"), Vec2 { x: 300.0, y: 300.0 });
    g.state = state::ENGAGE;
    g.state_time = 1.0;
    g.target = Some(1);
    g.react_target = Some(1);
    g.react = 0.0;
    g.next_think = u64::MAX;
    // It never swings: the throw branch is what this test isolates.
    g.cooldown = 1e9;
    // Already due, so the search opens on the first tick rather than after the
    // bundle's spawn delay (`:21419`).
    g.giant.next_throw = -1.0;
    b.world.units.push(g);
    let mut target = mk_unit(1, 1, defs::index_of("Soldier"), Vec2 { x: 460.0, y: 300.0 });
    target.hp = 1e6;
    target.max_hp = 1e6;
    target.stun = 1e9;
    target.next_think = u64::MAX;
    b.world.units.push(target);
    let mut ammo = mk_unit(2, 1, defs::index_of("Soldier"), Vec2 { x: 380.0, y: 300.0 });
    ammo.hp = 1e6;
    ammo.max_hp = 1e6;
    ammo.stun = 1e9;
    ammo.next_think = u64::MAX;
    b.world.units.push(ammo);
    b
}

#[test]
fn a_giant_throws_a_grabbed_body_on_the_extracted_arc() {
    let mut b = giant_fight(3);
    let mut grabbed = false;
    for _ in 0..1800 {
        b.tick(DT);
        if b.world.units[0].giant.held == Some(2) && b.world.units[2].hurled {
            grabbed = true;
            break;
        }
    }
    assert!(grabbed, "the Giant never grabbed the throwable body");
    let mut peak = 0.0f32;
    let mut flew = false;
    for _ in 0..240 {
        b.tick(DT);
        peak = peak.max(b.world.units[2].z);
        flew |= b.world.units[2].vz != 0.0 || b.world.units[2].z > 1.0;
        if flew && !b.world.units[2].airborne() {
            break;
        }
    }
    assert!(flew, "the held body never launched");
    assert!(peak > 5.0, "the arc only reached {peak} px");
    assert!(
        b.world.units[2].vel.x > 0.0,
        "the body was thrown away from the target"
    );
    assert!(
        b.world.units[1].hp < 1e6,
        "the landing dealt no damage to what it hit"
    );
    assert!(b.world.units[0].giant.fired_at > 0.0);
}

/// `c3:21441`: the release emits `Throw` at magnitude 2, while grabbing and
/// carrying the body are silent. No other unit in this fight can fire.
#[test]
fn a_giant_throw_queues_one_throw_at_size_two() {
    let mut b = giant_fight(3);
    let start = b.world.sounds.written();
    let mut threw = false;
    for _ in 0..2400 {
        b.tick(DT);
        if (start..b.world.sounds.written())
            .any(|s| b.world.sounds.kind_name(s).as_deref() == Some("Throw"))
        {
            threw = true;
            break;
        }
    }
    assert!(threw, "the Giant's throw queued no Throw sound");
    let sizes: Vec<f32> = (start..b.world.sounds.written())
        .filter(|&s| b.world.sounds.kind_name(s).as_deref() == Some("Throw"))
        .filter_map(|s| b.world.sounds.size(s))
        .collect();
    assert_eq!(sizes.len(), 1, "expected one Throw, got {sizes:?}");
    assert!((sizes[0] - 2.0).abs() < 1e-6, "Throw size {}", sizes[0]);
}
