//! Swept bullet hat knock, split from [`super::projectile_step`] so the step
//! stays under the repo's 200-line cap. Reuses the blast's `hatless` bit and
//! `HatOff` sound, the state and sound half of `At` (`c3:11284-11291`). No
//! physical flying-hat pool and no RNG draw.

use super::world::World;

/// `d >= 50` in `d >= 50 && l > 0.5` (`c3:6397`); the same damage threshold
/// the landed bullet stun uses (`c3:6395`).
pub const HAT_KNOCK_DAMAGE: f32 = 50.0;
/// `l > 0.5` (`c3:6397`), where `l` is `B.h`'s shield multiplier.
pub const HAT_KNOCK_BLOCKED: f32 = 0.5;
/// `At`'s default `r = 1` (`c3:11286`), the magnitude of its `HatOff`.
pub const HAT_OFF_SIZE: f32 = 1.0;

/// `Object(B.o)(t, Y, N / h, I / h)` at `c3:6397`. The bundle's `rng` and
/// `t.hats` arms (`c3:11292-11311`) stay absent as in the landed blast knock.
pub fn knock(w: &mut World, j: usize, damage: f32, blocked: f32) {
    if damage < HAT_KNOCK_DAMAGE || blocked <= HAT_KNOCK_BLOCKED {
        return;
    }
    if !super::defs::UNIT_DEFS[w.units[j].def].hat || w.units[j].hatless {
        return;
    }
    w.units[j].hatless = true;
    let x = w.units[j].pos.x;
    w.sounds.emit_source(
        crate::audio::Sfx::HatOff,
        HAT_OFF_SIZE,
        x,
        w.w,
        crate::audio::Who::NONE,
    );
}

#[cfg(test)]
#[path = "bullet_hat_knock_tests.rs"]
mod tests;
