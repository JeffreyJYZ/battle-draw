//! The Dragon's leap and rear kick, through `Battle::tick`: a leap carries it
//! over a formation and the landing hurts and shoves the bodies it lands among;
//! the kick fires at the extracted 0.45 s and only behind it.
//!
//! Extracted at `c3e6031.pretty.js:1555-2069`: the 45 px arc, the 45 px chase
//! trigger, the landing's 2.4-radius reach and the kick's 2.6-radius rear arc.

use crate::sim::battle::Battle;
use crate::sim::defs;
use crate::sim::dragon::{self, PHASE_KICK, PHASE_NONE, PHASE_WINDUP};
use crate::sim::fmath::Det;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

const DT: f32 = 1.0 / 60.0;

fn dragon_fight(victim_dx: f32, seed: u64) -> Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    let mut d = mk_unit(0, 0, defs::index_of("Dragon"), Vec2 { x: 300.0, y: 300.0 });
    d.facing = 0.0;
    d.next_think = u64::MAX;
    d.target = Some(1);
    d.react_target = Some(1);
    d.react = 0.0;
    b.world.units.push(d);
    let mut v = mk_unit(
        1,
        1,
        defs::index_of("Rat"),
        Vec2 {
            x: 300.0 + victim_dx,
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

/// A frozen body at an offset from the Dragon, with its own start position kept
/// so the test can measure the shove.
fn bystander(b: &mut Battle, dx: f32, dy: f32) -> (usize, Vec2) {
    let at = Vec2 {
        x: b.world.units[0].pos.x + dx,
        y: b.world.units[0].pos.y + dy,
    };
    let i = b.world.units.len();
    let mut u = mk_unit(i as u32, 1, defs::index_of("Rat"), at);
    u.hp = 1e6;
    u.max_hp = 1e6;
    u.stun = 1e9;
    u.next_think = u64::MAX;
    b.world.units.push(u);
    (i, at)
}

#[test]
fn a_leap_lands_among_a_formation_and_hurts_and_shoves_it() {
    let mut b = dragon_fight(400.0, 7);
    b.tick(DT);
    assert_eq!(
        b.world.units[0].dragon.phase, PHASE_WINDUP,
        "a 400 px chase did not start the leap"
    );
    assert!(b.world.units[0].dragon.leaping);
    // Pin a straight drop on the body's own spot, so the landing is deterministic
    // rather than flown at the distant victim.
    b.world.units[0].dragon.role = 0;
    b.world.units[0].aim = b.world.units[0].pos;
    let (near_a, at_a) = bystander(&mut b, 30.0, 0.0);
    let (near_b, at_b) = bystander(&mut b, -30.0, 10.0);
    let (far, _) = bystander(&mut b, 120.0, 0.0);
    let blasts = b.world.blasts.written();

    for _ in 0..180 {
        b.tick(DT);
        if b.world.units[0].dragon.phase == PHASE_NONE {
            break;
        }
    }
    // The shove is a velocity the bodies integrate on their own steps, so let a
    // few ticks pass after the landing before measuring where they ended.
    for _ in 0..10 {
        b.tick(DT);
    }
    assert_eq!(
        b.world.units[0].z, 0.0,
        "the Dragon landed above the ground"
    );
    assert!(
        b.world.units[near_a].hp < 1e6,
        "the landing missed the first body in reach"
    );
    assert!(
        b.world.units[near_b].hp < 1e6,
        "the landing missed the second body in reach"
    );
    assert_eq!(
        b.world.units[far].hp, 1e6,
        "the landing reached a body outside its reach"
    );
    let moved = |i: usize, from: Vec2| {
        let p = b.world.units[i].pos;
        (p.x - from.x).det_hypot(p.y - from.y) > 1.0
    };
    assert!(moved(near_a, at_a), "the near body was never shoved");
    assert!(moved(near_b, at_b), "the second near body was never shoved");
    assert_eq!(
        b.world.blasts.written(),
        blasts + 1,
        "one landing must publish one blast"
    );
    let e = b.world.blasts.get(blasts).expect("no blast request");
    assert_eq!(e.kind, 3);
    assert!((e.radius - dragon::LAND_BLAST * b.world.units[0].radius).abs() < 1e-3);
}

#[test]
fn the_rear_kick_hits_only_behind_and_only_once() {
    let mut b = dragon_fight(30.0, 7);
    // The leap cannot win this tick: the fight is the kick's.
    b.world.units[0].dragon.leap_ready = 1e9;
    let (back_a, _) = bystander(&mut b, -30.0, 10.0);
    let (back_b, _) = bystander(&mut b, -20.0, -10.0);
    b.tick(DT);
    assert_eq!(
        b.world.units[0].dragon.phase, PHASE_KICK,
        "three bodies with two behind did not trigger the kick"
    );
    let sounds = b.world.sounds.written();
    let mut first_loss = None;
    for _ in 0..60 {
        b.tick(DT);
        if b.world.units[back_a].hp < 1e6 {
            // The kick also tosses the body, and the landing hurts it later;
            // read the blow's own damage on the tick it lands.
            first_loss = Some(1e6 - b.world.units[back_a].hp);
            break;
        }
    }
    let lost = first_loss.expect("the kick never landed on the first rear body");
    // The kick's 40 damage (`c3e6031.pretty.js:1734`); `kick` is private, so the
    // number is mirrored here with its line rather than imported.
    assert!(
        (lost - 40.0).abs() < 1.0,
        "the kick did {lost}, not the extracted 40"
    );
    assert!(
        b.world.units[back_a].hp < 1e6,
        "the first rear body survived"
    );
    assert!(
        b.world.units[back_b].hp < 1e6,
        "the second rear body survived"
    );
    assert_eq!(
        b.world.units[1].hp, 1e6,
        "the kick reached the body in front of the Dragon"
    );
    let tramples = (sounds..b.world.sounds.written())
        .filter(|&s| b.world.sounds.kind_name(s).as_deref() == Some("Trample"))
        .count();
    assert_eq!(tramples, 1, "the kick's Trample did not fire exactly once");
    while b.world.units[0].dragon.phase != PHASE_NONE {
        b.tick(DT);
    }
}
