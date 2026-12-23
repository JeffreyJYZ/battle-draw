//! The Cheetah's contact blow `T` (`c3e6031.pretty.js:23412-23437`), its
//! undead bite `R` (`:23438-23440`) and the shared push `r.p` it calls
//! (`:11236-11243`).

use super::{SUB_BITE, reset, set_state};
use crate::audio::Sfx;
use crate::sim::motion;
use crate::sim::state;
use crate::sim::world::World;

/// The contact blow. `leap` selects the 25-damage maul over the 15-damage bite
/// and turns on the aimed shield probe. `nx, ny` is the unit direction from the
/// Cheetah to its victim.
pub fn contact(w: &mut World, i: usize, e: usize, nx: f32, ny: f32, leap: bool) {
    // `r.B` (`:11313-11318`) redirects a blow at a climbing body to its perch.
    // A perch is terrain here, so the redirect has no counterpart and the blow
    // lands on the climber, as in `cavalry_x`.
    w.units[i].stance.attack = 1.0;
    let x = w.units[e].pos.x;
    w.sounds.emit_source(
        Sfx::MeleeHit,
        1.0,
        x,
        w.w,
        crate::sim::voices::who(&w.units[i]),
    );
    let mass = motion::motion_for(w.units[e].def).mass;
    if mass >= 3.0 {
        // A heavy body: 20 damage, then a scaled shove and stun, and the
        // Cheetah drops the engagement.
        let m = crate::sim::damage::apply(w, e, 20.0, i as i32);
        undead_drain(w, i, e, m);
        push(w, e, nx, ny, 60.0 * m, 0.15 * m);
        reset(w, i);
        return;
    }
    let m = if leap {
        // `r.h(t, e, 25, i, x[e], y[e])`: the probe point is the victim itself.
        crate::sim::damage::apply_blast(
            w,
            e,
            25.0,
            i as i32,
            crate::sim::kill_log::CAUSE_BLOW,
            w.units[e].pos,
        )
    } else {
        crate::sim::damage::apply(w, e, 15.0, i as i32)
    };
    undead_drain(w, i, e, m);
    if m < 0.5 || w.units[e].hp <= 0.0 {
        // A glancing or lethal blow: a short shove and no hold.
        push(w, e, nx, ny, 120.0 * m * 0.5, 0.2);
        reset(w, i);
        return;
    }
    // A clean hit: pin the victim, hold the bite for 0.95 s and maul.
    push(w, e, nx, ny, 120.0, 1.25);
    w.units[i].cheetah.sub_state = SUB_BITE;
    w.units[i].cheetah.timer = w.time + 0.95;
    w.units[i].cooldown = 0.3;
    set_state(w, i, state::ENGAGE);
}

/// Extracted `R` (`:23438-23440`): an undead biter passes its infection on.
/// The Cheetah's own look is not undead (only the Zombie brush declares it,
/// `:5134`), so this is inert for a Cheetah unless a risen body carries the
/// flag; the guard is kept so the arm is faithful rather than dropped.
pub fn undead_drain(w: &mut World, attacker: usize, victim: usize, shield: f32) {
    if w.units[attacker].undead {
        crate::sim::specials_apply::infect(w, victim, attacker, 0.5 * shield);
    }
}

/// Extracted `r.p` (`:11236-11243`): a climbing body is skipped whole, else the
/// shove is `force / max(0.25, mass)` along the unit direction and the stun is
/// the larger of the two.
fn push(w: &mut World, e: usize, nx: f32, ny: f32, force: f32, stun: f32) {
    if w.units[e].stance.climb > 0.0 {
        return;
    }
    let mass = motion::motion_for(w.units[e].def).mass.max(0.25);
    let l = force / mass;
    w.units[e].vel.x += nx * l;
    w.units[e].vel.y += ny * l;
    if stun > w.units[e].stun {
        w.units[e].stun = stun;
    }
}
