//! The per-brush magnitudes of the trample and flame events, driven through a
//! real `Battle::tick`: one tick of an already-engaged attacker.

use super::*;
use crate::sim::world::mk_unit;

/// A battle where unit 0 (`attacker`) is engaged with unit 1 (`victim`) and
/// about to swing at `speed`, plus the sound cursor before the tick.
fn engaged(attacker: &str, victim: &str, speed: f32) -> (battle::Battle, u64) {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, 3);
    b.started = true;
    let mut a = mk_unit(0, 0, defs::index_of(attacker), Vec2 { x: 300.0, y: 300.0 });
    a.state = state::ENGAGE;
    a.state_time = 1.0;
    a.next_think = u64::MAX;
    a.vel = Vec2 { x: speed, y: 0.0 };
    a.target = Some(1);
    a.react_target = Some(1);
    a.react = 0.0;
    b.world.units.push(a);
    let mut v = mk_unit(1, 1, defs::index_of(victim), Vec2 { x: 312.0, y: 300.0 });
    v.hp = 1e6;
    v.max_hp = 1e6;
    v.next_think = u64::MAX;
    v.target = Some(0);
    v.react_target = Some(0);
    v.react = 0.0;
    b.world.units.push(v);
    let cur = b.world.sounds.written();
    b.tick(1.0 / 60.0);
    (b, cur)
}

/// Every event the tick queued, as (name, magnitude).
fn heard(b: &battle::Battle, cur: u64) -> Vec<(String, f32)> {
    (cur..b.world.sounds.written())
        .filter_map(|s| Some((b.world.sounds.kind_name(s)?, b.world.sounds.size(s)?)))
        .collect()
}

fn magnitude(events: &[(String, f32)], name: &str) -> Option<f32> {
    events.iter().find(|(k, _)| k == name).map(|(_, s)| *s)
}

#[test]
fn a_boar_and_a_cavalry_ask_for_different_trample_sizes() {
    // Same speed, different `fullSpeed` (255 vs 290, `c3e6031:22449`, `:15575`):
    // the Boar's magnitude must come out larger.
    let (boar, bc) = engaged("Boar", "Giant", 150.0);
    let (horse, hc) = engaged("Cavalry", "Giant", 150.0);
    let b = magnitude(&heard(&boar, bc), "Trample").expect("no Boar Trample");
    let h = magnitude(&heard(&horse, hc), "Trample").expect("no Cavalry Trample");
    assert!(b > h, "Boar {b} must beat Cavalry {h} at one speed");
    // The exact fractions: the speed is nudged a few px by the movement step,
    // so compare against the nominal 150 within that step's tolerance.
    assert!((b - 150.0 / 255.0).abs() < 0.05, "Boar size {b}");
    assert!((h - 150.0 / 290.0).abs() < 0.05, "Cavalry size {h}");
}

#[test]
fn the_trample_saturates_at_full_speed() {
    let (boar, bc) = engaged("Boar", "Giant", 1000.0);
    let b = magnitude(&heard(&boar, bc), "Trample").expect("no Trample");
    assert_eq!(b, 1.0, "a charge past full speed must clamp to 1");
}

#[test]
fn the_flamethrower_flame_is_one_and_the_dragons_three() {
    // `c3:4868` emits Flame 1 beside the Flamethrower's shot; `c3:1855` the
    // Dragon's breath at 3.
    let (flamer, fc) = engaged("Flamethrower", "Giant", 0.0);
    assert_eq!(magnitude(&heard(&flamer, fc), "Flame"), Some(1.0));
    let (dragon, dc) = engaged("Dragon", "Giant", 0.0);
    assert_eq!(magnitude(&heard(&dragon, dc), "Flame"), Some(3.0));
}
