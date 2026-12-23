//! The Ape's landing slam (`c3e6031.pretty.js:17316-17372`): the touchdown of
//! the perch leap damages, shoves and stuns everything under it, then rings a
//! blast and dust and leaves a follow-up strike on a short timer.

use super::{
    SLAM_BLAST, SLAM_BLAST_KIND, SLAM_DAMAGE, SLAM_PUSH, SLAM_STUN, SLAM_TRAMPLE, SMASH_TIME,
    SUB_STRIKE, push, rage,
};
use crate::sim::dust::DustKind;
use crate::sim::fmath::Det;
use crate::sim::world::World;
use crate::types::Vec2;

pub(super) fn run(w: &mut World, i: usize) {
    w.units[i].sub_state = SUB_STRIKE;
    w.units[i].timer = w.time + 0.4 * SMASH_TIME;
    w.units[i].stun = 0.0;
    let rad = w.units[i].radius;
    let reach = 1.4 * rad;
    let pos = w.units[i].pos;
    let mut best = 0.0f32;
    for e in 0..w.units.len() {
        if e == i
            || w.units[e].hp <= 0.0
            || w.units[e].airborne()
            || w.units[e].team == w.units[i].team
        {
            continue;
        }
        let dx = w.units[e].pos.x - pos.x;
        let dy = w.units[e].pos.y - pos.y;
        let d = dx.det_hypot(dy).max(0.001);
        if d > reach + w.units[e].radius {
            continue;
        }
        // `r.B` would redirect a climber's blow to its tree; a perch is
        // terrain here, so the body is the target.
        let hit = w.rng.signed();
        let shield = crate::sim::damage::apply(w, e, SLAM_DAMAGE + 6.0 * hit, i as i32);
        best = best.max(shield);
        if w.units[e].hp > 0.0 {
            push(
                w,
                e,
                Vec2 {
                    x: dx / d,
                    y: dy / d,
                },
                SLAM_PUSH * shield,
                SLAM_STUN * shield,
            );
        }
    }
    let who = crate::sim::voices::who(&w.units[i]);
    if best > 0.0 {
        w.sounds.emit_source(
            crate::audio::Sfx::Trample,
            SLAM_TRAMPLE * best,
            pos.x,
            w.w,
            who,
        );
    }
    rage(w, i);
    // `E.a(N) = 3`, and `E.c` folds `(damage - 1) * 0.3` into ice harm.
    w.ice.harm(pos, reach, 0.6, 0.5);
    for _ in 0..4 {
        let ox = w.rng.signed();
        let oy = w.rng.signed();
        let angle = w.rng.next_f32() * std::f32::consts::PI * 2.0;
        w.dust.add(
            pos.x + ox * rad * 0.6,
            pos.y + oy * rad * 0.3,
            angle,
            1.2,
            DustKind::Dust,
        );
    }
    w.blasts
        .add(pos.x, pos.y, SLAM_BLAST, w.time, SLAM_BLAST_KIND);
    w.sounds
        .emit_source(crate::audio::Sfx::MeleeHit, 1.2, pos.x, w.w, who);
    w.units[i].stance.attack = 1.0;
}
