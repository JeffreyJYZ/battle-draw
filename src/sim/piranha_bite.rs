//! The Piranha's bite (`c3e6031.pretty.js:5343-5368`): `6 + 2*signed()` damage
//! at a point just in front of the victim, a Strike, and on half its bites a
//! Splash puff between the two bodies.

use crate::sim::damage;
use crate::sim::fmath::Det;
use crate::sim::kill_log::CAUSE_BLOW;
use crate::sim::world::World;
use crate::types::Vec2;

/// Extracted `Ue = 0.5` (`:5512`): the bite's splash chance.
pub const SPLASH_CHANCE: f32 = 0.5;
/// Extracted `Ve = 0.6` (`:5513`): the splash's base puff size and sound size.
pub const SPLASH_SIZE: f32 = 0.6;
/// Extracted bite cooldown `0.35 * rng.range(0.8, 1.2)` (`:5367`).
pub const COOLDOWN: f32 = 0.35;

pub(super) fn run(w: &mut World, i: usize, e: usize) {
    // `n = B.B(t, e)` (`:5346`) resolves a perched body to its tree; trees are
    // terrain here, so it is the victim itself.
    let (ex, ey, eh, er) = {
        let t = &w.units[e];
        (t.pos.x, t.pos.y, t.facing, t.radius)
    };
    // `o = x[n] - cos(heading[n]) * radius[n]`, and the same on y (`:5347-5348`).
    // This port has one drawn angle, so the victim's `facing` stands in for its
    // heading, exactly as the Alligator bite does.
    let origin = Vec2 {
        x: ex - eh.det_cos() * er,
        y: ey - eh.det_sin() * er,
    };
    let base = 6.0 + 2.0 * w.rng.signed();
    let _ = damage::apply_blast(w, e, base, i as i32, CAUSE_BLOW, origin);
    let (x, width, who) = (w.units[i].pos.x, w.w, crate::sim::voices::who(&w.units[i]));
    w.sounds
        .emit_source(crate::audio::Sfx::MeleeHit, 1.0, x, width, who);
    if w.rng.next_f32() < SPLASH_CHANCE {
        let mx = (w.units[i].pos.x + w.units[e].pos.x) * 0.5 + 4.0 * w.rng.signed();
        let my = (w.units[i].pos.y + w.units[e].pos.y) * 0.5;
        let angle = -std::f32::consts::FRAC_PI_2 + 0.6 * w.rng.signed();
        let size = SPLASH_SIZE * w.rng.range(0.7, 1.3);
        crate::sim::water_fx::splash_puff(w, Vec2 { x: mx, y: my }, angle, size);
        w.sounds
            .emit_source(crate::audio::Sfx::Splash, SPLASH_SIZE, mx, w.w, who);
    }
    w.units[i].stance.attack = 1.0;
    w.units[i].cooldown = COOLDOWN * w.rng.range(0.8, 1.2);
}
