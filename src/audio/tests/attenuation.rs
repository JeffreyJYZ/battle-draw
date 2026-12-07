//! Recent-start attenuation: extracted `1 / sqrt(1 + 0.35 l)` (`c3e6031.pretty.js:8242`),
//! where `l` is the limiter's count of starts of that sound in the last 0.1 s
//! (`:7723-7729`). The reference's loudness term is not a distance from a listener, so
//! there is no distance falloff to measure; this measures the term that exists.

use super::mixer::{Mixer, attenuation};
use super::*;

/// The extracted law: monotonically falling, exactly 1 with no recent start.
#[test]
fn attenuation_falls_with_recent_starts() {
    assert_eq!(attenuation(0), 1.0);
    let mut prev = attenuation(0);
    for recent in 1..=8 {
        let a = attenuation(recent);
        assert!(a < prev, "attenuation rose at {recent}: {a} >= {prev}");
        prev = a;
    }
}

/// And it is applied to the voice gain: each further start of the same preset is
/// quieter, despite the ±15% per-voice gain jitter.
#[test]
fn attenuation_reaches_the_voice_gain() {
    let mut m = Mixer::new();
    let mut gains = Vec::new();
    for _ in 0..5 {
        // Place: max 99, so the window never refuses; the pool stays under 8, so r = 0.
        m.play(Sfx::Spawn);
        m.advance(0.001);
        gains.push(m.last_voice().expect("voice").0);
    }
    assert!(
        gains[4] < gains[0] * 0.8,
        "5th start barely quieter: {gains:?}"
    );
}
