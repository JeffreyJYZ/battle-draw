//! Delayed direct-preset arms. The parent's `plays_with` carries gain and rate
//! only (`route.rs`), but `l(id, gain, rate, delay)` has a fourth argument
//! (`c3e6031.pretty.js:7422-7438`), so this module builds the one arm that
//! needs a start offset without growing the already-over-cap `route.rs`.

use super::super::catalog::Event;
use super::super::presets::Preset;
use super::{Layer, Route};

/// A direct arm with a bundle gain fold and a start delay. The event stays the
/// limiter key and the preset stays the family the arm selected, so only gain
/// and `delay` move from the plain `plays` route.
pub(super) fn delayed(event: Event, preset: Preset, gain: f32, delay: f32) -> Route {
    let layer = Layer::of_event(event, preset).gain(gain).delay(delay);
    Route::list(&[layer])
}
