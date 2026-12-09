//! The plague, through `Battle::tick`: a carrier infects a neighbour, and the
//! infection expires at the length the extracted formula gives.
//!
//! Extracted at `c3e6031.pretty.js:12488-12530`: the timer drains, recovery sets
//! `plagueFree`, and the onset is `time - plagueAt >= 4`.

use crate::sim::battle::Battle;
use crate::sim::defs;
use crate::sim::plague;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;

fn battle(seed: u64) -> Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    b
}

/// A body that cannot be killed by the plague drain, so the timer is the only
/// thing the test measures.
fn tank(b: &mut Battle, x: f32, y: f32) -> usize {
    let i = b.world.units.len();
    let mut u = mk_unit(i as u32, 0, defs::index_of("Soldier"), Vec2 { x, y });
    u.hp = 1e6;
    u.max_hp = 1e6;
    b.world.units.push(u);
    i
}

#[test]
fn a_carrier_infects_the_neighbour_touching_it() {
    let mut b = battle(11);
    let sick = tank(&mut b, 200.0, 300.0);
    let well = tank(&mut b, 208.0, 300.0);
    assert!(
        plague::infect(&mut b.world, sick),
        "the first body never caught the plague"
    );
    for _ in 0..600 {
        b.tick(DT);
        if b.world.units[well].plague > 0.0 {
            break;
        }
    }
    assert!(
        b.world.units[well].plague > 0.0,
        "the neighbour standing inside the 3 px contact radius never caught it"
    );
    assert!(
        !b.world.units[well].plague_free,
        "the fresh infection was stamped as recovered"
    );
    assert!(
        b.world.units[sick].plague > 0.0,
        "the carrier lost its own infection"
    );
}

#[test]
fn the_infection_expires_at_the_extracted_length_and_leaves_its_host_immune() {
    let mut b = battle(5);
    let i = tank(&mut b, 200.0, 300.0);
    assert!(plague::infect(&mut b.world, i));
    let length = b.world.units[i].plague;
    assert!(
        (20.8..=35.2).contains(&length),
        "infection length {length} is outside 4 + 24 * [0.7, 1.3]"
    );
    let ticks = (length * 60.0).ceil() as u32;
    let mut recovered_at = None;
    for tick in 0..ticks + 30 {
        b.tick(DT);
        if b.world.units[i].plague_free {
            recovered_at = Some(tick as f32 / 60.0);
            break;
        }
    }
    let at = recovered_at.expect("the infection never expired");
    assert!(
        (at - length).abs() < 0.1,
        "recovered at {at} s, not the stamped {length} s"
    );
    assert_eq!(b.world.units[i].plague, 0.0, "a free body kept its timer");
    assert!(
        !plague::past_onset(&b.world, i),
        "a free body is past onset"
    );
    assert!(
        !plague::infect(&mut b.world, i),
        "a recovered body caught the plague again"
    );
}
