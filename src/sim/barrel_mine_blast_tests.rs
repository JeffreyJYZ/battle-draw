//! Fail-on-old production tests for the 2026-12-16 Barrel/Mine blast routing
//! (`c3:18086-18097`, `:20041-20052`, applier `:11103-11205`). Behavioural
//! asserts use the bundle's literals, so they compile and fail on the old tree;
//! the descriptor pin is the companion that names the new constants.

use super::blasts::apply_mines;
use super::defs::index_of;
use super::rng::Rng;
use super::specials;
use super::specials_apply::barrel_death;
use super::terrain::{MINE_RADIUS, TerrainKind};
use super::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

const CENTRE: Vec2 = Vec2 { x: 100.0, y: 100.0 };

fn body(w: &mut World, at: Vec2) -> usize {
    let i = w.units.len();
    w.units.push(mk_unit(i as u32, 1, index_of("Soldier"), at));
    w.units[i].hp = 1e6;
    w.units[i].max_hp = 1e6;
    i
}

#[test]
fn barrel_blast_pushes_and_stuns_within_the_padded_reach() {
    let mut w = World::new(400.0, 400.0, 1);
    let i = body(&mut w, CENTRE);
    let radius = w.units[i].radius;
    w.units[i].pos.x = CENTRE.x + 70.0 + radius - 1.0;
    barrel_death(&mut w, CENTRE);
    assert!(w.units[i].hp < 1e6, "the padded shell took no damage");
    assert!(
        w.units[i].vel.x != 0.0 || w.units[i].vel.y != 0.0,
        "the padded shell got no push"
    );
    assert!(w.units[i].stun > 0.0, "the padded shell got no stun");
}

#[test]
fn barrel_blast_noise_and_ice() {
    let mut w = World::new(400.0, 400.0, 1);
    w.terrains.push(mk_terrain(TerrainKind::Ice, CENTRE, 40.0));
    w.rebuild_water();
    let before = w.ice.cells();
    assert!(before > 0, "no ice was painted");
    barrel_death(&mut w, CENTRE);
    assert!(w.ice.cells() < before, "the blast did not crack the ice");
    assert!(
        w.records.fear.sample_noise(CENTRE.x, CENTRE.y) > 1.0,
        "no 1.2 noise splat over radius 480"
    );
}

#[test]
fn a_barrel_tossed_victim_loses_its_hat() {
    let mut w = World::new(400.0, 400.0, 1);
    let i = body(
        &mut w,
        Vec2 {
            x: CENTRE.x + 20.0,
            y: CENTRE.y,
        },
    );
    // The hat roll is the first sim rng draw in `explode`: pick a seed whose
    // first value is under the bundle's 0.7 so the assertion is deterministic.
    for seed in 1..1000u64 {
        let mut probe = Rng::new(seed);
        if probe.next_f32() < 0.7 {
            w.rng = Rng::new(seed);
            break;
        }
    }
    barrel_death(&mut w, CENTRE);
    assert!(w.units[i].hatless, "the toss did not knock off the hat");
    assert_eq!(
        w.sounds.kind_name(w.sounds.written() - 1).as_deref(),
        Some("HatOff"),
        "HatOff was not the last event"
    );
}

#[test]
fn mine_blast_reaches_46_not_9_45() {
    let mut w = World::new(400.0, 400.0, 1);
    w.terrains
        .push(mk_terrain(TerrainKind::Mines, CENTRE, MINE_RADIUS));
    body(&mut w, CENTRE);
    let victim = body(
        &mut w,
        Vec2 {
            x: CENTRE.x + 40.0,
            y: CENTRE.y,
        },
    );
    let reach = 46.0 + w.units[victim].radius;
    let expected = 130.0 * (1.0 - 40.0 / reach).max(0.2);
    // Re-recorded 2026-12-16 for the Mine arm fuse
    // (`docs/reports/2026-12-16-mine-fuse-fixes.md`): the first pass arms with
    // `m = 0.4` (`c3:20037`) and emits MineArm; the 24 fuse ticks finish on
    // pass 25. The damage, push, stun and consumption assertions are unchanged.
    apply_mines(&mut w);
    assert!(
        w.terrains.iter().any(|t| t.kind == TerrainKind::Mines),
        "contact detonated the mine before its fuse"
    );
    assert_eq!(w.units[victim].hp, 1e6, "contact blasted before the fuse");
    for _ in 0..24 {
        apply_mines(&mut w);
    }
    let lost = 1e6 - w.units[victim].hp;
    assert!(
        (lost - expected).abs() < 1.0,
        "mine dealt {lost} not {expected}"
    );
    assert!(
        w.units[victim].vel.x > 0.0,
        "the 40 px victim was not pushed"
    );
    assert!(
        w.units[victim].stun > 0.0,
        "the 40 px victim was not stunned"
    );
    assert!(!w.terrains.iter().any(|t| t.kind == TerrainKind::Mines));
}

#[test]
fn wet_barrel_blast_is_damped() {
    let at = Vec2 {
        x: CENTRE.x + 10.0,
        y: CENTRE.y,
    };
    let mut dry = World::new(400.0, 400.0, 1);
    let d = body(&mut dry, at);
    barrel_death(&mut dry, CENTRE);

    let mut wet = World::new(400.0, 400.0, 1);
    wet.terrains
        .push(mk_terrain(TerrainKind::Water, CENTRE, 200.0));
    wet.rebuild_water();
    let t = body(&mut wet, at);
    barrel_death(&mut wet, CENTRE);

    let dry_lost = 1e6 - dry.units[d].hp;
    let wet_lost = 1e6 - wet.units[t].hp;
    assert!(
        (wet_lost - 0.4 * dry_lost).abs() < 1.0,
        "wet {wet_lost} is not 0.4 of dry {dry_lost}"
    );
}

#[test]
fn barrel_and_mine_descriptors_match_the_bundle() {
    assert_eq!(specials::BARREL_BLAST_RADIUS, 70.0);
    assert_eq!(specials::BARREL_BLAST_DAMAGE, 110.0);
    assert_eq!(specials::BARREL_PUSH, 260.0);
    assert_eq!(specials::BARREL_STUN, 0.6);
    assert_eq!(specials::BARREL_NOISE_RADIUS, 480.0);
    assert_eq!(specials::BARREL_TOSS_UP, 540.0);
    assert_eq!(specials::BARREL_TOSS_SPEED, 230.0);
    assert_eq!(specials::BARREL_TOSS_FROM, 0.3);
    assert_eq!(specials::BARREL_HAT_CHANCE, 0.7);
    assert_eq!(MINE_RADIUS, 9.45);
    assert_eq!(specials::MINE_BLAST_RADIUS, 46.0);
    assert_eq!(specials::MINE_BLAST_DAMAGE, 130.0);
    assert_eq!(specials::MINE_MIN_FALLOFF, 0.2);
    assert_eq!(specials::MINE_PUSH, 220.0);
    assert_eq!(specials::MINE_STUN, 0.5);
    assert_eq!(specials::MINE_NOISE_RADIUS, 380.0);
    assert_eq!(specials::MINE_TOSS_UP, 520.0);
    assert_eq!(specials::MINE_TOSS_SPEED, 150.0);
    assert_eq!(specials::MINE_TOSS_FROM, 0.35);
    assert_eq!(specials::MINE_HAT_CHANCE, 0.6);
}
