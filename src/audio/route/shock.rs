//! WaterShock (`c3e6031.pretty.js:7467-7482`): the one arm that starts several
//! `lightning-water` layers at once instead of a single named voice.
//!
//! The bundle's arm takes the event magnitude `n` and the event draw `o`:
//!
//! ```js
//! const t = Math.min(8, 3 + Math.floor(n / 8));
//! let e = 1e4 * o + 1;
//! const r = () => (e = (16807 * e) % 2147483647) / 2147483647, c = [];
//! for (let e = 0; e < t; e++)
//!   c.push(l("lightning-water", 0.6 + 0.4 * r(), 0.85 + 0.35 * r(),
//!             0 === e ? 0 : 0.35 * r()));
//! ```
//!
//! The per-layer gain, rate and delay are ported exactly: a Park–Miller stream
//! seeded by the event draw, two draws per layer plus a third for every layer
//! after the first. The count is the one deliberate deviation: the reference
//! derives it from the event magnitude `n` (`:7468`), while this port takes the
//! ring's seeded draw (3..=8). The emitter supplies the reference's own 6..40
//! magnitude (`sim::explosion::water_shock_size`), but deriving 3..=8 from it
//! makes almost every pond the same three layers, so the draw stays the count
//! and the magnitude rides the gain instead.

use super::super::voice::Voice;
use super::{Layer, MAX_LAYERS, Route};

/// Park–Miller modulus, the bundle's `2147483647`.
const MOD: f64 = 2_147_483_647.0;
/// Park–Miller multiplier, the bundle's `16807`.
const MULT: f64 = 16_807.0;

/// The reference's inner `r()` (`:7470`): `e = (16807 e) % 2147483647`, in
/// `f64` exactly as the bundle's doubles compute it.
struct ParkMiller(f64);

impl ParkMiller {
    fn next(&mut self) -> f32 {
        self.0 = (MULT * self.0) % MOD;
        (self.0 / MOD) as f32
    }
}

/// `:7467-7482`: 3 to 8 `lightning-water` layers, the first on time and the
/// rest staggered by up to 0.35 s each.
pub(super) fn water_shock(random: f32) -> Route {
    // The brief's count: uniform 3..=8 from the ring's draw. `random < 1`, so
    // the cast spans 0..5 and the clamp only guards a stray 1.0.
    let count = (3 + (random.max(0.0) * 6.0) as usize).clamp(3, MAX_LAYERS);
    let mut stream = ParkMiller(1e4 * random as f64 + 1.0);
    let mut layers = [Layer::new(Voice::LightningWater); MAX_LAYERS];
    for (i, layer) in layers.iter_mut().take(count).enumerate() {
        let gain = 0.6 + 0.4 * stream.next();
        let rate = 0.85 + 0.35 * stream.next();
        // `0 === e ? 0 : 0.35 * r()`: the first layer draws no delay.
        let delay = if i == 0 { 0.0 } else { 0.35 * stream.next() };
        *layer = layer.gain(gain).rate(rate).delay(delay);
    }
    Route::list(&layers[..count])
}
