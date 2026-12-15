//! The two audible fades: a stolen voice's tail and the master mute ramp.

use super::super::SAMPLE_RATE;
use super::super::presets::Preset;
use super::super::synth::VARIANTS;
use super::fades::{RELEASE_CAP, RELEASE_TAIL};
use super::{Mixer, Voice};
use crate::audio::Sfx;

fn peak(buf: &[f32]) -> f32 {
    buf.iter().fold(0.0f32, |p, s| p.max(s.abs()))
}

/// A voice holding one loud clip sample, so the ramp's level is constant and a
/// falling peak measures the fade rather than the clip's own envelope.
fn steady() -> Mixer {
    let mut m = Mixer::new();
    let clip = Preset::Shot as usize * VARIANTS;
    let pos = m.clips[clip]
        .iter()
        .position(|s| s.abs() > 0.5)
        .expect("a loud sample") as f32;
    m.voices[0] = Voice {
        clip: clip as u16,
        pos,
        step: 0.0,
        gain: 1.0,
        left: 1.0,
        right: 1.0,
        priority: 0,
        started: 0.0,
        wait: 0.0,
        ends: f32::INFINITY,
        live: true,
    };
    m
}

/// The cap steals a voice, which keeps decaying through its 0.08 s tail and is
/// then exactly silent (`c3e6031.pretty.js:8558-8560`).
#[test]
fn stolen_voice_decays_then_stops_exactly() {
    let mut m = Mixer::new();
    m.fill_for_test();
    m.play(Sfx::Victory); // priority 10 outranks the filled pool's 4
    assert_eq!(
        m.release_len(),
        1,
        "the steal did not enter the release pool"
    );
    m.silence_pool(); // isolate the stolen voice's contribution

    let frames = ((RELEASE_TAIL + 0.01) * SAMPLE_RATE as f32) as usize;
    let stop = (RELEASE_TAIL * SAMPLE_RATE as f32) as usize;
    let mut buf = vec![0.0f32; frames * 2];
    m.mix_into(&mut buf);

    let early = peak(&buf[..200 * 2]);
    let late = peak(&buf[(stop - 400) * 2..stop * 2]);
    assert!(early > 0.0, "the stolen voice was cut instead of fading");
    assert!(
        late > 0.0 && late < early,
        "tail did not decay: {early} -> {late}"
    );
    assert!(
        buf[stop * 2..].iter().all(|s| *s == 0.0),
        "the stolen voice was still audible after its 0.08 s tail"
    );
}

/// Mute and unmute ramp the master over 0.05 s with no step, and mute reaches
/// exact 0.0 by 0.06 s (`c3e6031.pretty.js:7990-7993`).
#[test]
fn mute_ramps_to_exact_silence_and_back() {
    let mut m = steady();
    let mut block = vec![0.0f32; 480]; // 240 frames = 5 ms
    m.render(&mut vec![0.0f32; 4800]); // settle lowpass and compressor
    m.render(&mut block);
    let before = peak(&block);
    assert!(before > 0.0, "no signal to mute");

    m.set_muted(true);
    let mut down = Vec::new();
    for _ in 0..13 {
        m.render(&mut block);
        down.push(peak(&block));
    }
    assert!(down[0] > 0.0, "mute cut straight to silence");
    assert!(down[0] < before, "mute did not begin to ramp");
    assert!(
        down[0] > down[4] && down[4] > down[8] && down[8] > 0.0,
        "mute ramp was not gradual: {:?}",
        &down[..9]
    );
    assert_eq!(down[11], 0.0, "mute was not exact zero by 0.055 s");
    assert_eq!(down[12], 0.0, "mute was not exact zero by 0.06 s");

    m.set_muted(false);
    let mut up = Vec::new();
    for _ in 0..13 {
        m.render(&mut block);
        up.push(peak(&block));
    }
    assert!(up[0] > 0.0, "unmute did not start ramping");
    assert!(
        up[0] < up[4] && up[4] < up[10],
        "unmute ramp was not gradual: {:?}",
        &up[..11]
    );
    // Full mute reset the bus, so let its compressor settle before comparing.
    m.render(&mut vec![0.0f32; 28_800]); // 0.3 s, the compressor's release
    m.render(&mut block);
    let restored = peak(&block);
    assert!(
        (restored - before).abs() < before * 0.01,
        "unmute did not return to level: {restored} vs {before}"
    );
}

/// Repeated steals push through the same bounded pool; it saturates at
/// `RELEASE_CAP` and drains to empty after the tail.
#[test]
fn release_pool_is_bounded() {
    let mut m = Mixer::new();
    m.fill_for_test();
    let victim = m.voices[0];
    for i in 0..(RELEASE_CAP * 5) {
        m.push_release_for_test(victim);
        assert!(m.release_len() <= RELEASE_CAP, "grew past the bound at {i}");
    }
    assert_eq!(
        m.release_len(),
        RELEASE_CAP,
        "pool did not saturate at its bound"
    );

    let frames = ((RELEASE_TAIL + 0.01) * SAMPLE_RATE as f32) as usize;
    let mut buf = vec![0.0f32; frames * 2];
    m.mix_into(&mut buf);
    assert_eq!(m.release_len(), 0, "released voices lingered past the tail");
}
