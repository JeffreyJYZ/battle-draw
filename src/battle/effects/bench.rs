//! Micro-benchmark for the presentation effects: one frame's cost at a crowded field.
//!
//! `cargo test --release -- --ignored effects_bench --nocapture` prints one line. It is not
//! a wall-clock claim about the app: it measures the effects update and the field-shape
//! build, with no GPU work and no window, which is the part these modules own.

use super::*;
use crate::sim::snapshot::Snapshot;
use crate::sim::world::World;
use crate::types::Vec2;
use std::time::Instant;

/// Units in the benchmark field.
const UNITS: usize = 5000;
/// Projectiles in flight each frame.
const PROJECTILES: usize = 60;
/// Frames measured: ten seconds of play.
const FRAMES: u32 = 600;

#[test]
#[ignore]
fn effects_bench() {
    let mut w = World::new(1280.0, 720.0, 7);
    for i in 0..UNITS {
        let mut u = crate::sim::world::mk_unit(
            i as u32,
            (i % 2) as u8,
            i % 10,
            Vec2 {
                x: (i as f32 * 37.0) % 1280.0,
                y: (i as f32 * 23.0) % 720.0,
            },
        );
        // Half the field already wounded, so the flash pass has work.
        u.hp *= 0.6;
        w.units.push(u);
    }
    for i in 0..PROJECTILES {
        w.projectiles.push(crate::sim::world::Projectile {
            pos: Vec2 {
                x: (i as f32 * 19.0) % 1280.0,
                y: 300.0,
            },
            vel: Vec2 { x: 400.0, y: 0.0 },
            damage: 1.0,
            team: (i % 2) as u8,
            alive: true,
            life: 1.0,
            blast: 0.0,
            min_falloff: 0.0,
            bounces: 0,
            owner: -1,
            ..Default::default()
        });
    }

    let mut sounds = crate::audio::Events::new();
    let mut snap = Snapshot::default();
    let mut order: Vec<usize> = (0..UNITS).collect();
    // Warmup: five frames of steady state, so nothing below is a first touch.
    reset();
    for _ in 0..5 {
        frame_step(&mut w, &sounds, &mut snap, &mut order);
    }

    let t = Instant::now();
    for _ in 0..FRAMES {
        sounds.emit(crate::audio::Sfx::MeleeHit, 1.0);
        frame_step(&mut w, &sounds, &mut snap, &mut order);
    }
    let per_frame = t.elapsed().as_secs_f64() / f64::from(FRAMES);

    // Update alone, for attribution: the pools, the ring read and the emitters.
    let t2 = Instant::now();
    for _ in 0..FRAMES {
        sounds.emit(crate::audio::Sfx::MeleeHit, 1.0);
        w.time += 1.0 / 60.0;
        w.tick += 1;
        w.blasts.add((w.tick % 1280) as f32, 300.0, 40.0, w.time, 3);
        frame(|e| e.update(&w, &sounds));
    }
    let per_update = t2.elapsed().as_secs_f64() / f64::from(FRAMES);

    println!(
        "EFFECTS BENCH {UNITS} units, {PROJECTILES} projectiles, {FRAMES} frames: \
         update {:.1} us + full presentation {:.1} us per frame",
        per_update * 1e6,
        per_frame * 1e6
    );
    // The new work is the update: pools, ring read and emitters. 250 us is a 1.5 % slice of
    // a 60 Hz budget, and the full presentation (which includes the pre-existing silhouette
    // draw for 5000 units) must still leave most of the frame free.
    assert!(
        per_update < 0.00025,
        "effects update {per_update:.6} s exceeds 250 us"
    );
    assert!(
        per_frame < 0.010,
        "full presentation {per_frame:.6} s exceeds 10 ms"
    );
}

/// One presentation frame as the app runs it: advance the clock, update effects, rebuild the
/// snapshot and build the field shape. Uses the real thread-local effects, so the shape pass
/// reads the same state the app's would.
fn frame_step(
    w: &mut World,
    sounds: &crate::audio::Events,
    snap: &mut Snapshot,
    order: &mut [usize],
) {
    w.time += 1.0 / 60.0;
    w.tick += 1;
    // One kind-3 blast a frame, so the Shockwave ring's intake and draw are measured too.
    w.blasts.add((w.tick % 1280) as f32, 300.0, 40.0, w.time, 3);
    for p in &mut w.projectiles {
        p.pos.x = (p.pos.x + 6.0) % 1280.0;
    }
    frame(|e| e.update(w, sounds));
    snap.rebuild(w);
    order.sort_by(|&a, &b| {
        snap.units[a]
            .pos
            .y
            .partial_cmp(&snap.units[b].pos.y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let _ = crate::battle::field::shape(snap, order, 1280.0, 720.0);
}
