//! The Giant's hurl (sub-state `N`, `c3e6031.pretty.js:21768-21782`,
//! `:21860-21883`) driven through a real `Battle::tick`: a light victim is held
//! on a rising arc, then swallowed; an interrupted hold drops it to land.

use super::*;
use crate::sim::world::mk_unit;

fn giant_fight(victim: &str, dx: f32, seed: u64) -> battle::Battle {
    let empty = Drawing { strokes: vec![] };
    let mut b = battle::Battle::new_normal(&empty, &empty, seed);
    b.started = true;
    let mut g = mk_unit(0, 0, defs::index_of("Giant"), Vec2 { x: 300.0, y: 300.0 });
    g.state = state::ENGAGE;
    g.state_time = 1.0;
    g.next_think = u64::MAX;
    g.target = Some(1);
    g.react_target = Some(1);
    g.react = 0.0;
    // Above half HP so it does not flee, low enough that the hurl's 160 heal
    // is visible.
    g.hp = 1500.0;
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
    // Never fights back, so the only contact is the Giant's own.
    v.stun = 1e9;
    v.next_think = u64::MAX;
    v.target = Some(0);
    v.react_target = Some(0);
    v.react = 0.0;
    b.world.units.push(v);
    b
}

/// Tick until the Giant first holds the victim, returning that tick.
fn first_hurl(b: &mut battle::Battle, limit: u32) -> Option<u32> {
    for tick in 1..=limit {
        b.tick(1.0 / 60.0);
        if b.world.units[0].giant.held == Some(1) {
            return Some(tick);
        }
    }
    None
}

#[test]
fn a_light_victim_is_hurled_at_height_then_swallowed() {
    let mut b = giant_fight("Soldier", 30.0, 3);
    first_hurl(&mut b, 3000).expect("the Giant never hurled the light victim");
    // The arc: the victim is carried up, never below the 1 px floor.
    let mut peak = 0.0f32;
    for _ in 0..80 {
        b.tick(1.0 / 60.0);
        peak = peak.max(b.world.units[1].z);
        if !b.world.units[1].alive {
            break;
        }
    }
    assert!(peak > 20.0, "the arc only reached {peak} px");
    assert!(
        !b.world.units[1].alive,
        "the Giant released the victim instead of swallowing it"
    );
    assert!(
        b.world.units[0].hp > 1500.0,
        "the Giant's meal did not heal it"
    );
}

#[test]
fn an_interrupted_hurl_drops_the_victim_and_it_lands_hurt() {
    let mut b = giant_fight("Soldier", 30.0, 3);
    first_hurl(&mut b, 3000).expect("the Giant never hurled the light victim");
    let original = defs::UNIT_DEFS[defs::index_of("Soldier")].radius;
    // A little way into the hold, high enough that the fall is measurable and
    // far enough that the carry has shrunk the held body.
    for _ in 0..40 {
        b.tick(1.0 / 60.0);
    }
    assert!(b.world.units[1].alive, "the hold ended too early");
    assert!(
        b.world.units[1].radius < original,
        "the held body kept its radius"
    );
    let hp_at_release = b.world.units[1].hp;
    // The holder dies mid-hold: the grab is lost and the body falls.
    b.world.units[0].hp = 0.0;
    b.world.units[0].alive = false;
    let mut landed = false;
    for _ in 0..600 {
        b.tick(1.0 / 60.0);
        if b.world.units[1].z <= 0.0 {
            landed = true;
            break;
        }
    }
    assert!(landed, "the dropped victim never came down");
    assert!(
        (b.world.units[1].radius - original).abs() < 1e-4,
        "the held radius was never put back"
    );
    assert!(
        b.world.units[1].hp < hp_at_release,
        "the fall dealt no damage"
    );
}
