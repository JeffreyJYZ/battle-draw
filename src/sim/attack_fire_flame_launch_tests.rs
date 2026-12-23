//! Production pins for the Flamethrower's own launch closure
//! (`c3e6031.pretty.js:4844-4871`) and the shared gun controls it must not
//! move. Every case drives `attack_fire::fire` on real `World`/`mk_unit`.

use crate::sim::attack_fire::fire;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::fmath::Det;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;
// Independent oracles read off the bundle, never the production constants:
// a test that asserts the constant it consumes passes on any mutation.
const MUZZLE: f32 = 1.7; // c3:4854-4856
const COOLDOWN: f32 = 1.0 / 30.0; // c3:4766, :4870
const DAMAGE: f32 = 2.0; // c3:4860
const NOISE: f32 = 0.03; // c3:4866
const NOISE_RADIUS: f32 = 180.0; // c3:4866
const LEAD_CAP: f32 = 0.3; // c3:4835
const EMPTY_RELOAD: f32 = 2.2; // c3:4847

/// A Flamethrower at (400, 400) and a Dragon at `tx` moving `tvy` sideways.
fn duel(seed: u64, tx: f32, tvy: f32) -> (World, usize, usize) {
    let mut w = World::new(1200.0, 800.0, seed);
    let a = mk_unit(0, 0, index_of("Flamethrower"), Vec2 { x: 400.0, y: 400.0 });
    let b = mk_unit(1, 1, index_of("Dragon"), Vec2 { x: tx, y: 400.0 });
    w.units.push(a);
    w.units.push(b);
    w.units[1].vel = Vec2 { x: 0.0, y: tvy };
    (w, 0, 1)
}

fn block(w: &World, i: usize) -> crate::sim::projectile_def::ProjectileDef {
    UNIT_DEFS[w.units[i].def]
        .projectile
        .clone()
        .expect("projectile block")
}

/// The bundle's own flame lead, `l = min(d/300, 0.3)` (`c3:4835-4836`).
fn capped_aim(w: &World, i: usize, t: usize) -> f32 {
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    let lead = (dx.det_hypot(dy) / 300.0).min(LEAD_CAP);
    (dy + w.units[t].vel.y * lead).det_atan2(dx + w.units[t].vel.x * lead)
}

#[test]
fn the_launch_is_the_bundle_closure_exactly() {
    // 400 px away and moving 132 px/s: the uncapped lead would be 1.33 s, the
    // bundle's 0.3 s, and the aim differs by more than the 0.3 gate.
    let (mut w, i, t) = duel(0x51a3, 800.0, 132.0);
    let aim = capped_aim(&w, i, t);
    w.units[i].facing = aim;
    let p = block(&w, i);
    let mut expect = w.rng.clone();
    let angle = aim + expect.tri() * p.spread();
    let speed = 300.0 * expect.range(0.85, 1.1);
    let life = 0.5 * expect.range(0.85, 1.1);
    fire(&mut w, i, t, &p, 1.0);
    assert_eq!(w.projectiles.len(), 1, "the capped lead held fire");
    let s = &w.projectiles[0];
    assert_eq!(s.damage, DAMAGE, "c3:4860");
    // 2026-12-23: the closure never sets alight; spawn default is 0
    // (`c3:12708`), and `:1986` is the Dragon's fireball.
    assert!(!s.alight, "the flame closure set alight");
    assert_eq!(s.owner, i as i32);
    assert_eq!(s.team, w.units[i].team);
    assert_eq!(
        (s.blast, s.apex, s.trail, s.bounces, s.penetration, s.scale),
        (0.0, 0.0, 0.0, 0, 1.0, 1.0),
        "spawn defaults c3:12697-12724"
    );
    let (cx, cy) = (angle.det_cos(), angle.det_sin());
    assert!((s.vel.x - cx * speed).abs() < 1e-4, "vx {}", s.vel.x);
    assert!((s.vel.y - cy * speed).abs() < 1e-4, "vy {}", s.vel.y);
    assert!((s.life - life).abs() < 1e-6, "life {} want {life}", s.life);
    let r = w.units[i].radius;
    assert!(
        (s.pos.x - (400.0 + cx * r * MUZZLE)).abs() < 1e-4,
        "muzzle x {}",
        s.pos.x
    );
    assert!(
        (s.pos.y - (400.0 + cy * r * MUZZLE)).abs() < 1e-4,
        "muzzle y {} carries a height offset",
        s.pos.y
    );
    assert_eq!(w.units[i].cooldown, COOLDOWN, "Ae = 1/30, c3:4766");
    assert_eq!(w.units[i].ammo, 89.0);
    assert_eq!(w.rng.next_f32(), expect.next_f32(), "draw count or order");
}

#[test]
fn the_noise_splat_is_the_bundle_point_oh_three_at_one_eighty() {
    let (mut w, i, t) = duel(7, 470.0, 0.0);
    let (mut c, ci, _) = duel(7, 470.0, 0.0);
    let p = block(&w, i);
    fire(&mut w, i, t, &p, 1.0);
    c.records
        .fear
        .splat_noise(c.units[ci].pos.x, c.units[ci].pos.y, NOISE, NOISE_RADIUS);
    assert!(c.records.fear.sample_noise(400.0, 400.0) > 0.0);
    for (x, y) in [
        (400.0, 400.0),
        (410.0, 395.0),
        (470.0, 400.0),
        (320.0, 400.0),
    ] {
        assert_eq!(
            w.records.fear.sample_noise(x, y),
            c.records.fear.sample_noise(x, y),
            "noise at {x},{y}"
        );
    }
}

#[test]
fn the_pose_is_set_only_on_a_real_launch() {
    let (mut w, i, t) = duel(11, 470.0, 0.0);
    let p = block(&w, i);
    fire(&mut w, i, t, &p, 1.0);
    assert_eq!(w.units[i].stance.attack, 1.0, "a launch takes no pose");

    // Empty magazine: the fixed 2.2 reload, no pose, no draw (`c3:4847`).
    let (mut w, i, t) = duel(11, 470.0, 0.0);
    w.units[i].ammo = 0.0;
    let mut expect = w.rng.clone();
    fire(&mut w, i, t, &p, 1.0);
    assert_eq!(w.units[i].reload, EMPTY_RELOAD);
    assert_eq!(w.units[i].stance.attack, 0.0, "an empty shot struck a pose");
    assert_eq!(w.rng.next_f32(), expect.next_f32());

    // Aim gate: the target is behind, the body faces +x.
    let (mut w, i, t) = duel(11, 330.0, 0.0);
    let mut expect = w.rng.clone();
    fire(&mut w, i, t, &p, 1.0);
    assert!(w.projectiles.is_empty(), "a held aim fired");
    assert_eq!(w.units[i].stance.attack, 0.0, "a held aim struck a pose");
    assert_eq!(w.units[i].ammo, 90.0);
    assert_eq!(w.rng.next_f32(), expect.next_f32());

    // A running reload returns before everything.
    let (mut w, i, t) = duel(11, 470.0, 0.0);
    w.units[i].reload = 1.0;
    let mut expect = w.rng.clone();
    fire(&mut w, i, t, &p, 1.0);
    assert!(w.projectiles.is_empty(), "a reloading flame fired");
    assert_eq!(w.units[i].stance.attack, 0.0);
    assert_eq!(w.rng.next_f32(), expect.next_f32());
}

#[test]
fn the_launch_counts_no_shot_and_stamps_no_fired_at() {
    // The closure `c3:4866-4870` has no `stats.shots++` and no
    // `u.firedAt = time`, unlike the shared shot (`:11492`, `:11495`).
    let (mut w, i, t) = duel(13, 470.0, 0.0);
    w.units[i].fired_at = 3.0;
    let shots = w.stats.shots;
    let p = block(&w, i);
    fire(&mut w, i, t, &p, 1.0);
    assert_eq!(w.stats.shots, shots, "the flame counted a shot");
    assert_eq!(w.units[i].fired_at, 3.0, "the flame stamped firedAt");
}

#[test]
fn the_closure_runs_through_attack_ctx_at_thirty_a_second() {
    let (mut w, i, t) = duel(17, 470.0, 0.0);
    w.units[i].facing = 0.0;
    crate::sim::attack::attack_ctx(&mut w, i, Some(t), DT, true);
    assert_eq!(w.projectiles.len(), 1);
    assert_eq!(w.units[i].cooldown, COOLDOWN);
    // One tick of 1/60 leaves the 1/30 cooldown positive: the next tick holds.
    crate::sim::attack::attack_ctx(&mut w, i, Some(t), DT, true);
    assert_eq!(w.projectiles.len(), 1, "the fixed cooldown did not hold");
}
