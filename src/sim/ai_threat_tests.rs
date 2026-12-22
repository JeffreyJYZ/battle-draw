//! `zt` has no prop test (`c3e6031.pretty.js:4356-4381`): a hill is an ordinary
//! body in the faction walk, so it feeds the strength sums like any unit.

use crate::sim::defs::index_of;
use crate::sim::world::mk_unit;
use crate::sim::{ai, world};
use crate::types::Vec2;

/// One Soldier at the origin, one enemy Soldier 50 px away, and a hill 30 px
/// away whose team the caller chooses (or no hill at all).
fn threat_with_hill(hill_team: Option<u8>) -> ai::Threat {
    let mut w = world::World::new(600.0, 600.0, 1);
    let soldier = index_of("Soldier");
    w.units
        .push(mk_unit(0, 0, soldier, Vec2 { x: 300.0, y: 300.0 }));
    w.units[0].strength = 1.0;
    w.units
        .push(mk_unit(1, 1, soldier, Vec2 { x: 350.0, y: 300.0 }));
    w.units[1].strength = 1.0;
    if let Some(team) = hill_team {
        let hill = w.units.len() as u32;
        w.units.push(mk_unit(
            hill,
            team,
            index_of("AntHill"),
            Vec2 { x: 330.0, y: 300.0 },
        ));
    }
    ai::threat(&w, 0)
}

#[test]
fn an_enemy_hill_feeds_threat_and_odds() {
    let base = threat_with_hill(None);
    let enemy = threat_with_hill(Some(1));
    assert!(base.total > 0.0);
    assert!(
        enemy.total > base.total,
        "enemy hill did not add threat: {} vs {}",
        enemy.total,
        base.total
    );
    assert!(
        enemy.odds > base.odds,
        "enemy hill did not raise odds: {} vs {}",
        enemy.odds,
        base.odds
    );
    assert!((enemy.x - base.x).abs() > 1e-3, "hill adds a direction");
}

#[test]
fn an_own_team_hill_feeds_the_denominator_only() {
    let base = threat_with_hill(None);
    let own = threat_with_hill(Some(0));
    assert!(
        (own.total - base.total).abs() < 1e-4,
        "own hill added threat: {} vs {}",
        own.total,
        base.total
    );
    assert!(
        own.odds < base.odds,
        "own hill did not lower odds: {} vs {}",
        own.odds,
        base.odds
    );
}
