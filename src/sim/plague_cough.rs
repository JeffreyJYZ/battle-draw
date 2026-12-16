//! The plague's cough: the extracted `P(t, i)` (`c3e6031.pretty.js:12515-12520`)
//! behind the per-body cadence at `:12510`.
//!
//! Past onset an infected body waits `O = 0.8` s between coughs, then rolls
//! `E = 0.22` per second. A cough resets the wait, arms the reaction timer and
//! queues the `Cough` event whose routing picks a person's voice (`:7489-7490`).
//! The roll is a hash of (unit, tick), not the battle RNG: a cosmetic coin must
//! never perturb the battle stream, the same rule footsteps follow.

use super::world::World;

/// Extracted `O = 0.8`: the wait between coughs (`:12460`).
pub const INTERVAL: f32 = 0.8;
/// Extracted `E = 0.22`: cough chance per second (`:12459`).
pub const CHANCE: f32 = 0.22;
/// Extracted `_ = 16` and `j = 0.25` (`:12461-12462`): the cough's extra
/// infection burst, `I(t, i, 16, 0.25)` at `:12520`.
pub const SPREAD_RADIUS: f32 = 16.0;
pub const SPREAD_CHANCE: f32 = 0.25;

/// One infected body's cough roll for this tick, called past onset only.
pub(super) fn maybe(w: &mut World, i: usize, dt: f32) {
    if w.time - w.units[i].cough_at <= INTERVAL {
        return;
    }
    if super::stance::hash01(i, w.tick) >= CHANCE * dt {
        return;
    }
    w.units[i].cough_at = w.time;
    w.units[i].react = w.units[i].react.max(INTERVAL);
    let who = super::voices::who(&w.units[i]);
    let (x, width) = (w.units[i].pos.x, w.w);
    w.sounds
        .emit_source(crate::audio::Sfx::Cough, 1.0, x, width, who);
    // The cough gate stays a cosmetic hash roll (`:8-11` above), so it does
    // not perturb the battle RNG; the burst's per-neighbour rolls use the
    // battle stream in the bundle's `I()` order (`c3:12520`, `:12535`).
    super::plague::spread(w, i, SPREAD_RADIUS, SPREAD_CHANCE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::defs::index_of;
    use crate::sim::world::mk_unit;
    use crate::types::Vec2;

    /// A long-lived infection with full HP so the drain cannot end it early.
    fn sick_world() -> (World, usize) {
        let mut w = World::new(200.0, 200.0, 3);
        let i = 0;
        let mut u = mk_unit(0, 0, index_of("Soldier"), Vec2 { x: 50.0, y: 50.0 });
        u.hp = 1_000.0;
        u.max_hp = 1_000.0;
        u.plague = 200.0;
        u.plague_at = -10.0; // past onset from the first tick
        w.units.push(u);
        (w, i)
    }

    #[test]
    fn a_sick_body_coughs_on_its_cadence() {
        let (mut w, i) = sick_world();
        let before = w.sounds.written();
        for _ in 0..3600 {
            w.tick += 1;
            w.time += 1.0 / 60.0;
            maybe(&mut w, i, 1.0 / 60.0);
        }
        assert!(w.sounds.written() > before, "no cough in a minute");
    }

    #[test]
    fn the_wait_between_coughs_holds() {
        let (mut w, i) = sick_world();
        let mut last = f32::NEG_INFINITY;
        for _ in 0..3600 {
            w.tick += 1;
            w.time += 1.0 / 60.0;
            let before = w.sounds.written();
            maybe(&mut w, i, 1.0 / 60.0);
            if w.sounds.written() > before {
                assert!(w.time - last > INTERVAL, "coughed twice too soon");
                last = w.time;
            }
        }
    }
}
