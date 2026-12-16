//! The Giant's two attacks driven through a real `Battle::tick`: the stomp waits
//! for its wind-up, the second swing fires on its own short delay, and the
//! kind-3 blast is published for the Shockwave ring
//! (`c3e6031.pretty.js:21467-21567`, `:27872-27887`).

use super::*;
use crate::sim::world::mk_unit;

fn giant_fight(victim: &str, dx: f32) -> battle::Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, 3);
    b.started = true;
    let mut g = mk_unit(0, 0, defs::index_of("Giant"), Vec2 { x: 300.0, y: 300.0 });
    g.state = state::ENGAGE;
    g.state_time = 1.0;
    g.next_think = u64::MAX;
    g.target = Some(1);
    g.react_target = Some(1);
    g.react = 0.0;
    b.world.units.push(g);
    let mut v = mk_unit(
        1,
        1,
        defs::index_of(victim),
        Vec2 {
            x: 300.0 + dx,
            y: 300.0,
        },
    );
    v.hp = 1e6;
    v.max_hp = 1e6;
    // 2026-12-16: hold the victim still. With the mass divisor gone it walks
    // out of the stomp's small reach during the 0.7 s wind-up, which hid the
    // very wind-up these tests measure.
    v.stun = 1e9;
    v.next_think = u64::MAX;
    v.target = Some(0);
    v.react_target = Some(0);
    v.react = 0.0;
    b.world.units.push(v);
    b
}

/// Tick until the victim first loses HP, returning that tick number.
fn first_loss(b: &mut battle::Battle, limit: u32) -> Option<u32> {
    let hp0 = b.world.units[1].hp;
    for tick in 1..=limit {
        b.tick(1.0 / 60.0);
        if b.world.units[1].hp < hp0 {
            return Some(tick);
        }
    }
    None
}

#[test]
fn a_giant_stomps_only_after_its_windup() {
    let mut b = giant_fight("Rat", 12.0);
    let first = first_loss(&mut b, 80).expect("never stomped");
    // The wind-up is 0.7 s and the stomp lands 0.3 s before its end: about tick 25.
    assert!(first >= 24, "stomped on tick {first}, before the wind-up");
    assert!(first <= 30, "stomped late on tick {first}");
    // One puff for one wind-up: a per-blow stomp would have raised many by now.
    assert_eq!(b.world.dust.written(), 1, "the stomp repeated");
}

#[test]
fn the_second_swing_fires_after_its_delay() {
    // 35 px: beyond the stomp's 0.6 r reach, inside the swing's r + 22 + victim r.
    let mut b = giant_fight("Soldier", 35.0);
    let first = first_loss(&mut b, 20).expect("never swung");
    assert!(first >= 6, "swung on tick {first}, before the 0.09 s delay");
    assert!(first <= 9, "swung late on tick {first}");
    let lost = 1e6 - b.world.units[1].hp;
    assert!(
        (67.0..=83.0).contains(&lost),
        "the swing did {lost}, not 75±8"
    );
    let puff = b.world.dust.get(0).expect("no swing puff");
    assert_eq!(puff.size, crate::sim::dust::SWING_SIZE);
}

#[test]
fn a_stomp_publishes_its_kind_3_shockwave_blast() {
    let mut b = giant_fight("Rat", 12.0);
    for _ in 0..30 {
        b.tick(1.0 / 60.0);
    }
    assert_eq!(b.world.blasts.written(), 1, "one blast per stomp");
    let e = b.world.blasts.get(0).expect("no blast");
    assert_eq!(e.kind, 3);
    assert!((e.radius - crate::sim::stomp::STOMP_BLAST).abs() < 1e-4);
}
