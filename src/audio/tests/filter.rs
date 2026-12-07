//! The sfx bus lowpass: extracted 8500 Hz, Q 0.5 (`c3e6031.pretty.js:7915-7919`).

use super::SAMPLE_RATE;
use super::master::Lowpass;

/// Steady-state peak of a sine at `hz` after half a second through the filter.
fn gain_at(hz: f32) -> f32 {
    let mut f = Lowpass::new();
    let n = SAMPLE_RATE as usize / 2;
    let mut phase = 0.0f32;
    let mut peak = 0.0f32;
    for i in 0..n {
        phase += hz / SAMPLE_RATE as f32;
        let x = (phase.fract() * std::f32::consts::TAU).sin();
        let y = f.apply(x);
        if i > n / 2 {
            peak = peak.max(y.abs());
        }
    }
    peak
}

/// A 12 kHz tone is attenuated far more than a 2 kHz one: the cutoff is 8.5 kHz with a
/// 12 dB/octave slope, so 12 kHz sits almost an octave above it.
#[test]
fn the_bus_lowpass_cuts_12k_more_than_2k() {
    let low = gain_at(2000.0);
    let high = gain_at(12000.0);
    assert!(low > 0.9, "2 kHz should pass, got {low}");
    assert!(high < low * 0.5, "12 kHz {high} not well below 2 kHz {low}");
}
