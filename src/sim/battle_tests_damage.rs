//! Damage applier tests: strength does not scale damage, shield arc, water
//! armour, and the plague penalty.

use super::*;

#[test]
fn strength_does_not_scale_damage() {
    // PARITY #47: the strength-ratio clamp `0.25..4` was invented. The
    // extraction says strength drives threat and odds (`SIM-EVIDENCE.md:12`);
    // a stronger attacker lands the same base damage.
    let (mut w1, a1, t1) = two_unit_world(1.0, 1.0);
    let hp0 = w1.units[t1].hp;
    damage::apply(&mut w1, t1, 10.0, a1 as i32);
    let baseline = hp0 - w1.units[t1].hp;

    let (mut w2, a2, t2) = two_unit_world(2.0, 1.0);
    let hp0 = w2.units[t2].hp;
    damage::apply(&mut w2, t2, 10.0, a2 as i32);
    let strong = hp0 - w2.units[t2].hp;

    assert!(
        (strong - baseline).abs() < 0.01,
        "a stronger attacker must not hit harder: {strong} vs {baseline}"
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
fn water_armour_softens_damage_only_where_declared() {
    // Extracted `void 0 !== h.waterArmor && wetAt && (n *= h.waterArmor)`
    // (`c3e6031:11000`), with `waterArmor: 0.5` declared by the Alligator alone
    // (`:2101`). A Soldier declares none, so water must not soften it.
    let wet_target = |name: &str| {
        let mut w = world::World::new(400.0, 400.0, 1);
        let t = world::mk_unit(0, 1, defs::index_of(name), Vec2 { x: 120.0, y: 100.0 });
        w.units.push(t);
        let dry_hp = w.units[0].hp;
        damage::apply(&mut w, 0, 10.0, -1);
        let dry = dry_hp - w.units[0].hp;

        let mut w2 = world::World::new(400.0, 400.0, 1);
        let t2 = world::mk_unit(0, 1, defs::index_of(name), Vec2 { x: 120.0, y: 100.0 });
        w2.units.push(t2);
        w2.terrains.push(terrain::Terrain {
            kind: terrain::TerrainKind::Water,
            pos: Vec2 { x: 120.0, y: 100.0 },
            radius: 30.0,
            hp: 0.0,
            shape: terrain::Shape::Circle,

            afloat: false,
        });
        // `wetAt` reads the water field's depth, not footprint membership
        // (`c3:12250-12256`), so the terrain must be shelved into it first.
        w2.rebuild_water();
        let wet_hp = w2.units[0].hp;
        damage::apply(&mut w2, 0, 10.0, -1);
        let wet = wet_hp - w2.units[0].hp;
        (dry, wet)
    };

    let (dry, wet) = wet_target("Alligator");
    assert!(
        wet < dry,
        "the Alligator is armoured in water: {wet} vs {dry}"
    );
    assert!(
        (wet / dry - 0.5).abs() < 0.01,
        "and by exactly its declared 0.5, got {}",
        wet / dry
    );

    let (dry, wet) = wet_target("Soldier");
    assert!(
        (wet - dry).abs() < 0.01,
        "a unit that declares no waterArmor is not softened: {wet} vs {dry}"
    );
}

/// The blast applier reaches every body in its ring, airborne ones included
/// (`explosion.rs:119-132`), so `wetAt` must decide the armour there.
fn alligator_blast_loss(airborne: bool, climbing: bool) -> f32 {
    let mut w = world::World::new(400.0, 400.0, 1);
    let at = Vec2 { x: 120.0, y: 100.0 };
    w.terrains
        .push(world::mk_terrain(terrain::TerrainKind::Water, at, 60.0));
    w.rebuild_water();
    let mut a = world::mk_unit(0, 1, defs::index_of("Alligator"), at);
    if airborne {
        a.z = 10.0;
    }
    if climbing {
        a.stance.climb = 1.0;
    }
    w.units.push(a);
    let hp0 = w.units[0].hp;
    let blast = crate::sim::explosion::Blast {
        radius: 50.0,
        min_falloff: 0.0,
        damage: 125.0,
        push: 0.0,
        stun: 0.0,
        noise_radius: 0.0,
        toss_up: 0.0,
        toss_speed: 0.0,
        toss_from: 0.0,
        hat_chance: 0.0,
        plasma: false,
        owner: -1,
    };
    crate::sim::explosion::explode(&mut w, at, &blast);
    hp0 - w.units[0].hp
}

#[test]
fn an_airborne_alligator_takes_full_blast_damage_over_water() {
    // `wetAt` skips a body with `z > 0` (`c3:12252`), where the old footprint
    // test still halved it through the Alligator's 0.5 waterArmor.
    let grounded = alligator_blast_loss(false, false);
    let airborne = alligator_blast_loss(true, false);
    assert!(
        (grounded - 25.0).abs() < 0.01,
        "a grounded Alligator must keep its 0.5 armour, lost {grounded}"
    );
    assert!(
        (airborne - 50.0).abs() < 0.01,
        "an airborne Alligator must take the full blast, lost {airborne}"
    );
}

#[test]
fn a_water_armour_body_up_a_tree_takes_full_blast_damage() {
    // `wetAt` also skips `climb !== 0` (`c3:12252`); a perched body is not wet.
    let climbing = alligator_blast_loss(false, true);
    assert!(
        (climbing - 50.0).abs() < 0.01,
        "a climbing Alligator must take the full blast, lost {climbing}"
    );
}

#[test]
fn a_healthy_attacker_gets_no_damage_multiplier() {
    // The old `attacker_buff_applies` asserted an invented 1.2x on every hit.
    // The bundle's branch is the plague module's 0.7 **penalty** on a carrier
    // past its 4 s onset (`c3e6031.pretty.js:10990`, `d.c` at `:12452`), so a
    // healthy attacker must deal exactly its base damage.
    let (mut w1, _, t1) = two_unit_world(1.0, 1.0);
    let hp0 = w1.units[t1].hp;
    damage::apply(&mut w1, t1, 10.0, -1);
    let plain = hp0 - w1.units[t1].hp;

    let (mut w2, a2, t2) = two_unit_world(1.0, 1.0);
    let hp0 = w2.units[t2].hp;
    damage::apply(&mut w2, t2, 10.0, a2 as i32);
    let dealt = hp0 - w2.units[t2].hp;

    assert!((dealt - plain).abs() < 0.01, "dealt {dealt} plain {plain}");
    assert!((dealt - 10.0).abs() < 0.01, "base damage is unscaled");
}
