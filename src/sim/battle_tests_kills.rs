//! What the kill ring records, driven through a real `Battle::tick`.
//!
//! Each source stamps its own cause: melee and projectile impact `Blow`
//! (`c3:11003`), an explosion `Blast` (`c3:11139`), the plague drain `Plague`
//! (`c3:12507`), the burn pass `Fire` (`c3:13689`). The ring keeps the
//! reference's 50 000, so first blood is the earliest kill, not the earliest
//! survivor of the last 64.

use super::*;
use crate::sim::kill_log::{CAUSE_BLAST, CAUSE_BLOW, CAUSE_FIRE, CAUSE_PLAGUE, NO_BRUSH, NO_TEAM};
use crate::sim::motion;
use crate::sim::world::mk_unit;

/// A battle held in the started state with the kill list on, and no units
/// until the test adds its own.
fn started(seed: u64) -> battle::Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    b.world.records.kills.enabled = true;
    b
}

/// Tick until the ring holds an entry, so a test never depends on a tick count.
fn tick_until_first_kill(b: &mut battle::Battle) {
    for _ in 0..600 {
        b.tick(1.0 / 60.0);
        if !b.world.records.kills.is_empty() {
            return;
        }
    }
    panic!("no kill was recorded in 10 s");
}

/// A plain projectile credits its shooter and stamps the cause `T` gives it.
#[test]
fn a_projectile_kill_credits_the_shooter_and_stamps_blow() {
    let mut b = started(3);
    let shooter = defs::index_of("Soldier");
    let giant = defs::index_of("Giant");
    let mut s = mk_unit(9, 0, shooter, Vec2 { x: 100.0, y: 100.0 });
    // The shooter's own brain never fires in this test; the ring is the subject.
    s.cooldown = 1e9;
    b.world.units.push(s);
    let mut v = mk_unit(1, 1, giant, Vec2 { x: 300.0, y: 100.0 });
    v.hp = 1.0;
    v.max_hp = 1.0;
    b.world.units.push(v);
    b.world.projectiles.push(world::Projectile {
        pos: Vec2 { x: 292.0, y: 100.0 },
        vel: Vec2 { x: 120.0, y: 0.0 },
        damage: 10.0,
        team: 0,
        alive: true,
        life: 1.0,
        max_life: 1.0,
        blast: 0.0,
        min_falloff: 0.0,
        push: 0.0,
        stun: 0.0,
        noise_radius: 0.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: 0,
        alight: false,
        apex: 0.0,
        shuriken: false,
    });
    tick_until_first_kill(&mut b);
    let k = b.world.records.kills.iter_records().next().expect("a kill");
    assert_eq!(k.kill.attacker, shooter as u16, "shooter not credited");
    assert_eq!(k.kill.attacker_team, 0);
    assert_eq!(k.kill.victim, giant as u16);
    assert_eq!(k.kill.victim_team, 1);
    assert_eq!(k.kill.cause, CAUSE_BLOW, "T stamps Blow at c3:11003");
    assert_eq!(k.attacker_unit(), Some(9), "killer is the shooter's slot");
    assert_eq!(k.attacker_gen(), 0);
    assert_eq!(k.victim_mass, motion::motion_for(giant).mass);
}

/// A grenade's blast is tagged `Blast`, not the `Blow` its inner `T` stamps.
#[test]
fn a_blast_kill_is_tagged_blast() {
    let mut b = started(5);
    let thrower = defs::index_of("Grenadier");
    b.world
        .units
        .push(mk_unit(4, 0, thrower, Vec2 { x: 100.0, y: 100.0 }));
    let mut v = mk_unit(1, 1, defs::index_of("Soldier"), Vec2 { x: 200.0, y: 100.0 });
    v.hp = 1.0;
    v.max_hp = 1.0;
    b.world.units.push(v);
    b.world.projectiles.push(world::Projectile {
        pos: Vec2 { x: 200.0, y: 100.0 },
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: 100.0,
        team: 0,
        alive: true,
        life: 0.02,
        max_life: 0.02,
        blast: 50.0,
        min_falloff: 0.2,
        push: 220.0,
        stun: 0.5,
        noise_radius: 380.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: 0,
        alight: false,
        apex: 0.0,
        shuriken: false,
    });
    tick_until_first_kill(&mut b);
    let k = b.world.records.kills.iter_records().next().expect("a kill");
    assert_eq!(k.kill.cause, CAUSE_BLAST, "c3:11139 overwrites Blow");
    assert_eq!(k.kill.attacker, thrower as u16, "thrower not credited");
    assert_eq!(k.attacker_unit(), Some(4));
}

/// The infection drain is a death source of its own and stamps `Plague`.
#[test]
fn a_plague_death_is_tagged_plague() {
    let mut b = started(7);
    let mut v = mk_unit(1, 1, defs::index_of("Soldier"), Vec2 { x: 400.0, y: 300.0 });
    v.plague = 10.0;
    v.plague_at = -10.0;
    v.hp = 0.0001;
    b.world.units.push(v);
    tick_until_first_kill(&mut b);
    let k = b.world.records.kills.iter_records().next().expect("a kill");
    assert_eq!(k.kill.cause, CAUSE_PLAGUE, "c3:12507");
    assert_eq!(k.kill.attacker, NO_BRUSH);
    assert_eq!(k.kill.attacker_team, NO_TEAM);
}

/// The burn pass is a death source of its own and stamps `Fire`.
#[test]
fn a_fire_death_is_tagged_fire() {
    let mut b = started(11);
    let mut v = mk_unit(1, 1, defs::index_of("Soldier"), Vec2 { x: 600.0, y: 300.0 });
    v.burning = 1.0;
    v.hp = 0.001;
    b.world.units.push(v);
    tick_until_first_kill(&mut b);
    let k = b.world.records.kills.iter_records().next().expect("a kill");
    assert_eq!(k.kill.cause, CAUSE_FIRE, "c3:13689");
    assert_eq!(k.kill.attacker, NO_BRUSH);
}

/// First blood is the earliest death even after the old 64-entry ring would
/// have overwritten it: every death is kept and the first entry is the first.
#[test]
fn first_blood_is_the_earliest_kill_after_a_long_battle() {
    let mut b = started(13);
    let soldier = defs::index_of("Soldier");
    for i in 0..200u32 {
        let team = (i % 2) as u8;
        let x = 600.0 + (i % 20) as f32 * 8.0;
        let y = 300.0 + (i / 20) as f32 * 8.0;
        let mut u = mk_unit(i, team, soldier, Vec2 { x, y });
        u.hp = 2.0;
        u.max_hp = 2.0;
        b.world.units.push(u);
    }
    let mut first: Option<f32> = None;
    for _ in 0..900 {
        let before: Vec<bool> = b.world.units.iter().map(|u| u.alive).collect();
        b.tick(1.0 / 60.0);
        if first.is_none() {
            let any = |(i, was): (usize, &bool)| *was && !b.world.units[i].alive;
            if before.iter().enumerate().any(any) {
                first = Some(b.world.time);
            }
        }
    }
    let deaths = b.world.units.iter().filter(|u| !u.alive).count();
    let log = &b.world.records.kills;
    assert!(deaths > 64, "the battle only produced {deaths} deaths");
    assert_eq!(log.len(), deaths, "an entry was evicted");
    let times: Vec<f32> = log.iter().map(|k| k.time).collect();
    assert!(
        times.windows(2).all(|p| p[0] <= p[1]),
        "ring is not chronological"
    );
    let earliest = log.iter().next().expect("no first blood");
    assert_eq!(earliest.time, first.expect("no death observed"));
    assert!(
        log.iter().all(|k| k.time >= earliest.time),
        "an older kill sits behind first blood"
    );
}
