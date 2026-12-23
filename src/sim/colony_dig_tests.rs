//! Production-path proofs for the Digging pour (`c3e6031.pretty.js:4678-4686`)
//! and the `he` aim helper (`:4743-4753`).

use super::*;
use crate::sim::colony::Colony;
use crate::sim::colony_pour;
use crate::sim::fmath::Det;
use crate::sim::hill;
use crate::sim::world::World;

fn setup() -> (World, Colony, usize) {
    let mut w = World::new(1280.0, 720.0, 7);
    w.time = 10.0;
    let hill_i = hill::spawn_hill(&mut w, Vec2 { x: 400.0, y: 300.0 }, 0, 1);
    let mut c = Colony::new(0, Vec2 { x: 400.0, y: 300.0 });
    c.hill_unit = Some(hill_i);
    c.workers = 8;
    c.soldiers = 0;
    c.next_spawn = 0.0;
    (w, c, hill_i)
}

fn digger_ids(w: &World, c: &Colony) -> Vec<usize> {
    w.units
        .iter()
        .enumerate()
        .filter(|(_, u)| u.alive && u.sub_state == state::ANT_DIGGING && u.colony == c.spawning)
        .map(|(i, _)| i)
        .collect()
}

#[test]
fn the_trigger_pours_a_digger_in_the_bundle_draw_order() {
    let (mut w, mut c, hill_i) = setup();
    let indoors = c.workers + c.soldiers;
    let ring = HILL_RADIUS + HILL_RADIUS_PER_SIZE * w.units[hill_i].aim.x;
    let entrances = w.units[hill_i].aim.y.max(1.0);
    // Replay the bundle's draws on a clone: `rng.int(aimY)` (entrance), then
    // `he`'s angle, radius and timer, then the `nextOut` re-arm.
    let mut expect = w.rng.clone();
    let _entrance = (expect.next_f32() * entrances) as i32;
    let a = expect.next_f32() * std::f32::consts::TAU;
    let o = ring + DIG_AIM_INSET + DIG_AIM_SPAN * expect.next_f32();
    let timer = w.time + DIG_TIMER * expect.range(0.6, 1.4);
    let next = w.time + DIG_REARM * expect.range(0.6, 1.4);
    assert!(pour(&mut w, &mut c, indoors), "the trigger refused");
    let ids = digger_ids(&w, &c);
    assert_eq!(ids.len(), 1);
    let u = &w.units[ids[0]];
    assert_eq!(u.sub_state, state::ANT_DIGGING, "`he` stamps Digging");
    assert_eq!(u.aim.x, c.hill.x + a.det_cos() * o);
    assert_eq!(u.aim.y, c.hill.y + a.det_sin() * o * DIG_AIM_SQUASH);
    assert_eq!(u.forage_timer, timer, "Yt.f = 3 times the timer range");
    assert_eq!(c.next_spawn, next, "0.6 times the re-arm range");
    assert_eq!(c.workers, 7, "le spends one worker");
    let mut got = w.rng.clone();
    for _ in 0..4 {
        assert_eq!(got.next_u64(), expect.next_u64(), "rng stream diverged");
    }
}

#[test]
fn the_trigger_needs_growth_room_and_a_digger_slot() {
    let (mut w, mut c, hill_i) = setup();
    // h = min(3, 8 / 8) = 1: at the stored size there is no growth room.
    w.units[hill_i].aim.x = 1.0;
    assert!(!pour(&mut w, &mut c, 8));
    w.units[hill_i].aim.x = 0.98;
    assert!(pour(&mut w, &mut c, 8), "one pour at 0.98 + 0.01 < 1");
    // Three diggers is the cap (`Zt[e] < 3`).
    let indoors = c.workers + c.soldiers;
    for _ in 0..2 {
        c.next_spawn = 0.0;
        w.units[hill_i].aim.x = 0.0;
        assert!(pour(&mut w, &mut c, indoors));
    }
    assert_eq!(digger_ids(&w, &c).len(), DIGGER_CAP as usize);
    c.next_spawn = 0.0;
    assert!(!pour(&mut w, &mut c, indoors), "a fourth digger poured");
}

#[test]
fn the_trigger_stops_at_the_live_target() {
    let (mut w, mut c, _) = setup();
    // Two live ants and one indoors ant: A = min(15, 2 + 0) = 2, so Qt < A fails.
    c.workers = 1;
    for _ in 0..2 {
        ant::spawn_ant(&mut w, &mut c, false, state::ANT_DEFENDING);
    }
    assert_eq!(ant::live_ants(&w, &c), 2);
    assert!(!pour(&mut w, &mut c, 1));
    // The same colony pours once a slot frees up.
    w.units.last_mut().expect("ant").alive = false;
    w.units.last_mut().expect("ant").corpse.gone = true;
    assert!(pour(&mut w, &mut c, 1));
}

#[test]
fn the_pour_gate_needs_a_worker_and_a_hill() {
    let (mut w, mut c, _) = setup();
    c.workers = 0;
    let mut expect = w.rng.clone();
    let indoors = c.workers + c.soldiers;
    colony_pour::pour_forager(&mut w, &mut c, indoors);
    assert!(digger_ids(&w, &c).is_empty());
    assert_eq!(w.rng.next_u64(), expect.next_u64(), "the gate drew rng");
    // No hill: no digger either, the bundle's `n = col.hill[n]` only existing
    // for a settled colony.
    let (mut w, mut c, _) = setup();
    c.hill_unit = None;
    assert!(!pour(&mut w, &mut c, 8));
    assert!(digger_ids(&w, &c).is_empty());
}

#[test]
fn a_claimed_corpse_pours_before_a_digger() {
    let (mut w, mut c, _) = setup();
    let mut body = crate::sim::world::mk_unit(
        1,
        1,
        crate::sim::defs::index_of("Soldier"),
        Vec2 { x: 420.0, y: 300.0 },
    );
    body.alive = false;
    w.units.push(body);
    let indoors = c.workers + c.soldiers;
    colony_pour::pour_forager(&mut w, &mut c, indoors);
    assert!(digger_ids(&w, &c).is_empty(), "digging beat the corpse");
    assert!(
        w.units
            .iter()
            .any(|u| u.alive && u.sub_state == state::ANT_CARRYING),
        "the corpse arm did not pour"
    );
}

#[test]
fn a_forager_pour_is_unaffected_by_the_dug_source() {
    let (mut w, mut c, hill_i) = setup();
    // No growth room and no dug: the tail falls through to foraging.
    w.units[hill_i].aim.x = 3.0;
    let indoors = c.workers + c.soldiers;
    colony_pour::pour_forager(&mut w, &mut c, indoors);
    assert!(digger_ids(&w, &c).is_empty());
    assert!(
        w.units
            .iter()
            .any(|u| u.alive && u.sub_state == state::ANT_FORAGING)
    );
    assert_eq!(c.dug, 0.0);
}
