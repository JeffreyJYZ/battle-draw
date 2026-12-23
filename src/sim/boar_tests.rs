//! Boar init, `onDamaged` and Idle water seek through production paths
//! (`c3e6031.pretty.js:22538-22547`, `:22565-22580`, `:22717-22727`).

use super::{ROLE_FLANK, ROLE_MAIN};
use crate::sim::damage;
use crate::sim::defs::index_of;
use crate::sim::rng::Rng;
use crate::sim::state;
use crate::sim::step::step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

fn spawn(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

#[test]
fn init_draws_substate_timer_then_role_in_order() {
    // The extracted `init` order is `int(2)`, `range(0,3)`, `wander = heading`,
    // then the 0.35 role draw (`:22543-22546`). Replaying those four draws on a
    // fresh RNG proves the order: any other order yields different values.
    let seed = 12345;
    let mut w = World::new(1280.0, 720.0, seed);
    let i = spawn(&mut w, "Boar", 0, 100.0, 100.0);
    w.units[i].facing = 0.7;
    let mut r = Rng::new(seed);
    let sub = (r.next_f32() * 2.0) as u8;
    let timer = r.range(0.0, 3.0);
    let role = if r.next_f32() < 0.35 {
        ROLE_FLANK
    } else {
        ROLE_MAIN
    };
    super::init(&mut w, i);
    assert_eq!(w.units[i].sub_state, sub);
    assert_eq!(w.units[i].timer, timer);
    assert_eq!(w.units[i].boar.role, role);
    assert_eq!(w.units[i].wander, 0.7, "wander takes the heading");
}

#[test]
fn a_non_boar_draws_nothing_in_init() {
    let mut w = World::new(1280.0, 720.0, 3);
    spawn(&mut w, "Soldier", 0, 100.0, 100.0);
    let before = w.rng.next_u64();
    let mut w2 = World::new(1280.0, 720.0, 3);
    let j = spawn(&mut w2, "Soldier", 0, 100.0, 100.0);
    super::init(&mut w2, j);
    assert_eq!(w2.rng.next_u64(), before, "a Soldier's init spends no draw");
}

#[test]
fn damage_charges_a_boar_and_alarms_its_cohort() {
    let mut w = World::new(1280.0, 720.0, 1);
    w.join_cohort(0, 0);
    let i = spawn(&mut w, "Boar", 0, 100.0, 100.0);
    w.units[i].cohort = 0;
    w.units[i].state = state::IDLE;
    let a = spawn(&mut w, "Soldier", 1, 130.0, 100.0);
    damage::apply(&mut w, i, 5.0, a as i32);
    assert_eq!(w.units[i].state, state::CHARGE, "Idle Charges on damage");
    assert_eq!(w.cohorts[0].alert, state::BOAR_COHORT_ALERT);
    assert_eq!(
        w.units[i].target,
        Some(a),
        "the attacker becomes the target"
    );
}

#[test]
fn damage_from_advance_keeps_advance_but_still_alarms() {
    let mut w = World::new(1280.0, 720.0, 1);
    w.join_cohort(0, 0);
    let i = spawn(&mut w, "Boar", 0, 100.0, 100.0);
    w.units[i].cohort = 0;
    w.units[i].state = state::ADVANCE;
    let a = spawn(&mut w, "Soldier", 1, 130.0, 100.0);
    damage::apply(&mut w, i, 5.0, a as i32);
    assert_eq!(w.units[i].state, state::ADVANCE, "only Idle/Alert Charge");
    assert_eq!(w.cohorts[0].alert, state::BOAR_COHORT_ALERT);
}

#[test]
fn damage_leaves_a_soldier_alone() {
    let mut w = World::new(1280.0, 720.0, 1);
    w.join_cohort(0, 0);
    let i = spawn(&mut w, "Soldier", 0, 100.0, 100.0);
    w.units[i].cohort = 0;
    w.units[i].state = state::IDLE;
    let a = spawn(&mut w, "Boar", 1, 130.0, 100.0);
    damage::apply(&mut w, i, 5.0, a as i32);
    assert_eq!(w.units[i].state, state::IDLE);
    assert_eq!(w.cohorts[0].alert, 0.0);
}

#[test]
fn a_hurt_boar_idles_toward_water() {
    let mut w = World::new(1280.0, 720.0, 7);
    w.terrains.push(mk_terrain(
        TerrainKind::Water,
        Vec2 { x: 600.0, y: 360.0 },
        60.0,
    ));
    w.rebuild_water();
    let i = spawn(&mut w, "Boar", 0, 470.0, 360.0);
    w.units[i].hp = w.units[i].max_hp * 0.5;
    w.units[i].state = state::IDLE;
    step(&mut w, i, None, None, 1.0 / 60.0);
    assert!(
        w.units[i].vel.x > 0.0,
        "a hurt Boar walks toward the pond on its right, got {:?}",
        w.units[i].vel
    );
}
