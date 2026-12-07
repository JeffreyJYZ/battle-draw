//! The hill body: the extracted `Y.e.AntHill` unit, shot and burned in play.
//!
//! Every test drives `Battle::tick`, because the audit's finding was that the
//! colony loop could pass unit-level tests while nothing happened in a battle.

use crate::sim::battle;
use crate::sim::colony_consts::FORAGING;
use crate::sim::defs::{self, HILL_HP, HILL_RADIUS};
use crate::sim::{damage, fire, hill};
use crate::types::{Drawing, Stroke, Vec2};

/// A drawing with ants along a short stroke, the way a player draws a hill.
fn ants(x0: f32, x1: f32, y: f32) -> Drawing {
    Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: x0, y }, Vec2 { x: x1, y }],
            width: 14.0,
            brush: defs::index_of("Ant") as u32,
        }],
    }
}

fn battle_with_hill(seed: u64) -> battle::Battle {
    let mut b = battle::Battle::new_normal(&ants(200.0, 260.0, 360.0), &Drawing::default(), seed);
    b.started = true;
    b
}

/// The hill unit index of colony 0.
fn hill_of(b: &battle::Battle) -> usize {
    b.colonies[0]
        .hill_unit
        .expect("the colony emitted a hill body")
}

#[test]
fn a_colony_emits_one_hill_body_at_its_site() {
    let b = battle_with_hill(3);
    let i = hill_of(&b);
    let u = &b.world.units[i];
    assert!(hill::is_hill(u), "the hill is a `Y.e.AntHill` body");
    assert!(u.is_prop(), "and it is a prop");
    // Extracted radius `G = 7`, `maxHp z = 150` (`module527.txt:400`, `:405`).
    assert!((u.radius - HILL_RADIUS).abs() < 1e-5);
    assert!((u.max_hp - HILL_HP).abs() < 1e-5);
    // It sits at the colony's own site (`c3e6031.pretty.js:4507-4508`).
    assert!((u.pos.x - b.colonies[0].hill.x).abs() < 1e-4);
    assert!((u.pos.y - b.colonies[0].hill.y).abs() < 1e-4);
    // And its owner stamp is the colony's slot (`:4503`).
    assert_eq!(u.colony, b.colonies[0].spawning);
}

#[test]
fn the_snapshot_exposes_the_hill_so_the_renderer_can_draw_it() {
    let mut b = battle_with_hill(11);
    b.tick(1.0 / 60.0);
    let mut snap = crate::sim::snapshot::Snapshot::default();
    snap.rebuild(&b.world);
    assert_eq!(snap.hills.len(), 1, "one hill, on its own list");
    let h = &snap.hills[0];
    assert!(
        (h.hp_ratio - 1.0).abs() < 1e-4,
        "a fresh hill is at full HP"
    );
    assert!(h.alive);
    assert!((h.radius - HILL_RADIUS).abs() < 1e-5);
    // A prop is never published as a bullet body, and never counts as a live
    // combatant (`c3e6031.pretty.js:14224-14234`).
    assert!(
        snap.units.iter().all(|u| u.team == 0 || u.team == 1),
        "the unit list is unchanged"
    );
    assert!(
        snap.units
            .iter()
            .all(|u| u.brush.0 as usize != defs::index_of("AntHill"))
    );
    let ants_alive = b.world.alive_of(0);
    assert_eq!(snap.left_alive, ants_alive, "the hill is not a combatant");
}

#[test]
fn a_hill_takes_damage_from_a_shot() {
    let mut b = battle_with_hill(5);
    let i = hill_of(&b);
    let hp0 = b.world.units[i].hp;
    // The extracted arrow path damages a hit prop directly (`c3:3864-3877`).
    damage::apply(&mut b.world, i, 40.0, -1);
    assert!(b.world.units[i].hp < hp0, "the shot did nothing");
    // The HP watch is what raises the alarm (`c3e6031.pretty.js:4639-4641`).
    b.tick(1.0 / 60.0);
    assert!(
        b.colonies[0].alarm_until > b.world.time,
        "damage did not arm the alarm"
    );
}

#[test]
fn a_killed_hill_stops_the_pour_and_releases_its_ants() {
    let mut b = battle_with_hill(9);
    let i = hill_of(&b);
    // Run long enough for ants to be out, so the release has something to free.
    for _ in 0..240 {
        b.tick(1.0 / 60.0);
    }
    let alive_after = b.world.units.iter().filter(|u| u.alive).count();
    assert!(alive_after > 0, "no ant ever left the hill");
    damage::apply(&mut b.world, i, HILL_HP, -1);
    b.tick(1.0 / 60.0);
    assert!(!b.colonies[0].alive, "the colony outlived its hill");
    // Every ant lost its owner (`:4552-4553`), and no new one is poured.
    assert!(
        b.world
            .units
            .iter()
            .all(|u| u.colony != b.colonies[0].spawning),
        "an ant kept its dead colony"
    );
    let before = b.world.units.len();
    for _ in 0..600 {
        b.tick(1.0 / 60.0);
    }
    assert_eq!(b.world.units.len(), before, "a dead colony poured ants");
    assert_eq!(b.colonies[0].food, 0.0);
    assert!(b.colonies[0].state != FORAGING);
}

#[test]
fn an_unharmed_hill_keeps_its_colony_pouring() {
    // The mirror of the test above: without the body's death the loop runs.
    let mut b = battle_with_hill(13);
    for _ in 0..1800 {
        b.tick(1.0 / 60.0);
    }
    assert!(
        b.colonies[0].alive,
        "a live hill must keep its colony alive"
    );
    assert!(
        b.colonies[0].food > 0.0 || b.colonies[0].eggs > 0 || b.colonies[0].workers > 0,
        "the colony went inert with its hill standing"
    );
}

#[test]
fn the_hill_is_deterministic() {
    let run = || {
        let mut b = battle_with_hill(42);
        let i = hill_of(&b);
        fire::kindle(&mut b.world, i, fire::IGNITE_SECONDS);
        for _ in 0..600 {
            b.tick(1.0 / 60.0);
        }
        let u = &b.world.units[i];
        (
            u.hp,
            u.burning,
            u.pos.x,
            u.pos.y,
            u.alive,
            b.colonies[0].food,
        )
    };
    assert_eq!(run(), run());
}

#[test]
fn a_living_hill_is_not_a_combatant_for_the_win_watch() {
    // A colony whose ants are gone but whose hill stands is still beaten: the
    // extracted count-by-team skips the `Ants` faction (`c3e6031:14224-14234`).
    let mut b = battle_with_hill(19);
    b.fielded = [true, true];
    b.tick(1.0 / 60.0);
    for u in b.world.units.iter_mut() {
        if !u.is_prop() {
            u.alive = false;
            u.hp = 0.0;
        }
    }
    assert_eq!(b.result_metric().0, 0, "the hill counted as a live unit");
}

#[test]
fn a_hill_is_never_steered_by_the_combat_brain() {
    let mut b = battle_with_hill(17);
    let i = hill_of(&b);
    let pos = b.world.units[i].pos;
    for _ in 0..240 {
        b.tick(1.0 / 60.0);
    }
    let u = &b.world.units[i];
    assert_eq!(u.pos, pos, "the hill moved");
    assert_eq!(u.hp, u.max_hp, "an untouched hill lost HP");
}
