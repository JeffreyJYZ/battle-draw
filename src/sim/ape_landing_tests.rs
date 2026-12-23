//! The Ape's landing slam and perch leap through the production `step` path
//! (`c3e6031.pretty.js:17316-17372`, `:17912-17933`): a leap enters the landing
//! state, a touchdown slams with damage, stun, rage, a blast and dust, and a
//! plain landing does none of it.

use crate::sim::defs::index_of;
use crate::sim::step::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn spawn(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

const DT: f32 = 1.0 / 60.0;

#[test]
fn a_perch_leap_enters_the_landing_state() {
    let mut w = World::new(800.0, 800.0, 5);
    let i = spawn(&mut w, "Ape", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Rat", 1, 320.0, 300.0);
    w.units[i].stance.perch = 1;
    w.units[i].stance.climb = 1.0;
    step(&mut w, i, None, None, DT);
    assert_eq!(w.units[i].sub_state, super::SUB_LAND);
    assert_eq!(w.units[i].stance.perch, 0);
    assert_eq!(w.units[i].target, Some(e));
    assert!((w.units[i].z - 23.0).abs() < 1e-4, "z = 23 * climb");
    assert_eq!(w.units[i].vz, super::LEAP_UP);
}

#[test]
fn a_landing_slams_the_ground() {
    let mut w = World::new(800.0, 800.0, 5);
    let i = spawn(&mut w, "Ape", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Alligator", 1, 310.0, 300.0);
    w.units[i].sub_state = super::SUB_LAND;
    w.units[i].z = 20.0;
    w.units[i].vz = -30.0;
    let hp = w.units[e].hp;
    for _ in 0..60 {
        w.time += DT;
        w.tick += 1;
        step(&mut w, i, None, None, DT);
        if w.units[i].sub_state == super::SUB_STRIKE {
            break;
        }
    }
    assert!(
        w.units[e].hp < hp,
        "the slam damaged the body under it: {} -> {}",
        hp,
        w.units[e].hp
    );
    assert!(w.units[e].stun >= super::SLAM_STUN, "the slam stuns");
    assert!(w.units[i].ape.rage > w.time, "the slam enrages");
    // `timer = time + 0.4 * P` (`:17321`), the literal bundle numbers.
    assert!((w.units[i].timer - (w.time + 0.18)).abs() < 1e-4);
    assert!(w.blasts.written() >= 1, "the slam rings a blast");
    assert!(w.dust.written() >= 4, "the slam puffs four dust");
}

#[test]
fn a_plain_landing_does_not_slam() {
    let mut w = World::new(800.0, 800.0, 5);
    let i = spawn(&mut w, "Ape", 0, 300.0, 300.0);
    let e = spawn(&mut w, "Alligator", 1, 310.0, 300.0);
    w.units[i].sub_state = 0;
    w.units[i].z = 20.0;
    w.units[i].vz = -30.0;
    let hp = w.units[e].hp;
    for _ in 0..60 {
        w.time += DT;
        step(&mut w, i, None, None, DT);
        if w.units[i].z <= 0.0 {
            break;
        }
    }
    assert_eq!(w.units[e].hp, hp, "no slam without the landing state");
    assert_eq!(w.units[i].ape.rage, 0.0);
    assert_eq!(w.blasts.written(), 0);
}
