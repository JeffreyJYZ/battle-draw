//! Ice crack and break sound bridge (`c3e6031.pretty.js:6529-6560`): drain the
//! ice field's per-step lists and emit `IceCrack` / `IceBreak` at the bundle's
//! magnitudes and order. One drain per tick, no sim state or RNG change.

use crate::audio::{Sfx, Who};
use crate::sim::world::World;

/// Bridge one tick's cracked and broken ice cells onto the sound ring.
pub fn tick(w: &mut World) {
    let (cracked, broken) = w.ice.take_events();
    if !cracked.is_empty() {
        let i = cracked[0];
        let x = w.ice.grid().centre(i).x;
        let size = if w.ice.hp_at_index(i) <= 0.4 {
            2.0
        } else {
            1.0
        };
        w.sounds.emit_source(Sfx::IceCrack, size, x, w.w, Who::NONE);
    }
    if !broken.is_empty() {
        let n = broken.len() as f32;
        let mut sum_x = 0.0;
        for &i in &broken {
            sum_x += w.ice.grid().centre(i).x;
        }
        let x = sum_x / n;
        let size = (n / 4.0).min(3.0);
        w.sounds.emit_source(Sfx::IceBreak, size, x, w.w, Who::NONE);
    }
}
