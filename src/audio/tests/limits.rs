//! Input extremes: exact silence, pan and filter bounds, master gain, and the
//! gate in both orders.

use super::super::gates::Gates;
use super::super::master::Lowpass;
use super::super::mixer::{Mixer, pan_at};
use super::super::names::Id;
use super::super::*;
use super::check_block;

/// A block with nothing firing is exactly zero: no dither, no DC, no bus noise.
#[test]
fn silence_is_exactly_zero() {
    let mut m = Mixer::new();
    let mut buf = vec![0.0f32; 4096];
    m.render(&mut buf);
    assert!(
        buf.iter().all(|s| *s == 0.0),
        "a fresh block is not exact silence"
    );
    m.render(&mut buf);
    assert!(
        buf.iter().all(|s| *s == 0.0),
        "silence grew a DC offset or dither"
    );
    m.advance(1.0);
    m.render(&mut buf);
    assert!(buf.iter().all(|s| *s == 0.0), "advancing added signal");
    m.set_muted(true);
    m.render(&mut buf);
    assert!(buf.iter().all(|s| *s == 0.0), "muted is not exact silence");
}

/// `pan_at` clamps at every finite extreme, including a zero or negative width.
#[test]
fn pan_extremes_stay_in_range() {
    let xs = [
        0.0,
        1.0,
        -1.0,
        1e30,
        -1e30,
        f32::MAX,
        f32::MIN,
        f32::MIN_POSITIVE,
    ];
    let widths = [0.0, 1.0, -1.0, 1e-30, 1e30, f32::MAX, f32::MIN];
    for &x in &xs {
        for &w in &widths {
            let p = pan_at(x, w);
            assert!(p.is_finite(), "pan_at({x}, {w}) = {p}");
            assert!((-0.75..=0.75).contains(&p), "pan_at({x}, {w}) = {p}");
        }
    }
}

/// Peak of a sine (or DC at 0 Hz) at `amp` after passing the bus lowpass.
fn lowpass_peak(amp: f32, hz: f32, n: usize) -> f32 {
    let mut f = Lowpass::new();
    let mut phase = 0.0f32;
    let mut peak = 0.0f32;
    for _ in 0..n {
        phase += hz / SAMPLE_RATE as f32;
        let x = if hz > 0.0 {
            (phase.fract() * std::f32::consts::TAU).sin() * amp
        } else {
            amp
        };
        let y = f.apply(x);
        assert!(y.is_finite(), "lowpass({amp}, {hz}) left {y}");
        peak = peak.max(y.abs());
    }
    peak
}

/// The fixed 8.5 kHz lowpass is stable: a finite input at any amplitude and
/// frequency stays finite and within a small multiple of the input.
#[test]
fn the_bus_lowpass_stays_bounded_on_extremes() {
    let amps = [0.0, 1e-30, 0.001, 0.1, 1.0, 1e6, 1e30];
    let hz = [0.0, 1.0, 20.0, 2000.0, 8500.0, 20000.0, 23999.0];
    for &amp in &amps {
        for &hz in &hz {
            let peak = lowpass_peak(amp, hz, SAMPLE_RATE as usize / 2);
            assert!(
                peak <= amp * 8.0 + 1e-6,
                "lowpass({amp}, {hz}) peaked {peak}"
            );
        }
    }
}

/// Master gain is clamped: zero is exact silence, and a huge value cannot push
/// the output past full scale.
#[test]
fn master_extremes_stay_in_range() {
    for &gain in &[0.0f32, 0.5, 1.0, f32::MAX, -1.0] {
        let mut m = Mixer::new();
        m.set_master(gain);
        for _ in 0..FRAME_STARTS {
            m.play(Sfx::Victory);
        }
        let mut buf = vec![0.0f32; 4096];
        m.render(&mut buf);
        check_block(&buf, &format!("master {gain}"));
        if gain <= 0.0 {
            assert!(buf.iter().all(|s| *s == 0.0), "zero master is not silent");
        }
    }
}

/// The gate in both orders: fire then close (a refused start changes nothing),
/// and reopen then fire (the start lands). The per-second budget is checked the
/// same way at the gate itself.
#[test]
fn a_gated_name_is_silent_closed_and_audible_open_in_both_orders() {
    // Hit's window: `max` 2 at `r = 0`, so four starts fill it.
    let mut a = Mixer::new();
    let mut b = Mixer::new();
    for _ in 0..4 {
        a.play(Sfx::MeleeHit);
        b.play(Sfx::MeleeHit);
    }
    assert_eq!(a.played(), 4);
    // Fire before the gate closes under it.
    a.play(Sfx::MeleeHit);
    assert_eq!(a.played(), 4, "a closed window started a voice");
    let (mut x, mut y) = (vec![0.0f32; 4096], vec![0.0f32; 4096]);
    a.render(&mut x);
    b.render(&mut y);
    assert_eq!(x, y, "a refused start changed the mix");

    // Gate before fire: the window has passed, so the next request lands.
    let mut wait = vec![0.0f32; ((WINDOW * SAMPLE_RATE as f32) as usize + 2) * 2];
    a.render(&mut wait);
    b.render(&mut wait);
    a.play(Sfx::MeleeHit);
    assert_eq!(a.played(), 5, "the reopened window refused the next start");
    assert_eq!(b.played(), 4);

    // The per-second budget: open, spent, then reopened by a second of decay.
    let mut g = Gates::new();
    assert!(
        g.per_second_allows(Id::Steam, 3.0, 0.999),
        "idle gate refused"
    );
    for _ in 0..10 {
        g.note_asked(Id::Steam);
    }
    assert!(
        !g.per_second_allows(Id::Steam, 3.0, 0.999),
        "spent gate passed"
    );
    g.settle(5.0, 0);
    assert!(
        g.per_second_allows(Id::Steam, 3.0, 0.999),
        "decay did not reopen"
    );
}
