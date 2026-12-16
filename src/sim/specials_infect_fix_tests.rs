//! Production pins for the 2026-12-16 Zombie bite fix (`c3:11041-11056`,
//! `:15316-15320`). Each test fails on the pre-fix flat-chance path.

use super::attack;
use super::defs::index_of;
use super::specials::ZOMBIE_INFECT;
use super::specials_apply::infect;
use super::world::{World, mk_unit};
use crate::types::Vec2;

#[test]
fn the_bite_refuses_non_infectable_and_risen_targets_and_skeleton_attackers() {
    for name in [
        "Dragon",
        "Piranha",
        "Snake",
        "Necromancer",
        "Zombie",
        "SoldierAnt",
    ] {
        let mut w = World::new(400.0, 400.0, 1);
        w.units.push(mk_unit(
            0,
            1,
            index_of("Zombie"),
            Vec2 { x: 100.0, y: 100.0 },
        ));
        w.units
            .push(mk_unit(1, 0, index_of(name), Vec2 { x: 110.0, y: 100.0 }));
        let risen = matches!(name, "SoldierAnt");
        w.units[1].undead = risen;
        infect(&mut w, 1, 0, 1.0);
        assert_eq!(w.units[1].infection, 0.0, "{name} was infectable");
        assert_eq!(w.stats.infections, 0, "{name} counted as an infection");
    }
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Zombie"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units[0].skeleton = true;
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 110.0, y: 100.0 },
    ));
    infect(&mut w, 1, 0, 1.0);
    assert_eq!(w.units[1].infection, 0.0, "a skeleton attacker infected");
}

#[test]
fn a_successful_bite_counts_one_infection() {
    let mut w = World::new(400.0, 400.0, 3);
    w.units.push(mk_unit(
        0,
        0,
        index_of("Zombie"),
        Vec2 { x: 100.0, y: 100.0 },
    ));
    w.units.push(mk_unit(
        1,
        1,
        index_of("Soldier"),
        Vec2 { x: 110.0, y: 100.0 },
    ));
    infect(&mut w, 1, 0, ZOMBIE_INFECT);
    assert!(w.units[1].infection.is_infinite());
    assert_eq!(
        w.stats.infections, 1,
        "the bite did not reach stats.infections"
    );
    // A second bite on an already infected body does not double-count.
    infect(&mut w, 1, 0, 1.0);
    assert_eq!(w.stats.infections, 1);
}

#[test]
fn a_wet_alligator_is_harder_for_a_zombie_to_infect() {
    let count = |wet: bool| {
        let mut total = 0;
        for seed in 0..80 {
            let mut w = World::new(400.0, 400.0, seed);
            w.units.push(mk_unit(
                0,
                0,
                index_of("Zombie"),
                Vec2 { x: 100.0, y: 100.0 },
            ));
            w.units.push(mk_unit(
                1,
                1,
                index_of("Alligator"),
                Vec2 { x: 108.0, y: 100.0 },
            ));
            if wet {
                w.terrains.push(super::world::mk_terrain(
                    super::terrain::TerrainKind::Water,
                    Vec2 { x: 108.0, y: 100.0 },
                    12.0,
                ));
                w.rebuild_water();
            }
            w.units[0].cooldown = 0.0;
            attack::attack(&mut w, 0, Some(1));
            total += w.stats.infections;
        }
        total
    };
    let dry = count(false);
    let wet = count(true);
    assert!(dry > 0, "no dry bite infected in 80 seeds");
    assert!(
        wet < dry,
        "a wet target with half armour was not harder: {wet} vs {dry}"
    );
}
