//! The Giant's stomp driven through a real `Battle::tick`: its blow is an AoE
//! that damages, pushes, raises dust and asks for Trample 1.6
//! (`c3e6031.pretty.js:21474-21506`).

use super::*;
use crate::sim::world::mk_unit;

fn engaged_giant() -> battle::Battle {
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
    let mut v = mk_unit(1, 1, defs::index_of("Soldier"), Vec2 { x: 312.0, y: 300.0 });
    v.hp = 1e6;
    v.max_hp = 1e6;
    v.next_think = u64::MAX;
    v.target = Some(0);
    v.react_target = Some(0);
    v.react = 0.0;
    b.world.units.push(v);
    b
}

#[test]
fn a_giant_stomps_with_its_damage_dust_and_trample() {
    let mut b = engaged_giant();
    let hp0 = b.world.units[1].hp;
    let cur = b.world.sounds.written();
    let dust0 = b.world.dust.written();
    for _ in 0..4 {
        b.tick(1.0 / 60.0);
    }
    let lost = hp0 - b.world.units[1].hp;
    assert!(
        (lost - crate::sim::stomp::STOMP_DAMAGE).abs() < 1e-3,
        "the stomp did {lost}"
    );
    assert!(b.world.dust.written() > dust0, "the stomp raised no dust");
    let trample = (cur..b.world.sounds.written())
        .filter(|&s| b.world.sounds.kind_name(s).as_deref() == Some("Trample"))
        .filter_map(|s| b.world.sounds.size(s))
        .next();
    assert_eq!(trample, Some(crate::sim::stomp::STOMP_TRAMPLE));
}
