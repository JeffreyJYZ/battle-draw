//! Where a voice sits between the speakers.

/// Extracted pan (`c3e6031.pretty.js:8498-8501`): `0.75 * clamp(2x/width - 1, -1, 1)`.
/// `width` is floored at 1 exactly as the reference's `Math.max(1, width)` does.
pub(crate) fn pan_at(x: f32, width: f32) -> f32 {
    0.75 * ((x / width.max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0)
}

/// Extracted panner (`:8537-8538`): the WebAudio `StereoPannerNode` equal-power law for
/// a mono input, `gainL = cos(x·pi/2)`, `gainR = sin(x·pi/2)` with `x = (pan + 1) / 2`.
pub(super) fn gains(pan: f32) -> (f32, f32) {
    let x = (pan + 1.0) * 0.5 * std::f32::consts::FRAC_PI_2;
    (x.cos(), x.sin())
}
