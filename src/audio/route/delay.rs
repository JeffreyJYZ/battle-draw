//! Delayed direct-preset arms. The parent's `plays_with` carries gain and rate
//! only (`route.rs`), but `l(id, gain, rate, delay)` has a fourth argument
//! (`c3e6031.pretty.js:7422-7438`), so this module builds the one arm that
//! needs a start offset without growing the already-over-cap `route.rs`.

use super::super::voice::Voice;
use super::{Layer, Route};

/// A named direct arm with a bundle gain fold and a start delay. The voice
/// carries its own gate row, limiter key and family; only gain and `delay`
/// move from a plain named layer.
pub(super) fn delayed(voice: Voice, gain: f32, delay: f32) -> Route {
    let layer = Layer::new(voice).gain(gain).delay(delay);
    Route::list(&[layer])
}
