//! The Giant's second swing: the wide frontal blow it makes at anything that
//! is not a hill or a much smaller body.
//!
//! Extracted from sub-state `1`'s strike (`c3e6031.pretty.js:21509-21567`):
//! the reach is `radius + 22` (plus the victim's radius), the cone is `±1.1`
//! around the heading, damage is `(75 + 8 * rng.signed()) * m` where `m` is
//! `1.6` while the Giant carries a tree (`role > 0`) and `1` otherwise, and each
//! victim takes a toss (`170 * k`, `420 * k`) when it is light, hurt and rolls
//! under `0.5`, else a push (`260 * k`, `0.5 * k`). It ends with a Dust puff of
//! `2.2`, a kind-3 blast of `34`, ice harm at `0.8 * radius`, a `Strike` at
//! size `2` and a Shockwave ring for that blast (`:27872-27887`).
//!
//! `role > 0` is the Giant's tree-carrying branch (`:21957`): a carried tree
//! reaches [`CLUB_REACH`] farther and hits [`CLUB_DAMAGE`] times as hard.

use super::damage;
use super::defs::UNIT_DEFS;
use super::motion;
use super::water_fx;
use super::world::{UnitKind, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// Extracted `d = 22` (`:21521`): reach on top of both radii.
pub const SWING_REACH: f32 = 22.0;
/// Extracted `:21521-21522`: the tree club's extra reach and damage factor.
pub const CLUB_REACH: f32 = 10.0;
pub const CLUB_DAMAGE: f32 = 1.6;
/// Extracted `:21539`: the swing's half-cone, radians.
pub const SWING_CONE: f32 = 1.1;
/// Extracted `:21556`: the effect blast's radius.
pub const SWING_BLAST: f32 = 34.0;
/// Extracted `:21562`: `O.a(75)` is `75 / 20`.
pub const SWING_ICE_STRENGTH: f32 = 75.0 / 20.0;
/// Extracted `:21564`: the strike's sound size.
pub const SWING_SOUND: f32 = 2.0;

/// Run the second swing for Giant `i`. Returns how many bodies it reached, 0
/// for any other brush.
pub fn swing(w: &mut World, i: usize) -> usize {
    if w.units[i].kind != UnitKind::Giant {
        return 0;
    }
    let (x, y, heading, radius, team) = {
        let u = &w.units[i];
        (u.pos.x, u.pos.y, u.facing, u.radius, u.team)
    };
    let (hx, hy) = (heading.det_cos(), heading.det_sin());
    let club = w.units[i].giant.role > 0;
    let reach = SWING_REACH + if club { CLUB_REACH } else { 0.0 };
    let power = if club { CLUB_DAMAGE } else { 1.0 };
    let damage_base = UNIT_DEFS[w.units[i].def].damage_per_hit.unwrap_or(0.0);
    let damage_jitter = UNIT_DEFS[w.units[i].def].damage_jitter.unwrap_or(0.0);
    let mut hit = 0;
    let n = w.units.len();
    for j in 0..n {
        if j == i || !w.units[j].alive || w.units[j].hp <= 0.0 || w.units[j].team == team {
            continue;
        }
        let dx = w.units[j].pos.x - x;
        let dy = w.units[j].pos.y - y;
        let d = dx.det_hypot(dy).max(0.001);
        if d > radius + w.units[j].radius + reach {
            continue;
        }
        if motion::shortest_angle(dy.det_atan2(dx) - heading).abs() > SWING_CONE {
            continue;
        }
        let base = (damage_base + damage_jitter * w.rng.signed()) * power;
        let k = damage::apply(w, j, base, i as i32);
        if w.units[i].burning > 0.0 {
            super::fire::kindle(w, j, super::fire::IGNITE_SECONDS);
        }
        let mass = motion::motion_for(w.units[j].def).mass;
        // The shove is mostly along the heading, canted to the victim's side
        // (`:335-337`): `R` is which side, `L`/`N` the unit direction.
        let side = if hx * dy - hy * dx >= 0.0 { 1.0 } else { -1.0 };
        let dir = Vec2 {
            x: 0.8 * hx - hy * side * 0.6,
            y: 0.8 * hy + hx * side * 0.6,
        };
        if mass < super::anim::EAT_MASS && k > 0.6 && w.rng.next_f32() < 0.5 {
            super::toss::toss(w, j, dir.x, dir.y, 170.0 * k, 420.0 * k);
        } else {
            super::explosion::knockback(w, j, dir, 260.0 * k, 0.5 * k);
        }
        hit += 1;
    }
    // The blast sits `radius + 0.7 * d` ahead of the body (`:21552-21554`).
    let at = Vec2 {
        x: x + hx * (radius + 0.7 * reach),
        y: y + hy * (radius + 0.7 * reach),
    };
    super::dust::swing(&mut w.dust, at.x, at.y);
    w.blasts.add(at.x, at.y, SWING_BLAST, w.time, 3);
    if w.ice.cells() > 0 {
        w.ice.harm(
            at,
            0.8 * radius,
            (SWING_ICE_STRENGTH * power - 1.0) * 0.3,
            0.5,
        );
    }
    water_fx::blast(w, at, SWING_BLAST, 3);
    let who = super::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::MeleeHit, SWING_SOUND, at.x, w.w, who);
    hit
}
