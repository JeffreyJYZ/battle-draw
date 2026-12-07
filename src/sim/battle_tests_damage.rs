//! Damage applier tests: strength ratio, shield arc, water armour, buff.

use super::*;

#[test]
fn damage_relative_by_strength_ratio() {
    // A equal-strength hit sets the baseline.
    let (mut w1, a1, t1) = two_unit_world(1.0, 1.0);
    let hp0 = w1.units[t1].hp;
    damage::apply(&mut w1, t1, 10.0, a1 as i32);
    let baseline = hp0 - w1.units[t1].hp;

    // A twice as strong deals double the ratio, capped by clamp(0.25, 4).
    let (mut w2, a2, t2) = two_unit_world(2.0, 1.0);
    let hp0 = w2.units[t2].hp;
    damage::apply(&mut w2, t2, 10.0, a2 as i32);
    let strong = hp0 - w2.units[t2].hp;

    assert!(
        (strong / baseline - 2.0).abs() < 0.01,
        "ratio {strong} vs {baseline}"
    );
}

#[test]
fn shield_blocks_from_front_only() {
    let mut w = world::World::new(400.0, 400.0, 1);
    let roman = defs::index_of("Roman");
    let mut a = world::mk_unit(0, 1, roman, Vec2 { x: 100.0, y: 100.0 });
    a.facing = 0.0; // faces +x
    let mut b = world::mk_unit(1, 0, defs::index_of("Soldier"), Vec2 { x: 150.0, y: 100.0 });
    b.facing = std::f32::consts::PI;
    w.units.push(a);
    w.units.push(b);

    // Attacker straight ahead (in front of the shield) => block applies.
    let hp0 = w.units[0].hp;
    damage::apply(&mut w, 0, 10.0, 1);
    let front = hp0 - w.units[0].hp;

    // Attacker behind: no block.
    w.units[1].pos = Vec2 { x: 50.0, y: 100.0 };
    w.units[0].hp = hp0;
    damage::apply(&mut w, 0, 10.0, 1);
    let back = hp0 - w.units[0].hp;

    assert!(front < back, "front {front} back {back}");
}

#[test]
fn water_armour_softens_damage() {
    let (mut w, a, t) = two_unit_world(1.0, 1.0);
    let hp0 = w.units[t].hp;
    damage::apply(&mut w, t, 10.0, a as i32);
    let dry = hp0 - w.units[t].hp;

    let (mut w2, a2, t2) = two_unit_world(1.0, 1.0);
    w2.terrains.push(terrain::Terrain {
        kind: terrain::TerrainKind::Water,
        pos: Vec2 { x: 120.0, y: 100.0 },
        radius: 30.0,
        hp: 0.0,
    });
    let hp0 = w2.units[t2].hp;
    damage::apply(&mut w2, t2, 10.0, a2 as i32);
    let wet = hp0 - w2.units[t2].hp;

    assert!(wet < dry, "wet {wet} dry {dry}");
}

#[test]
fn attacker_buff_applies() {
    let (mut w1, _, t1) = two_unit_world(1.0, 1.0);
    let hp0 = w1.units[t1].hp;
    damage::apply(&mut w1, t1, 10.0, -1);
    let plain = hp0 - w1.units[t1].hp;

    let (mut w2, a2, t2) = two_unit_world(1.0, 1.0);
    let hp0 = w2.units[t2].hp;
    damage::apply(&mut w2, t2, 10.0, a2 as i32);
    let buffed = hp0 - w2.units[t2].hp;

    assert!(buffed > plain);
    assert!((buffed / plain - damage::ATTACKER_BUFF).abs() < 0.01);
}
