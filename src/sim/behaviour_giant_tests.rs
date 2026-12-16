//! The Giant's three carried behaviours, each driven through `Battle::tick`:
//! it uproots a tree and uses it as a club, it hurls a light body, and its
//! stomp hurts a body underfoot.
//!
//! The extracted machine is `c3e6031.pretty.js:21431-21973`: sub-state `7`/`H`
//! walks at a tree and hoists it, `N` grabs and swallows a light victim, and
//! the wind-up `P`/`I` lands the stomp 0.3 s before its timer.

use crate::sim::battle::Battle;
use crate::sim::defs;
use crate::sim::giant_swing::{CLUB_DAMAGE, SWING_REACH};
use crate::sim::state;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;
/// The tree scan fires on a 30-tick cadence under a per-unit hash
/// (`c3e6031.pretty.js:21572-21577`); 20 s leaves room for the walk and hoist.
const TREE_TICKS: u32 = 1200;
/// One swing delay plus margin (`SWING_DELAY` is 0.09 s).
const SWING_TICKS: u32 = 40;
/// The stomp wind-up is 0.7 s (`c3e6031.pretty.js:21348`).
const STOMP_TICKS: u32 = 40;

fn giant_battle(seed: u64) -> Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    let mut g = mk_unit(0, 0, defs::index_of("Giant"), Vec2 { x: 300.0, y: 300.0 });
    g.next_think = u64::MAX;
    b.world.units.push(g);
    b
}

fn engaged(b: &mut Battle, victim: Vec2, brush: &str, hp: f32) -> usize {
    let i = b.world.units.len();
    let mut v = mk_unit(i as u32, 1, defs::index_of(brush), victim);
    v.hp = hp;
    v.max_hp = hp;
    v.stun = 1e9;
    v.next_think = u64::MAX;
    b.world.units.push(v);
    b.world.units[0].state = state::ENGAGE;
    b.world.units[0].state_time = 1.0;
    b.world.units[0].target = Some(i);
    b.world.units[0].react_target = Some(i);
    b.world.units[0].react = 0.0;
    b.world.units[0].facing = 0.0;
    i
}

#[test]
fn an_uprooted_tree_turns_the_giant_into_a_club_swinger() {
    let mut b = giant_battle(7);
    b.world.terrains.push(crate::sim::world::mk_terrain(
        TerrainKind::Tree,
        Vec2 { x: 340.0, y: 300.0 },
        5.5,
    ));
    let mut carried = false;
    for _ in 0..TREE_TICKS {
        b.tick(DT);
        if b.world.units[0].giant.role == 1 {
            carried = true;
            break;
        }
    }
    assert!(carried, "the Giant never uprooted the tree");
    assert!(
        b.world.terrains.iter().all(|t| t.kind != TerrainKind::Tree),
        "the uprooted tree stayed in the world"
    );
    // A second Giant stands where only the club's extra 10 px reaches, and is
    // heavy enough that the hurl branch cannot take it.
    let other = defs::UNIT_DEFS[defs::index_of("Giant")].radius;
    // Re-recorded 2026-12-16 for the AI reach fix: the old +5 sat outside the
    // new `1.1*reach+6` disengage (63.2). +2 keeps the victim beyond the bare
    // swing's 60 px yet inside the club's 70 px, so this still tests club-only reach.
    let gap = b.world.units[0].radius + other + SWING_REACH + 2.0;
    let at = Vec2 {
        x: b.world.units[0].pos.x + gap,
        y: b.world.units[0].pos.y,
    };
    let victim = engaged(&mut b, at, "Giant", 1e6);
    b.world.units[0].cooldown = 0.0;
    for _ in 0..SWING_TICKS {
        b.tick(DT);
        if b.world.units[victim].hp < 1e6 {
            break;
        }
    }
    let lost = 1e6 - b.world.units[victim].hp;
    assert!(
        lost > 100.0,
        "the club swing did {lost}, not the 75 x {CLUB_DAMAGE} club blow"
    );
}

#[test]
fn a_light_victim_is_hurled_on_an_arc_then_swallowed() {
    let mut b = giant_battle(3);
    b.world.units[0].hp = 1500.0;
    let victim = engaged(&mut b, Vec2 { x: 330.0, y: 300.0 }, "Soldier", 1e6);

    let mut grabbed = false;
    let mut peak = 0.0f32;
    for _ in 0..3000 {
        b.tick(DT);
        peak = peak.max(b.world.units[victim].z);
        if b.world.units[0].giant.held == Some(victim) {
            grabbed = true;
        }
        if grabbed && !b.world.units[victim].alive {
            break;
        }
    }
    assert!(grabbed, "the Giant never grabbed the light victim");
    assert!(
        peak > 20.0,
        "the hurl's arc only reached {peak} px, not the extracted rise"
    );
    assert!(
        !b.world.units[victim].alive,
        "the Giant released the victim instead of swallowing it"
    );
    assert!(
        b.world.units[victim].corpse.eaten,
        "the swallowed body is not marked eaten"
    );
    assert!(
        b.world.units[0].hp > 1500.0,
        "the meal did not heal the Giant"
    );
}

#[test]
fn a_stomp_hurts_the_body_underfoot_once() {
    let mut b = giant_battle(11);
    let rat = engaged(&mut b, Vec2 { x: 312.0, y: 300.0 }, "Rat", 1e6);
    let blasts = b.world.blasts.written();
    for _ in 0..STOMP_TICKS {
        b.tick(DT);
        if b.world.units[rat].hp < 1e6 {
            break;
        }
    }
    let lost = 1e6 - b.world.units[rat].hp;
    assert!(
        (lost - crate::sim::stomp::STOMP_DAMAGE).abs() < 1.0,
        "the stomp did {lost}, not the extracted 55"
    );
    assert_eq!(
        b.world.blasts.written(),
        blasts + 1,
        "one wind-up published more than one blast"
    );
    let e = b.world.blasts.get(blasts).expect("no blast request");
    assert_eq!(e.kind, 3, "the stomp's ring is a kind-3 blast");
}
