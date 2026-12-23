//! Bundle phase-order pins for one battle tick (`c3e6031.pretty.js:6829-6845`):
//! `groups.update` runs before every system, `strategy` before `formation`,
//! `formation` before `perception`, and the brain's `reportContact` /
//! `markEngaged` writes are consumed by the next tick's cohort pass.

use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::sim::world::{Cohort, World, mk_unit};
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;

fn battle() -> Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, 1);
    b.started = true;
    b
}

fn roman(w: &mut World, at: Vec2) -> usize {
    let i = w.units.len();
    w.units.push(mk_unit(i as u32, 0, index_of("Roman"), at));
    w.units[i].cohort = 0;
    i
}

fn foe(w: &mut World, at: Vec2) -> usize {
    let i = w.units.len();
    w.units.push(mk_unit(i as u32, 1, index_of("Soldier"), at));
    i
}

fn cohort(w: &mut World) {
    w.cohorts.push(Cohort {
        joined: 1,
        size: 1,
        faction: 0,
        front: 0.0,
        files: 1,
        laid_out: 1,
        ..Cohort::default()
    });
}

#[test]
fn groups_update_runs_before_unit_movement() {
    let mut b = battle();
    let i = roman(&mut b.world, Vec2 { x: 100.0, y: 100.0 });
    cohort(&mut b.world);
    b.world.units[i].stun = 1.0;
    b.world.units[i].vel = Vec2 { x: 60.0, y: 0.0 };
    b.tick(DT);
    assert!(b.world.units[i].pos.x > 100.0, "the unit did not move");
    assert_eq!(
        b.world.cohorts[0].cx, 100.0,
        "the centroid came from the moved position, so groups.update ran late"
    );
}

#[test]
fn contact_is_reported_in_perception_before_movement() {
    let mut b = battle();
    let i = roman(&mut b.world, Vec2 { x: 100.0, y: 100.0 });
    cohort(&mut b.world);
    b.world.units[i].next_think = 0;
    let t = foe(&mut b.world, Vec2 { x: 150.0, y: 100.0 });
    b.world.units[t].stun = 1.0;
    b.world.units[t].vel = Vec2 { x: 60.0, y: 0.0 };
    b.tick(DT);
    assert!(b.world.units[t].pos.x > 150.0, "the target did not move");
    assert_eq!(
        b.world.cohorts[0].contact_x, 150.0,
        "contact was reported after the target moved, so it ran outside perception"
    );
    assert_eq!(b.world.cohorts[0].contact_age, 0.0);
}

#[test]
fn wheel_reads_the_previous_contact_not_this_ticks_report() {
    let mut b = battle();
    let i = roman(&mut b.world, Vec2 { x: 100.0, y: 100.0 });
    cohort(&mut b.world);
    b.world.cohorts[0].contact_x = 10.0;
    b.world.cohorts[0].contact_y = 0.0;
    b.world.cohorts[0].contact_age = 0.0;
    b.world.units[i].next_think = 0;
    foe(&mut b.world, Vec2 { x: 150.0, y: 100.0 });
    b.tick(DT);
    assert_eq!(b.world.cohorts[0].contact_x, 150.0, "no fresh report");
    assert_eq!(
        b.world.cohorts[0].obj_x, 10.0,
        "the wheel saw this tick's contact, so formation ran after perception"
    );
}

#[test]
fn charge_release_reads_the_previous_contact_age_and_in_contact() {
    let mut b = battle();
    let i = roman(&mut b.world, Vec2 { x: 100.0, y: 100.0 });
    cohort(&mut b.world);
    b.world.cohorts[0].charging = true;
    b.world.cohorts[0].contact_age = 3.5;
    b.world.units[i].next_think = 0;
    foe(&mut b.world, Vec2 { x: 200.0, y: 100.0 });
    b.tick(DT);
    assert!(
        !b.world.cohorts[0].charging,
        "the release saw the fresh report, so formation ran after perception"
    );
}

#[test]
fn engagement_marks_are_consumed_by_the_next_tick() {
    let mut b = battle();
    let i = roman(&mut b.world, Vec2 { x: 100.0, y: 100.0 });
    cohort(&mut b.world);
    b.world.units[i].next_think = 0;
    b.world.units[i].react_time = 0.0;
    let t = foe(&mut b.world, Vec2 { x: 130.0, y: 100.0 });
    b.world.units[t].stun = 1.0;
    b.tick(DT);
    assert_eq!(b.world.cohorts[0].contact_now, 1, "the brain did not mark");
    assert!(
        !b.world.cohorts[0].in_contact,
        "inContact was published in the tick that marked it"
    );
    b.tick(DT);
    assert!(
        b.world.cohorts[0].in_contact,
        "the next groups.update did not consume the mark"
    );
}

fn marching_battle(laid_out: u32, slot: (f32, f32)) -> Battle {
    let mut b = battle();
    let i = roman(&mut b.world, Vec2 { x: 100.0, y: 100.0 });
    cohort(&mut b.world);
    let c = &mut b.world.cohorts[0];
    c.laid_out = laid_out;
    c.contact_x = 400.0;
    c.contact_y = 100.0;
    c.contact_age = 0.0;
    b.world.units[i].slot_x = slot.0;
    b.world.units[i].slot_y = slot.1;
    b.world.units[i].next_think = 999;
    b.world.tick = 11;
    b.world.time = 1.0;
    b
}

#[test]
fn formation_relayout_mutates_slots_before_movement() {
    // A relayout triggers on tick 12 (`tick % 12 == g % 12`, `:5915`). Both
    // worlds start identical except the stale slot; A lays out this tick, B
    // already has the laid-out slot. If the layout ran after the unit loop, A
    // would steer with the stale slot and end elsewhere.
    let mut a = marching_battle(2, (50.0, -30.0));
    let mut b = marching_battle(1, (0.0, 0.0));
    a.tick(DT);
    b.tick(DT);
    assert_eq!(a.world.units[0].slot_x, 0.0, "layout did not run this tick");
    assert_eq!(a.world.units[0].slot_y, 0.0, "layout did not run this tick");
    assert!(
        a.world.units[0].pos.x > 100.0,
        "the roman did not march this tick"
    );
    assert_eq!(
        a.world.units[0].pos.x.to_bits(),
        b.world.units[0].pos.x.to_bits(),
        "movement steered with the stale slot, so layout ran late"
    );
    assert_eq!(
        a.world.units[0].pos.y.to_bits(),
        b.world.units[0].pos.y.to_bits(),
        "movement steered with the stale slot, so layout ran late"
    );
}
