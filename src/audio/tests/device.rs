//! Device format selection and rate conversion, driven with fake configs. No test
//! opens a real device: `device::open` is cfg'd out here, so the pure functions are
//! the only thing that can be exercised, which is exactly the seam that was wrong.

use super::{Chosen, Offered, Resampler, SAMPLE_RATE, SampleKind, choose_format};

fn offered(channels: u16, min_rate: u32, max_rate: u32, kind: SampleKind) -> Offered {
    Offered {
        channels,
        min_rate,
        max_rate,
        kind,
    }
}

/// A 44.1 kHz-only device cannot be fed 48 kHz samples: the chosen rate is its own,
/// and the stream resamples instead of playing everything sharp.
#[test]
fn a_44k_only_device_is_played_at_44k_and_resampled() {
    let default = offered(2, 44_100, 44_100, SampleKind::F32);
    let chosen = choose_format(&[default], default).expect("44.1 kHz is a usable config");
    assert_eq!(
        chosen.sample_rate, 44_100,
        "kept 48 kHz on a 44.1-only device"
    );
    assert_eq!(chosen.channels, 2);
    assert_eq!(chosen.kind, SampleKind::F32);
    assert!(!chosen.native_rate(), "44.1 kHz claimed to be native");
}

/// A 44.1 kHz default that also offers 48 kHz is played at 48 kHz, so no sound is
/// resampled or repitched.
#[test]
fn a_device_that_offers_48k_is_asked_for_48k() {
    let default = offered(2, 44_100, 44_100, SampleKind::F32);
    let also_48 = offered(2, 48_000, 48_000, SampleKind::F32);
    let chosen = choose_format(&[default, also_48], default).expect("both rates are offered");
    assert_eq!(chosen.sample_rate, SAMPLE_RATE);
    assert!(chosen.native_rate(), "48 kHz was not treated as native");
}

/// A range that covers 48 kHz (the common `44100..=48000` macOS entry) is enough to
/// ask for 48 kHz; the chosen rate need not equal the device's default.
#[test]
fn a_range_covering_48k_chooses_48k() {
    let default = offered(2, 44_100, 48_000, SampleKind::F32);
    let chosen = choose_format(&[default], default).expect("range covers 48 kHz");
    assert_eq!(chosen.sample_rate, SAMPLE_RATE);
}

/// A non-`F32` device keeps its own format instead of being handed an `f32` stream
/// cpal refuses.
#[test]
fn a_non_f32_device_is_built_with_its_own_format() {
    let default = offered(2, 48_000, 48_000, SampleKind::I16);
    let chosen = choose_format(&[default], default).expect("i16 is a usable format");
    assert_eq!(chosen.kind, SampleKind::I16, "assumed f32 on an i16 device");
    assert_eq!(chosen.sample_rate, SAMPLE_RATE);
}

/// With both formats offered at the same rate, `F32` wins because it needs no
/// per-sample conversion.
#[test]
fn f32_is_preferred_when_the_device_offers_it() {
    let default = offered(2, 48_000, 48_000, SampleKind::I16);
    let f32_48 = offered(2, 48_000, 48_000, SampleKind::F32);
    let chosen = choose_format(&[default, f32_48], default).expect("both formats offered");
    assert_eq!(chosen.kind, SampleKind::F32);
}

/// When the device reports nothing usable, the player gets a sentence, not silence
/// with no explanation. This is the failure path the stream builder reports.
#[test]
fn nothing_supported_is_a_stated_reason() {
    let default = offered(2, 44_100, 44_100, SampleKind::F32);
    let err = choose_format(&[], default).expect_err("an empty device was accepted");
    assert!(
        err.0.contains("no supported config"),
        "the reason names nothing the player can act on: {:?}",
        err.0
    );
}

/// A default rate outside every offered range is clamped rather than emitted as a
/// rate the device refused.
#[test]
fn an_out_of_range_default_is_clamped_to_what_is_offered() {
    let default = offered(2, 96_000, 96_000, SampleKind::F32);
    let only_44 = offered(2, 44_100, 44_100, SampleKind::F32);
    let chosen = choose_format(&[only_44], default).expect("the offered range is usable");
    assert_eq!(chosen.sample_rate, 44_100);
}

/// One second of device time at 44.1 kHz consumes one second of 48 kHz source. A
/// linear ramp goes in, so the output value is the source time: any drift, extra
/// frame or skipped frame moves it and fails. This is the arithmetic that keeps the
/// pitch right, asserted across many callbacks rather than in one buffer.
#[test]
fn the_resampler_consumes_48k_frames_at_the_device_ratio() {
    let mut r = Resampler::new(44_100);
    assert!(!r.identity());
    let chunk = 441; // 10 ms of 44.1 kHz
    let mut next_src = 0usize;
    let mut pushed = 0usize;
    let mut out = vec![0.0f32; chunk * 2];
    for block in 0..100 {
        let need = r.wanted(chunk).saturating_sub(r.buffered());
        let mut src = Vec::with_capacity(need * 2);
        for _ in 0..need {
            src.push(next_src as f32);
            src.push(next_src as f32);
            next_src += 1;
        }
        r.push(&src);
        pushed += need;
        r.process(&mut out);
        for (k, frame) in out.chunks(2).enumerate() {
            let expected = (block * chunk + k) as f64 * r.step();
            assert!(
                (frame[0] as f64 - expected).abs() < 0.01,
                "output {} read {:?}, not {expected}",
                block * chunk + k,
                frame[0]
            );
        }
    }
    // Frames the mixer produced must equal the frames the output clock consumed,
    // plus at most the one lookahead frame still buffered.
    let leftover = r.buffered();
    let consumed = pushed - leftover;
    assert!(
        (consumed as f64 - 48_000.0).abs() <= 2.0,
        "a second of 44.1 kHz consumed {consumed} source frames, not 48000"
    );
}

/// At the mixer's own rate the converter is a no-op, which is the path every
/// built-in 48 kHz device takes.
#[test]
fn native_48k_needs_no_conversion() {
    let r = Resampler::new(48_000);
    assert!(r.identity(), "48 kHz was resampled to itself");
    let chosen = Chosen {
        sample_rate: SAMPLE_RATE,
        channels: 2,
        kind: SampleKind::F32,
    };
    assert!(chosen.native_rate());
}

/// The resampler carries its phase between callbacks, so a sine crossing a boundary
/// has no click: consecutive outputs stay within one step of a 440 Hz sine.
#[test]
fn the_resampler_carries_phase_across_callbacks() {
    let mut r = Resampler::new(44_100);
    let mut out = vec![0.0f32; 441 * 2];
    let mut prev = 0.0f32;
    let mut worst = 0.0f32;
    let mut next_src = 0usize;
    for _ in 0..20 {
        let need = r.wanted(441).saturating_sub(r.buffered());
        let mut src = Vec::with_capacity(need * 2);
        for _ in 0..need {
            let t = next_src as f32 / 48_000.0 * 440.0 * std::f32::consts::TAU;
            src.push(t.sin());
            src.push(t.sin());
            next_src += 1;
        }
        r.push(&src);
        r.process(&mut out);
        for frame in out.chunks(2) {
            worst = worst.max((frame[0] - prev).abs());
            prev = frame[0];
        }
    }
    assert!(worst < 0.1, "boundary step was {worst}, which is a click");
}
