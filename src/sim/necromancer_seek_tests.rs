//! The Necromancer's role gate, hop and corpse walk, through `Battle::tick`.

use super::*;
use crate::sim::damage;
use crate::sim::defs::index_of;
use crate::sim::world::mk_unit;
use crate::types::Vec2;
use std::time::Instant;

use super::tests::{add, battle, kill, quiet, risen, run};

/// A hit closes the gate: nothing rises until 8 s of quiet have passed, with a
/// second faction still alive so the one-faction shortcut cannot open it.
#[test]
fn a_hit_holds_the_gate_until_the_quiet_window() {
    let mut b = battle();
    let n = add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let corpse = add(&mut b, 0, "Soldier", 220.0, 300.0);
    // Two living factions, both stunned so only the gate decides.
    let ally = add(&mut b, 0, "Soldier", 1000.0, 100.0);
    let foe = add(&mut b, 1, "Soldier", 1100.0, 600.0);
    b.world.units[ally].stun = 60.0;
    b.world.units[foe].stun = 60.0;
    kill(&mut b, corpse);
    damage::apply(&mut b.world, n, 1.0, ally as i32);
    run(&mut b, 90);
    assert_eq!(risen(&b), 0, "raised inside the 1.5 s grace");
    run(&mut b, 360);
    assert_eq!(risen(&b), 0, "raised before the 8 s window ran out");
    // 10 s: the gate opened at 8 s and the 1.2 s wind-up has finished.
    run(&mut b, 150);
    assert_eq!(risen(&b), 1, "never raised after the quiet window");
}

/// With one faction left the gate opens after the 1.5 s grace, not at 8 s.
#[test]
fn one_faction_left_opens_the_gate_after_the_grace() {
    let mut b = battle();
    add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let corpse = add(&mut b, 0, "Soldier", 220.0, 300.0);
    // A real blow, so the gate has a time to measure from.
    damage::apply(&mut b.world, corpse, 10_000.0, 0);
    run(&mut b, 80);
    assert_eq!(risen(&b), 0, "raised inside the 1.5 s grace");
    run(&mut b, 120);
    assert_eq!(risen(&b), 1, "the one-faction arm never opened");
}

/// A corpse beyond 120 px is hopped to: it lands 28 px short, spends the hop,
/// then raises once the wind-up ends.
#[test]
fn a_far_corpse_is_hopped_to_and_raised() {
    let mut b = battle();
    let n = add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let corpse = add(&mut b, 0, "Soldier", 600.0, 300.0);
    kill(&mut b, corpse);
    quiet(&mut b);
    run(&mut b, 1);
    assert!(
        (b.world.units[n].pos.x - (600.0 - HOP_GAP)).abs() < 1.0,
        "no hop"
    );
    assert!(b.world.time - b.world.units[n].necro.hop_start < HOP_COOLDOWN);
    run(&mut b, 80);
    assert_eq!(risen(&b), 1);
}

/// A corpse inside 120 px is never hopped to: the raise starts where it stands.
#[test]
fn a_close_corpse_is_not_hopped_to() {
    let mut b = battle();
    let n = add(&mut b, 0, "Necromancer", 500.0, 300.0);
    let corpse = add(&mut b, 0, "Soldier", 600.0, 300.0);
    kill(&mut b, corpse);
    quiet(&mut b);
    run(&mut b, 1);
    assert_eq!(b.world.units[n].pos.x, 500.0);
}

/// Beyond 320 px it walks to the corpse; once within that it raises.
#[test]
fn a_corpse_beyond_raising_range_is_walked_to() {
    let mut b = battle();
    let n = add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let corpse = add(&mut b, 0, "Soldier", 600.0, 300.0);
    kill(&mut b, corpse);
    quiet(&mut b);
    // Spend the hop so walking is the only way closer.
    b.world.units[n].necro.hop_start = 1.0;
    run(&mut b, 30);
    let x = b.world.units[n].pos.x;
    assert!(x > 200.0 && x < 280.0, "did not walk: x = {x}");
    run(&mut b, 170);
    assert!(b.world.units[n].pos.x > 250.0, "walk stopped short");
    assert_eq!(risen(&b), 1);
}

/// The extracted enemy-evade hop (`c3:18376-18395`): an enemy inside 150 px
/// makes the Necromancer hop 260 px away, spending the shared 6 s cooldown; an
/// enemy outside that trigger leaves it alone.
#[test]
fn an_enemy_nearby_hops_the_necromancer_away() {
    let mut b = battle();
    let n = add(&mut b, 0, "Necromancer", 640.0, 360.0);
    let foe = add(&mut b, 1, "Soldier", 840.0, 360.0);
    b.world.units[foe].stun = 1e6;
    b.world.units[n].morale = 100.0;
    run(&mut b, 1);
    // 200 px is outside the 150 px trigger, so only the away-steer moves it.
    assert_eq!(
        b.world.units[n].necro.hop_start, -6.0,
        "hopped with the enemy out of trigger range"
    );
    assert!(b.world.units[n].pos.x > 600.0, "it teleported anyway");

    // Close the enemy: the first direction away (260 px) is clear, so it hops
    // once the 0.4 s reaction pause on the fresh sighting is over.
    b.world.units[foe].pos.x = b.world.units[n].pos.x + 40.0;
    let x0 = b.world.units[n].pos.x;
    run(&mut b, 30);
    let p = b.world.units[n].pos;
    let reach = crate::sim::necromancer_consts::EVADE_DISTANCE;
    assert!(
        (p.x - (x0 - reach)).abs() < 1.0,
        "no evade hop: x = {} from {x0}",
        p.x
    );
    let t = b.world.units[n].necro.hop_start;
    assert!(t > 0.0, "the hop did not restamp hopStart");
    assert!(
        b.world.time - t < HOP_COOLDOWN,
        "hopStart is not the landing time"
    );
    assert_eq!(HOP_COOLDOWN, 6.0);
    // The cooldown holds: with the foe close again, one more tick is no hop.
    b.world.units[foe].pos.x = b.world.units[n].pos.x + 40.0;
    run(&mut b, 1);
    assert_eq!(b.world.units[n].necro.hop_start, t, "two hops in a row");
}

#[test]
#[ignore]
fn bench_necromancers() {
    let mut b = battle();
    let necro = index_of("Necromancer");
    let soldier = index_of("Soldier");
    for i in 0..100u32 {
        let u = mk_unit(
            i,
            0,
            necro,
            Vec2 {
                x: 100.0 + (i % 7) as f32 * 150.0,
                y: 100.0 + (i / 7) as f32 * 90.0,
            },
        );
        b.world.units.push(u);
    }
    for i in 0..400u32 {
        let mut u = mk_unit(
            100 + i,
            0,
            soldier,
            Vec2 {
                x: 80.0 + (i % 20) as f32 * 55.0,
                y: 80.0 + (i / 20) as f32 * 50.0,
            },
        );
        u.alive = false;
        u.hp = 0.0;
        b.world.units.push(u);
    }
    quiet(&mut b);
    let t = Instant::now();
    for _ in 0..600 {
        b.tick_force(1.0 / 60.0);
    }
    let secs = t.elapsed().as_secs_f32();
    eprintln!("bench_necromancers: {secs:.3}s");
    assert!(secs < 6.0, "bench took {secs}s");
}
