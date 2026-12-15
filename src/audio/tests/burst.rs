//! Mixing extremes: a flood of events, every voice on one sample, hard pans,
//! mute inside a run, voice stealing at the cap, and the pool draining.

use super::super::catalog::{ALL, Event};
use super::super::events::{CAPACITY, Events};
use super::super::mixer::Mixer;
use super::super::source::Who;
use super::super::*;
use super::{check_block, check_finite, energy};

/// 5000 events through the ring, then renders: nothing panics, the pool stays
/// capped, every block stays finite and inside full scale.
#[test]
fn a_flood_of_events_stays_bounded() {
    let mut q = Events::new();
    let mut m = Mixer::new();
    let mut buf = vec![0.0f32; 1024];
    for round in 0..200 {
        for k in 0..30 {
            let i = round * 30 + k;
            let x = [0.0, 100.0, 50.0][i % 3];
            let size = [0.0, 0.5, 1.0, 3.0, 1e6][i % 5];
            q.emit_event(ALL[i % ALL.len()], Who::NONE, size, x, 100.0);
        }
        q.drain_into(&mut m);
        m.render(&mut buf);
        check_block(&buf, "flood");
        assert!(m.live_voices() <= VOICES, "the pool grew past its cap");
    }
    // The same through a ring burst far past its capacity: only the newest
    // survive, and draining those is still bounded.
    for i in 0..5000 {
        q.emit_event(ALL[i % ALL.len()], Who::NONE, 1.0, 50.0, 100.0);
    }
    assert_eq!(
        q.pending(),
        CAPACITY as u64,
        "the ring kept more than its capacity"
    );
    q.drain_into(&mut m);
    m.render(&mut buf);
    check_block(&buf, "ring burst");
    assert!(m.live_voices() <= VOICES);

    // The widest frame the stage can ever hold: a full ring of WaterShocks,
    // eight layers each, exactly the staged capacity.
    for _ in 0..CAPACITY {
        q.emit_event(Event::WaterShock, Who::NONE, 1.0, 50.0, 100.0);
    }
    q.drain_into(&mut m);
    m.render(&mut buf);
    check_block(&buf, "wide frame");
    assert!(m.live_voices() <= VOICES);
}

/// Every pool slot on the same clip at the same position: the sum is one
/// waveform scaled up, the two channels stay identical, and the master holds.
#[test]
fn every_voice_on_the_same_sample_sums_clean() {
    let mut m = Mixer::new();
    m.fill_for_test();
    assert_eq!(m.live_voices(), VOICES);
    let mut buf = vec![0.0f32; 1024];
    m.mix_into(&mut buf);
    for frame in buf.chunks(2) {
        assert_eq!(frame[0], frame[1], "a centred voice split its channels");
    }
    assert!(buf.iter().any(|s| *s != 0.0), "20 voices rendered silence");
    check_finite(&buf, "same sample");
    // A second block keeps every voice live and advancing together.
    m.mix_into(&mut buf);
    check_finite(&buf, "same sample, later block");
    assert_eq!(m.live_voices(), VOICES);
    // Worst case for the master stage: the full pool at unity master gain.
    m.set_master(1.0);
    m.render(&mut buf);
    check_block(&buf, "same sample, unity master");
}

/// All voices hard left, then all hard right: the image follows the source and
/// the opposite channel keeps only the equal-power spill.
#[test]
fn hard_left_and_hard_right_stay_separated() {
    let sides = |x: f32| {
        let mut m = Mixer::new();
        // WaterShock names up to eight burst-exempt layers, so a few events fill
        // the pool with voices that all share one pan.
        for _ in 0..4 {
            m.play_event(Event::WaterShock, 1.0, x, 100.0);
        }
        assert!(
            m.live_voices() > FRAME_STARTS,
            "not enough voices to measure: {}",
            m.live_voices()
        );
        let mut buf = vec![0.0f32; 4096];
        m.render(&mut buf);
        check_block(&buf, "hard pan");
        (energy(&buf, 0), energy(&buf, 1))
    };
    let (l, r) = sides(0.0);
    assert!(l > 4.0 * r, "hard left L {l} R {r}");
    let (l, r) = sides(100.0);
    assert!(r > 4.0 * l, "hard right L {l} R {r}");
}

/// Mute inside a run: the muted block is exact silence, the bus is reset, and
/// once the held voice has ended unmuting is silent too; a new voice plays.
#[test]
fn mute_mid_run_silences_and_resets() {
    let mut m = Mixer::new();
    m.play(Sfx::Victory);
    let mut buf = vec![0.0f32; 512];
    m.render(&mut buf);
    assert!(buf.iter().any(|s| *s != 0.0), "nothing played to mute");

    m.set_muted(true);
    let mut long = vec![0.0f32; 96_000]; // longer than any clip plus delay
    m.render(&mut long);
    assert!(
        long.iter().all(|s| *s == 0.0),
        "a muted block was not exact silence"
    );

    m.set_muted(false);
    m.render(&mut buf);
    assert!(
        buf.iter().all(|s| *s == 0.0),
        "unmute leaked a tail: the bus was not reset"
    );
    m.play(Sfx::Victory);
    m.render(&mut buf);
    assert!(buf.iter().any(|s| *s != 0.0), "nothing plays after unmute");
    check_block(&buf, "after unmute");
}

/// At the cap, a new equal-priority voice replaces the oldest slot and leaves
/// every other voice untouched: one position restarts, nineteen keep running.
#[test]
fn stealing_replaces_the_oldest_and_keeps_the_rest() {
    let mut m = Mixer::new();
    m.fill_for_test_at(4);
    let mut buf = vec![0.0f32; 200];
    m.mix_into(&mut buf);
    let before = m.live_views();
    assert_eq!(before.len(), VOICES);
    assert!(before.iter().all(|v| v.pos > 0.0));

    let played = m.played();
    m.play_event_from(
        super::super::catalog::Event::Death,
        Who::NONE,
        1.0,
        50.0,
        100.0,
        0.0,
    );
    assert_eq!(
        m.played(),
        played + 1,
        "an equal-priority voice was refused"
    );
    let after = m.live_views();
    assert_eq!(after.len(), VOICES, "the pool changed size");
    // `fill_for_test_at` makes slot n older as n grows: slot 19 is the oldest.
    assert_eq!(
        after[VOICES - 1].pos,
        0.0,
        "the oldest voice was not the victim"
    );
    assert!(
        after[..VOICES - 1].iter().all(|v| v.pos > 0.0),
        "a bystander voice was reset"
    );
    m.render(&mut buf);
    check_block(&buf, "after stealing");
}

/// Every voice frees after its clip: rendering long enough empties the pool,
/// and so does advancing the clock with no device.
#[test]
fn the_pool_drains_after_a_burst() {
    let mut m = Mixer::new();
    let mut buf = vec![0.0f32; 4096];
    for &event in ALL.iter() {
        m.play_event(event, 1.0, 50.0, 100.0);
        m.render(&mut buf);
        check_block(&buf, "drain");
    }
    for _ in 0..60 {
        m.render(&mut buf);
        check_block(&buf, "drain");
    }
    assert_eq!(m.live_voices(), 0, "a voice never freed");

    m.play(Sfx::Victory);
    assert_eq!(m.live_voices(), 1);
    m.advance(10.0);
    assert_eq!(m.live_voices(), 0, "advance left a voice behind");
}
