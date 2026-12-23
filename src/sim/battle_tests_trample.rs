//! The per-brush magnitudes of the trample and flame events, driven through a
//! real `Battle::tick`: one tick of an already-engaged attacker.

use super::*;
use crate::sim::world::mk_unit;

/// A battle where unit 0 (`attacker`) is engaged with unit 1 (`victim`) and
/// about to swing at `speed`, plus the sound cursor before the tick.
fn engaged(attacker: &str, victim: &str, speed: f32) -> (battle::Battle, u64) {
    engaged_at(attacker, victim, speed, 12.0)
}

/// [`engaged`] with the victim placed `dx` ahead, for a charge fast enough to
/// pass a close body inside one tick.
fn engaged_at(attacker: &str, victim: &str, speed: f32, dx: f32) -> (battle::Battle, u64) {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, 3);
    b.started = true;
    let mut a = mk_unit(0, 0, defs::index_of(attacker), Vec2 { x: 300.0, y: 300.0 });
    // The Boar's own brain never Engages: its Charge arm is where it tramples
    // (`c3e6031.pretty.js:22649-22711`). Every other brush here keeps Engage.
    a.state = if attacker == "Boar" {
        state::CHARGE
    } else {
        state::ENGAGE
    };
    a.state_time = 1.0;
    a.next_think = u64::MAX;
    a.vel = Vec2 { x: speed, y: 0.0 };
    a.target = Some(1);
    a.react_target = Some(1);
    a.react = 0.0;
    b.world.units.push(a);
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
    // Far enough that the 1000 px/s charge does not pass the body in one tick.
    // Re-recorded 2026-12-16 for the AI reach fix: 40 px sat past the new
    // `1.1*range+6` disengage (39.97), so the Boar left Engage before swinging;
    // 30 px keeps the same full-speed saturation inside the new 30.88 reach.
    let (boar, bc) = engaged_at("Boar", "Giant", 1000.0, 30.0);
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

/// A battle where a Boar at `speed` sits among five Rats: two in front inside
/// the sweep, one behind, one out of reach and one ally.
fn sweep(speed: f32) -> battle::Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, 3);
    b.started = true;
    let mut a = mk_unit(0, 0, defs::index_of("Boar"), Vec2 { x: 300.0, y: 300.0 });
    a.state = state::CHARGE;
    a.state_time = 1.0;
    a.next_think = u64::MAX;
    a.vel = Vec2 { x: speed, y: 0.0 };
    a.target = Some(1);
    a.react_target = Some(1);
    a.react = 0.0;
    b.world.units.push(a);
    let spots = [
        (310.0, 300.0, 1u8),
        (316.0, 301.0, 1),
        (290.0, 300.0, 1),
        (340.0, 300.0, 1),
        (312.0, 299.0, 0),
    ];
    for (k, (x, y, team)) in spots.into_iter().enumerate() {
        let mut v = mk_unit(k as u32 + 1, team, defs::index_of("Rat"), Vec2 { x, y });
        v.hp = 1e6;
        v.max_hp = 1e6;
        v.next_think = u64::MAX;
        v.react_target = Some(0);
        v.react = 0.0;
        b.world.units.push(v);
    }
    b
}

#[test]
fn a_trample_hits_every_body_in_the_sweep_with_one_trample_each() {
    let mut b = sweep(200.0);
    let cur = b.world.sounds.written();
    let before: Vec<f32> = b.world.units.iter().map(|u| u.hp).collect();
    b.tick(1.0 / 60.0);
    let lost = |i: usize| before[i] - b.world.units[i].hp;
    assert!(lost(1) > 0.0, "front victim 1 missed");
    assert!(lost(2) > 0.0, "front victim 2 missed");
    assert_eq!(lost(3), 0.0, "the body behind was hit");
    assert_eq!(lost(4), 0.0, "the far body was hit");
    assert_eq!(lost(5), 0.0, "the ally was hit");
    // Each hit slows the trampler, so the second victim is struck weaker
    // (`c3e6031.pretty.js:331-353`).
    assert!(lost(1) > lost(2), "{} vs {}", lost(1), lost(2));
    let tramples: Vec<(f32, f32)> = (cur..b.world.sounds.written())
        .filter(|&s| b.world.sounds.kind_name(s).as_deref() == Some("Trample"))
        .filter_map(|s| Some((b.world.sounds.position(s)?.0, b.world.sounds.size(s)?)))
        .collect();
    assert_eq!(tramples.len(), 2, "one Trample per victim: {tramples:?}");
    assert!(
        (tramples[0].0 - 310.0).abs() < 8.0,
        "first at {}",
        tramples[0].0
    );
    assert!(
        (tramples[1].0 - 316.0).abs() < 8.0,
        "second at {}",
        tramples[1].0
    );
    assert!(tramples[0].1 > tramples[1].1, "sizes must follow the speed");
}

/// One trample of a Boar at 200 px/s onto `victim`, facing it, with the
/// victim unable to swing back. Returns the Boar's HP loss.
fn trampler_loss(victim: &str) -> f32 {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, 3);
    b.started = true;
    let mut a = mk_unit(0, 0, defs::index_of("Boar"), Vec2 { x: 300.0, y: 300.0 });
    a.state = state::CHARGE;
    a.state_time = 1.0;
    a.next_think = u64::MAX;
    a.vel = Vec2 { x: 200.0, y: 0.0 };
    a.target = Some(1);
    a.react_target = Some(1);
    a.react = 0.0;
    b.world.units.push(a);
    let mut v = mk_unit(1, 1, defs::index_of(victim), Vec2 { x: 312.0, y: 300.0 });
    // Facing the Boar, so its shield arc covers the blow.
    v.facing = std::f32::consts::PI;
    v.hp = 1e6;
    v.max_hp = 1e6;
    v.cooldown = 1e9;
    v.next_think = u64::MAX;
    v.react_target = Some(0);
    v.react = 0.0;
    b.world.units.push(v);
    let hp0 = b.world.units[0].hp;
    b.tick(1.0 / 60.0);
    hp0 - b.world.units[0].hp
}

#[test]
fn a_shield_brace_recoils_the_trampler() {
    // The Roman's drilled shield blocks 0.5 and braces 40 (`c3e6031:5549`):
    // `T < 1 && brace > 0` deals `brace * j` back onto the trampler
    // (`:341-350`). A Soldier has no shield, so nothing comes back.
    let braced = trampler_loss("Roman");
    assert!(braced > 15.0, "the brace recoiled only {braced}");
    assert!(braced <= 40.0, "the brace recoiled more than its value");
    assert_eq!(
        trampler_loss("Soldier"),
        0.0,
        "an unshielded victim recoiled"
    );
}

#[test]
fn a_slow_trampler_deals_less_damage_than_a_fast_one() {
    let mut slow = sweep(130.0);
    let mut fast = sweep(220.0);
    slow.tick(1.0 / 60.0);
    fast.tick(1.0 / 60.0);
    let slow_lost = 1e6 - slow.world.units[1].hp;
    let fast_lost = 1e6 - fast.world.units[1].hp;
    assert!(
        slow_lost < fast_lost * 0.8,
        "slow {slow_lost} vs fast {fast_lost}"
    );
}
