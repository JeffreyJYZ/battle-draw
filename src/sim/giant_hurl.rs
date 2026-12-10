//! The Giant's hurl, sub-state `N` (`c3e6031.pretty.js:21768-21782`,
//! `:21860-21883`): a light victim is grabbed, held in front of the mouth on a
//! rising arc, then swallowed for a 160 HP meal.
//!
//! The trigger rides the Giant's ordinary attack branch: once it is engaged,
//! aimed and off cooldown, a victim lighter than `2.5` mass that is grounded,
//! not a prop, and wins a `0.2` roll is grabbed instead of swung at. The hold
//! runs `R = 1.3 s`; its progress drives the lift `L = 0.2`, the radius shrink
//! over the next `0.8`, and the arc height. At the end the Giant puffs Smoke,
//! heals, and eats the victim (`w.c`, `:13646-13658`). If the grab breaks early
//! (the victim dies, or the Giant loses it) `Y` puts the body back and lets it
//! fall.

use crate::sim::fmath::Det;
use crate::sim::world::World;

/// Sub-state `N`: a light victim is held up and then swallowed.
pub const PHASE_HURL: u8 = 4;
/// Extracted `R = 1.3` (`:21340`): how long the hurl holds its victim.
pub const HURL_TIME: f32 = 1.3;
/// Extracted `L = 0.2` (`:21341`): the lift's share of the hold, and the ramp
/// that follows it (`(n - L) / 0.8`, `:21799`).
pub const HURL_LIFT: f32 = 0.2;
pub const HURL_RAMP: f32 = 0.8;
/// Extracted grab roll `rng.next() < 0.2` and mass limit `mass < 2.5`
/// (`:21768-21771`), and the Giant's heal on swallowing (`:21827`).
pub const HURL_CHANCE: f32 = 0.2;
pub const HURL_MASS: f32 = 2.5;
pub const HURL_HEAL: f32 = 160.0;
/// The Smoke puff at the release (`:21819-21826`), recorded as Dust here.
pub const HURL_PUFF: f32 = 0.8;

/// Try to start a hurl on `t`. Returns true when it did, so the caller skips
/// the swing.
pub fn begin(w: &mut World, i: usize, t: usize) -> bool {
    let (mass, airborne, prop, radius) = {
        let v = &w.units[t];
        (
            crate::sim::motion::motion_for(v.def).mass,
            v.airborne(),
            v.is_prop(),
            v.radius,
        )
    };
    if mass >= HURL_MASS || airborne || prop || w.rng.next_f32() >= HURL_CHANCE {
        return false;
    }
    w.units[i].cooldown = w.units[i].cooldown.max(HURL_TIME + 0.3);
    let g = &mut w.units[i].giant;
    g.phase = PHASE_HURL;
    g.timer = w.time + HURL_TIME;
    g.held = Some(t);
    // `c.r(u, e)` (`:21780`): the victim loses any perch it stood on.
    w.units[t].stance.climb = 0.0;
    w.units[t].held = Some(radius);
    w.units[t].hurled = true;
    true
}

/// The hurl's carry (`:21789-21830`): hold the victim, then swallow it.
pub fn run(w: &mut World, i: usize) {
    let Some(v) = w.units[i].giant.held else {
        w.units[i].giant.phase = super::PHASE_NONE;
        return;
    };
    // `n = D(t, i) - 2` is the elapsed share of `R` (`:21860-21861`).
    let n = ((w.time - (w.units[i].giant.timer - HURL_TIME)) / HURL_TIME).clamp(0.0, 1.0);
    if !w.units[v].alive || w.units[v].hp <= 0.0 {
        // `Y` (`:21880-21888`): the grab is lost, the body is put back.
        release(w, v);
        w.units[i].giant.phase = super::PHASE_NONE;
        w.units[i].giant.held = None;
        return;
    }
    let (gx, gy, gr, heading, gvx, gvy) = {
        let g = &w.units[i];
        (g.pos.x, g.pos.y, g.radius, g.facing, g.vel.x, g.vel.y)
    };
    let side = if heading.det_cos() >= 0.0 { 1.0 } else { -1.0 };
    let o = (n / HURL_LIFT).min(1.0);
    let r = ((n - HURL_LIFT) / HURL_RAMP).max(0.0);
    let original = w.units[v].held.unwrap_or(w.units[v].radius);
    let d = original * (1.0 - 0.65 * r);
    {
        let u = &mut w.units[v];
        u.radius = d;
        u.pos.x = gx + side * gr * 0.95 * (0.5 + 0.5 * o);
        u.pos.y = gy + 1.0;
        u.vel.x = gvx;
        u.vel.y = gvy;
        // The arc (`:21808-21810`): rises out of the hand to a peak set by both
        // bodies' radii, never below 1 px.
        u.z = (o * (gr * (2.05 + 0.25 * r) - 2.47 * d)).max(1.0);
        u.vz = 0.0;
        u.stun = u.stun.max(0.3);
    }
    if n < 1.0 {
        return;
    }
    // The release (`:21813-21829`): a Smoke puff, the Giant's meal heal, then
    // the swallow itself (`w.c`, `:13646-13658`).
    w.dust.add(
        gx + side * gr * 1.2,
        gy - 2.2 * gr,
        0.0,
        HURL_PUFF,
        crate::sim::dust::DustKind::Dust,
    );
    w.units[i].hp = (w.units[i].hp + HURL_HEAL).min(w.units[i].max_hp);
    let hp = w.units[v].hp;
    crate::sim::damage::apply(w, v, hp + 1000.0, i as i32);
    {
        let u = &mut w.units[v];
        u.infection = 0.0;
        u.corpse.eaten = true;
        u.z = 0.0;
        u.vz = 0.0;
        u.held = None;
        u.hurled = false;
    }
    w.units[i].giant.phase = super::PHASE_NONE;
    w.units[i].giant.held = None;
}

/// Put a held body back the way the bundle's `Y` does (`:21880-21888`).
fn release(w: &mut World, v: usize) {
    if let Some(r) = w.units[v].held.take() {
        w.units[v].radius = r;
    }
    w.units[v].hurled = false;
    w.units[v].z = w.units[v].z.max(1.0);
}
