//! Which body a corpse keeps when the sim raises it, through the production brain.
//!
//! The bundle's `He(base, type, keep)` (`c3e6031.pretty.js:5129-5173`) keeps the corpse's own def
//! for eleven kinds and takes the Zombie template for the rest. Each test below kills one corpse,
//! ticks the real Necromancer brain, then reads the risen unit: def, flag, radius, faction and the
//! brush the renderer actually receives.

use crate::sim::battle::Battle;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

const AT: Vec2 = Vec2 { x: 200.0, y: 300.0 };

/// Raise one corpse through the sim's own Necromancer brain and return the battle.
fn raise_scene(brush: &str, radius: f32) -> (Battle, usize, usize) {
    let empty = Drawing { strokes: vec![] };
    let mut b = Battle::new_normal(&empty, &empty, 5);
    b.started = true;
    let necro = b.world.units.len();
    b.world
        .units
        .push(mk_unit(0, 0, index_of("Necromancer"), AT));
    let corpse = b.world.units.len();
    b.world
        .units
        .push(mk_unit(1, 1, index_of(brush), Vec2 { x: 210.0, y: 300.0 }));
    b.world.units[corpse].radius = radius;
    crate::sim::damage::apply(&mut b.world, corpse, 10_000.0, -1);
    b.world.records.last_blow = f32::NEG_INFINITY;
    for _ in 0..180 {
        b.tick_force(1.0 / 60.0);
    }
    (b, necro, corpse)
}

/// The production raise must give each corpse the class the bundle's `He` registration gives it.
fn check_raise(brush: &str, radius: f32, keeps_body: bool) {
    let base = index_of(brush);
    let (b, necro, _) = raise_scene(brush, radius);
    let at = b
        .world
        .units
        .iter()
        .position(|u| u.risen_from == Some(base))
        .unwrap_or_else(|| panic!("{brush}: nothing rose"));
    let z = &b.world.units[at];
    let want = if keeps_body { base } else { index_of("Zombie") };
    assert_eq!(z.def, want, "{brush}: wrong risen body");
    assert!(z.extracted_undead(), "{brush}: undead flag not set");
    assert!(
        (z.radius - radius).abs() < 1e-6,
        "{brush}: corpse radius lost"
    );
    assert_eq!(z.team, b.world.units[necro].team, "{brush}: wrong faction");
    assert_eq!(z.risen_from, Some(base));
    assert!(z.skeleton, "{brush}: skeleton bit not set");
    let hp = if keeps_body {
        UNIT_DEFS[base].hp
    } else {
        UNIT_DEFS[want].hp * (radius / UNIT_DEFS[want].radius).powi(2)
    };
    assert!((z.max_hp - hp).abs() < 1e-3, "{brush}: template hp wrong");
    let mut snap = crate::sim::snapshot::Snapshot::default();
    snap.rebuild(&b.world);
    assert!(
        snap.motion[at].undead && snap.motion[at].skeleton,
        "{brush}: look flag lost"
    );
    assert_eq!(
        snap.units[at].brush.0, want as u32,
        "{brush}: wrong risen brush"
    );
}

#[test]
fn a_raised_boar_keeps_its_body_flag_and_radius() {
    check_raise("Boar", 13.44, true);
}

#[test]
fn a_raised_rat_keeps_its_body_flag_and_radius() {
    check_raise("Rat", 4.6, true);
}

#[test]
fn a_raised_soldier_takes_the_zombie_template() {
    check_raise("Soldier", 8.63, false);
}

#[test]
fn a_raised_giant_takes_the_zombie_template() {
    check_raise("Giant", 20.0, false);
}

#[test]
fn the_risen_beasts_scene_raises_a_boar_with_its_own_body() {
    let s = crate::demo::snap_state(crate::demo::SnapState::RisenBeasts);
    let b = s.battle.as_ref().expect("the risen scene has no battle");
    let boar = index_of("Boar");
    for (i, u) in b.world.units.iter().enumerate() {
        if u.alive && u.undead && u.skeleton && u.def == boar {
            println!("raised boar slot {i} at {:?}", u.pos);
            return;
        }
    }
    panic!("the scene raised no Boar that kept its body");
}

#[test]
fn the_keep_list_matches_the_bundle_registration() {
    for n in [
        "Boar",
        "Slime",
        "Cavalry",
        "Frog",
        "Rat",
        "Ant",
        "SoldierAnt",
        "Ape",
        "ApeCavalry",
        "Alligator",
        "Cheetah",
    ] {
        assert!(
            crate::sim::defs_table::keeps_body_on_raise(n),
            "{n} keeps its body"
        );
    }
    for n in [
        "Soldier",
        "Flamethrower",
        "Sniper",
        "Roman",
        "Grenadier",
        "Archer",
        "Knight",
        "Mage",
        "Giant",
        "Necromancer",
        "Ninja",
    ] {
        assert!(
            !crate::sim::defs_table::keeps_body_on_raise(n),
            "{n} takes the template"
        );
    }
}
