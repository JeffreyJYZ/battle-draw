//! The targeted melee `X` (`c3e6031.pretty.js:15888-15900`) and the helpers it
//! calls: the shield-aware damage `r.h` (`:10990-11027`), the push `r.p`
//! (`:11236-11243`) and the blocked-hit spark `r.g` (`:11254-11266`).
//!
//! `r.B` (`:11313-11318`) redirects a blow at a climbing unit to its perch
//! unit. That unit is a Tree in the bundle, but this port keeps trees as
//! terrain (`stance_perch.rs` stores `perch = terrain index + 1`), so the
//! redirect has no counterpart; the blow lands on the climber instead.

use super::motion;
use super::voices;
use super::world::World;
use crate::audio::Sfx;
use crate::sim::fmath::Det;

/// Extracted `X`'s hardcoded melee damage (`:15892`, `r.h(t, e, 32, i)`).
pub const MELEE_DAMAGE: f32 = 32.0;

/// One targeted blow at `radius + radius + pad`. `X` itself has no reach test;
/// the brain gates the call (`:15742`, `:15768`), so `pad` is the caller's.
pub(super) fn melee(w: &mut World, i: usize, target: Option<usize>, pad: f32) {
    let Some(t) = target else { return };
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    let d = dx.det_hypot(dy).max(0.001);
    if d > w.units[i].radius + w.units[t].radius + pad || !w.units[t].alive {
        return;
    }
    // `r.h` returns the shield multiplier `c` (1 unblocked).
    let shield = super::damage::apply(w, t, MELEE_DAMAGE, i as i32);
    let nx = dx / d;
    let ny = dy / d;
    // `r.p` (`:11236-11243`, called with `100 * c, 0.25 * c`): a climbing victim
    // is skipped whole, else the push is divided by its mass.
    if w.units[t].stance.climb <= 0.0 {
        let mass = motion::motion_for(w.units[t].def).mass.max(0.25);
        let push = 100.0 * shield / mass;
        w.units[t].vel.x += nx * push;
        w.units[t].vel.y += ny * push;
        let stun = 0.25 * shield;
        if stun > w.units[t].stun {
            w.units[t].stun = stun;
        }
    }
    // `r.g` (`:11254-11266`): a blocked blow plays Block and raises a Spark on
    // the near side, drawing the side coin then the angle jitter. Its oil ignite
    // roll is skipped because this port has no oil field.
    if shield < 1.0 {
        let who = voices::who(&w.units[t]);
        w.sounds
            .emit_source(Sfx::Block, 1.0 - shield, w.units[t].pos.x, w.w, who);
        let ox = w.units[i].pos.x - w.units[t].pos.x;
        let oy = w.units[i].pos.y - w.units[t].pos.y;
        let len = ox.det_hypot(oy);
        let len = if len == 0.0 { 1.0 } else { len };
        let side = if w.rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
        let angle = oy.det_atan2(ox) + side * (0.9 + 0.6 * w.rng.next_f32());
        w.dust.add(
            w.units[t].pos.x + ox / len * w.units[t].radius,
            w.units[t].pos.y + oy / len * w.units[t].radius,
            angle,
            0.8,
            super::dust::DustKind::Spark,
        );
    } else {
        w.sounds.emit_source(
            Sfx::MeleeHit,
            1.0,
            w.units[t].pos.x,
            w.w,
            voices::who(&w.units[i]),
        );
    }
    // `:15895-15899`, in this order: attack pose, cooldown draw, recoil roll.
    w.units[i].stance.attack = 1.0;
    w.units[i].cooldown = w.rng.range(
        super::cavalry::MELEE_COOLDOWN.0,
        super::cavalry::MELEE_COOLDOWN.1,
    );
    if w.rng.next_f32() < super::cavalry::RECOIL_CHANCE {
        w.units[i].sub_state = 2;
        w.units[i].timer = w.time
            + w.rng
                .range(super::cavalry::RECOIL_HOLD.0, super::cavalry::RECOIL_HOLD.1);
    }
}
