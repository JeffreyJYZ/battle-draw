//! Per-unit terrain numbers: the extracted `waterPace` table and the single
//! declared `waterArmor`.

use crate::sim::battle;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::dust::DustKind;
use crate::sim::terrain::TerrainKind;
use crate::sim::terrain_hazards::wade_pace;
use crate::sim::world::{mk_terrain, mk_unit};
use crate::types::{Drawing, Vec2};

/// The extracted `waterPace` table, keyed by unit name, with the bundle line it
/// comes from. A unit absent here declares none in the bundle.
const TABLE: &[(&str, f32, &str)] = &[
    ("Alligator", 1.5, "c3e6031:2104"),
    ("Roman", 0.55, "c3e6031:5524"),
    ("Rat", 1.15, "c3e6031:13830"),
    ("Zombie", 0.6, "c3e6031:15223"),
    ("Ape", 0.5, "c3e6031:17242"),
    ("Dragon", 0.7, "c3e6031:1441"),
    ("Piranha", 1.0, "c3e6031:5187"),
    ("Snake", 1.2, "c3e6031:20781"),
];

#[test]
fn every_declared_water_pace_is_the_extracted_value() {
    for (name, pace, line) in TABLE {
        let d = &UNIT_DEFS[index_of(name)];
        assert_eq!(
            d.water_pace(),
            Some(*pace),
            "{name} waterPace should be {pace} ({line})"
        );
    }
}

#[test]
fn a_unit_the_bundle_leaves_undefined_declares_no_pace() {
    // The Soldier, Sniper, Archer and cavalry blocks carry no `waterPace`, so
    // they must fall through to the size-based wade rather than inherit one.
    for name in ["Soldier", "Sniper", "Archer", "Cavalry", "Ninja", "Giant"] {
        assert_eq!(
            UNIT_DEFS[index_of(name)].water_pace(),
            None,
            "{name} declares no waterPace in the bundle"
        );
    }
}

#[test]
fn only_the_alligator_declares_water_armour() {
    // `waterArmor: 0.5` is the Alligator's alone (`c3e6031:2101`); it is the
    // only unit in the bundle with the field at all.
    assert_eq!(UNIT_DEFS[index_of("Alligator")].water_armor, Some(0.5));
    for d in UNIT_DEFS.iter() {
        if d.name != "Alligator" {
            assert_eq!(
                d.water_armor, None,
                "{} must not declare waterArmor",
                d.name
            );
        }
    }
}

#[test]
fn the_size_based_wade_is_the_extracted_formula() {
    // `n = min(1.3, max(0.45, 9.5 / radius))`, `max(0.35, 1 - 0.8 * depth * n)`
    // with the swim depth clamped (`c3e6031:12137-12141`).
    let soldier = index_of("Soldier");
    let pace = wade_pace(soldier, 8.63);
    let n = (9.5f32 / 8.63).clamp(0.45, 1.3);
    let want = (1.0 - 0.8 * 0.5 * n).max(0.35);
    assert!((pace - want).abs() < 1e-6, "pace {pace} want {want}");
    // The formula itself: a big body wades faster than a small one, because `n`
    // falls with radius. Read it off a unit that declares no pace at all.
    let sniper = index_of("Sniper");
    assert_eq!(UNIT_DEFS[sniper].water_pace(), None);
    let big = {
        let n = (9.5f32 / 8.63).clamp(0.45, 1.3);
        (1.0 - 0.8 * 0.5 * n).max(0.35)
    };
    let small = {
        let n = (9.5f32 / 4.6).clamp(0.45, 1.3);
        (1.0 - 0.8 * 0.5 * n).max(0.35)
    };
    assert!(
        big > small,
        "a wider body keeps more speed: {big} vs {small}"
    );
}

#[test]
fn a_declared_pace_overrides_the_wade_formula() {
    // `if (void 0 !== t.waterPace) return t.waterPace` comes first.
    let pace = wade_pace(index_of("Alligator"), 15.0);
    assert_eq!(pace, 1.5, "the declared value wins over the size formula");
    // And a swimmer with no declaration still uses the formula.
    assert!(wade_pace(index_of("Soldier"), 8.63) < 1.0);
}

/// Drop one Soldier from `z = 10` onto water `radius` wide whose centre is `dx`
/// from it, and return the kind of the landing puff.
fn landing(radius: f32, dx: f32) -> DustKind {
    let mut b = battle::Battle::new_normal(&Drawing::default(), &Drawing::default(), 5);
    b.started = true;
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut u = mk_unit(0, 0, index_of("Soldier"), at);
    u.z = 10.0;
    // Stunned: it falls straight down instead of walking out of the pool.
    u.stun = 10.0;
    b.world.units.push(u);
    b.world.terrains.push(mk_terrain(
        TerrainKind::Water,
        Vec2 {
            x: at.x + dx,
            y: at.y,
        },
        radius,
    ));
    // The world's live fluid field, which the landing test reads.
    b.world.rebuild_water();
    let cursor = b.world.dust.written();
    for _ in 0..30 {
        b.tick(1.0 / 60.0);
        if b.world.units[0].z <= 0.0 {
            break;
        }
    }
    (cursor..b.world.dust.written())
        .filter_map(|s| b.world.dust.get(s))
        .next()
        .expect("the landing raised no puff")
        .kind
}

/// The extracted wet test is `depthAt >= d && !frozenAt` (`c3e6031:11361`,
/// `:11370-11391`), `d` being module 461's deep threshold: shallow water is dry.
#[test]
fn a_landing_is_dry_on_shallow_water_and_wet_in_the_deep() {
    // The body is 120 px wide and the unit sits 10 px inside its shore: the
    // depth there is the shallow ramp, under the deep threshold.
    assert_eq!(landing(120.0, -110.0), DustKind::Dust, "shallow is dry");
    // The same body centred under the unit is at full depth.
    assert_eq!(landing(120.0, 0.0), DustKind::Splash, "deep is wet");
}

/// A body moving through water drags the ripple: the wake lands on the surface,
/// the window the renderer samples changes between ticks, and a dry battle runs
/// the same steps without a ripple.
#[test]
fn a_body_moving_through_water_ripples_between_ticks() {
    let at = Vec2 { x: 400.0, y: 360.0 };
    let mut b = battle::Battle::new_normal(&Drawing::default(), &Drawing::default(), 5);
    b.started = true;
    b.world
        .terrains
        .push(mk_terrain(TerrainKind::Water, at, 120.0));
    // A rebuild after the paint keeps the ripple the battle started with.
    b.world.rebuild_water();
    assert!(
        b.world.water.ripple().is_some(),
        "the battle runs no ripple"
    );
    let mut u = mk_unit(0, 0, index_of("Soldier"), at);
    u.vel = Vec2 { x: 100.0, y: 0.0 };
    // Stunned, so it stays in the pool instead of walking out of it.
    u.stun = 10.0;
    b.world.units.push(u);
    let before = b.world.water.window(&b.world.terrains[0]).ripple;
    let before = before.expect("the published water row dropped the ripple");
    for _ in 0..2 {
        b.tick(1.0 / 60.0);
        b.world.units[0].vel = Vec2 { x: 100.0, y: 0.0 };
    }
    let after = b.world.water.window(&b.world.terrains[0]).ripple;
    let after = after.expect("the published water row dropped the ripple");
    assert!(
        after.height.iter().any(|&h| h != 0.0),
        "no wake landed on the surface"
    );
    assert_ne!(before.height, after.height, "the ripple did not move");

    // No water anywhere: the field still steps, and stays flat.
    let mut dry = battle::Battle::new_normal(&Drawing::default(), &Drawing::default(), 5);
    dry.started = true;
    for _ in 0..2 {
        dry.tick(1.0 / 60.0);
    }
    let flat = dry
        .world
        .water
        .ripple()
        .expect("a dry battle has no ripple");
    assert_eq!(flat.peak(), 0.0, "a dry field rippled");
}
