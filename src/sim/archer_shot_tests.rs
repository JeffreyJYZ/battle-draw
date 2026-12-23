//! The Archer's launch closure (`c3e6031.pretty.js:22361-22402`) and the draw /
//! volley schedule (`:22404-22415`), called through the production helpers.

use super::shot::{fire, tick};
use super::test_util::world;
use crate::sim::defs::index_of;
use crate::sim::world::{Cohort, World, mk_unit};
use crate::types::Vec2;

fn at(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

fn close(a: f32, b: f32, what: &str) {
    assert!((a - b).abs() < 1e-4, "{what}: {a} vs {b}");
}

/// The shot is a scattered arrow from the drawn muzzle, and its draws are
/// `tri`, `tri`, `signed` in that order: the whole closure is reproduced here
/// from a clone of the RNG, so a reordered draw fails.
#[test]
fn the_launch_reproduces_the_bundle_exactly() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
    w.units[i].archer.aim = at(300.0, 100.0);
    w.units[i].morale = 0.8;
    w.units[i].vel = at(30.0, -40.0);
    let mut r = w.rng.clone();
    let (ex, ey, o) = (200.0f32, 0.0f32, 200.0f32);
    let speed = 50.0f32;
    let walk = 90.0f32;
    let scale = 1.0 - 0.8 + 1.0 + speed / walk;
    let scatter = (0.05 * o + 5.0) * scale;
    let h = 300.0 + r.tri() * scatter;
    let f = 100.0 + r.tri() * scatter;
    let m = w.units[i].radius;
    let v = 100.0 + (ex / o) * m * 1.3;
    let y = 100.0 + (ey / o) * m * 1.3;
    let dist = (h - v).hypot(f - y);
    let k = 0.45 + dist / 520.0;
    let damage = 45.0 + 6.0 * r.signed();
    fire(&mut w, i);
    let p = *w.projectiles.last().expect("no arrow");
    close(p.pos.x, v, "muzzle x");
    close(p.pos.y, y, "muzzle y");
    close(p.vel.x, (h - v) / k, "vel x");
    close(p.vel.y, (f - y) / k, "vel y");
    close(p.life, k, "life");
    close(p.max_life, k, "max life");
    close(p.damage, damage, "damage");
    close(p.apex, 0.35 * dist, "apex");
}

#[test]
fn the_shot_sets_attack_cooldown_and_the_counter() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
    let ammo = w.units[i].ammo;
    fire(&mut w, i);
    close(w.units[i].cooldown, super::shot::SHOT_COOLDOWN, "cooldown");
    close(w.units[i].stance.attack, 1.0, "attack pose");
    assert_eq!(w.stats.shots, 1);
    assert_eq!(w.units[i].ammo, ammo, "the archer brain spends no ammo");
}

#[test]
fn the_shot_emits_bow_and_raises_no_noise() {
    let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
    fire(&mut w, i);
    let names: Vec<String> = (0..w.sounds.written())
        .filter_map(|s| w.sounds.kind_name(s))
        .collect();
    assert!(names.iter().any(|n| n == "Bow"), "{names:?}");
    let n = w.records.fear.sample_noise(100.0, 100.0);
    assert_eq!(n, 0.0, "the arrow splatted noise: {n}");
}

#[test]
fn an_alight_arrow_copies_the_spawners_kindled_flag() {
    for kindled in [false, true] {
        let (mut w, i, _) = world("Archer", at(100.0, 100.0), at(300.0, 100.0));
        w.units[i].kindled = kindled;
        fire(&mut w, i);
        assert_eq!(w.projectiles.last().unwrap().alight, kindled);
    }
}

fn two_archers() -> (World, usize, usize) {
    let mut w = World::new(800.0, 600.0, 3);
    w.units
        .push(mk_unit(0, 0, index_of("Archer"), at(100.0, 100.0)));
    w.units
        .push(mk_unit(1, 0, index_of("Archer"), at(120.0, 100.0)));
    w.units[0].cohort = 0;
    w.units[1].cohort = 0;
    w.cohorts.push(Cohort {
        size: 2,
        ..Cohort::default()
    });
    (w, 0, 1)
}

fn phase(i: usize) -> f32 {
    (0.618034 * i as f32) % 1.0 * 0.2
}

#[test]
fn a_member_joins_the_scheduled_volley_with_its_own_phase() {
    let (mut w, a, b) = two_archers();
    w.cohorts[0].volley_at = w.time + 0.5;
    tick(&mut w, a);
    tick(&mut w, b);
    let at = w.cohorts[0].volley_at;
    close(w.units[a].archer.draw, at + phase(a), "unit a draw");
    close(w.units[b].archer.draw, at + phase(b), "unit b draw");
    assert_ne!(phase(a), phase(b), "the per-slot phase is constant");
}

#[test]
fn a_ready_cohort_starts_the_next_volley_one_cadence_out() {
    let (mut w, a, _) = two_archers();
    w.cohorts[0].volley_at = w.time - 1.0;
    w.cohorts[0].volley_ready = w.time - 0.1;
    tick(&mut w, a);
    let at = w.cohorts[0].volley_at;
    close(at, w.time + super::DRAW_BASE, "volley at");
    close(w.cohorts[0].volley_ready, at + 1.7, "volley ready");
    close(w.units[a].archer.draw, at + phase(a), "draw");
}

#[test]
fn a_solo_archer_jitters_its_draw_from_the_rng() {
    let (mut w, a, _) = two_archers();
    w.units[a].cohort = -1;
    let mut r = w.rng.clone();
    let want = w.time + super::DRAW_BASE * r.range(0.9, 1.15);
    tick(&mut w, a);
    close(w.units[a].archer.draw, want, "solo draw");
}
