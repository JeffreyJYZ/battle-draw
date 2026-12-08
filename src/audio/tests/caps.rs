//! Cap behaviour: the per-frame budget, the per-sound window and pool eviction.

use super::catalog::Event;
use super::events::{CAPACITY, Events};
use super::mixer::Mixer;
use super::*;

/// The seven legacy sounds, in discriminant order.
fn all_sfx() -> [Sfx; 7] {
    [
        Sfx::MeleeHit,
        Sfx::Death,
        Sfx::Launch,
        Sfx::Impact,
        Sfx::Spawn,
        Sfx::UiClick,
        Sfx::Victory,
    ]
}

/// 5000 events in one frame cannot open 5000 voices: 8 start, and the pool caps at 20.
#[test]
fn burst_is_capped() {
    let mut m = Mixer::new();
    for i in 0..5000 {
        m.play(all_sfx()[i % 7]);
    }
    assert!(
        m.played() <= FRAME_STARTS as u64,
        "frame gate did not hold: {}",
        m.played()
    );
    assert!(m.live_voices() <= VOICES);
}

/// 5000 events through the sim's queue: the ring holds the newest [`CAPACITY`], and
/// draining it can still only start 8 voices.
#[test]
fn burst_through_the_queue_is_capped() {
    let mut q = Events::new();
    for i in 0..5000 {
        q.emit(all_sfx()[i % 7], 1.0);
    }
    assert_eq!(
        q.pending(),
        CAPACITY as u64,
        "the ring kept more than its capacity"
    );

    let mut m = Mixer::new();
    q.drain_into(&mut m);
    assert_eq!(q.pending(), 0, "drain left events behind");
    assert!(
        m.played() <= FRAME_STARTS as u64,
        "drain started {} voices",
        m.played()
    );
    assert!(m.live_voices() <= VOICES);
}

/// The per-sound window holds at the reference's `max * (2 - r)` starts per 0.1 s, then
/// reopens. At rest `r = 0`, so the Hit preset's extracted `max` 2 becomes 4.
#[test]
fn rate_window_closes_and_reopens() {
    let mut m = Mixer::new();
    let mut buf = vec![0.0f32; ((WINDOW * SAMPLE_RATE as f32) as usize + 1) * 2];
    for _ in 0..4 {
        m.play(Sfx::MeleeHit);
    }
    m.play(Sfx::MeleeHit);
    assert_eq!(m.played(), 4, "window gate did not hold");
    m.mix_into(&mut buf);
    m.play(Sfx::MeleeHit);
    assert_eq!(m.played(), 5, "window did not reopen after 0.1 s");
}

/// The routed layer carries its reference name into the limiter: splash's window
/// filling does not refuse a steam start, though both collapse into Splash.
#[test]
fn steam_is_not_blocked_by_splashs_window() {
    let mut m = Mixer::new();
    // splash: max 2 at r = 0, so four starts fill its window; perSecond 6 lets
    // all four through.
    for _ in 0..4 {
        m.play(Sfx::Splash);
    }
    assert_eq!(m.played(), 4, "splash did not fill its own window");
    m.play(Sfx::Splash);
    assert_eq!(m.played(), 4, "splash's window must hold at max * (2 - r)");
    m.play_event(Event::Steam, 1.0, 50.0, 100.0);
    assert_eq!(m.played(), 5, "steam was refused by splash's window");
}

/// A full pool refuses a quieter sound and replaces an equal one.
#[test]
fn eviction_respects_priority() {
    let mut m = Mixer::new();
    m.fill_for_test(); // every slot at priority 4, the quietest thing this stream plays
    assert_eq!(m.live_voices(), VOICES);

    let before = m.played();
    m.play(Sfx::MeleeHit); // priority 3: refused, nothing may be lost
    assert_eq!(m.played(), before, "a 3-priority voice must not evict a 4");
    assert_eq!(m.live_voices(), VOICES);

    m.play(Sfx::Death); // priority 4: replaces the oldest
    assert_eq!(
        m.played(),
        before + 1,
        "an equal-priority voice should be replaced"
    );

    m.play(Sfx::Victory); // priority 10: replaces one too
    assert_eq!(
        m.played(),
        before + 2,
        "a 10-priority voice should be replaced"
    );
}

/// With no device there is no callback, so the caller's `advance` is what frees a voice
/// and reopens the window. Miss it and a `--no-audio` run would go permanently silent.
#[test]
fn advance_frees_voices_without_a_device() {
    let mut m = Mixer::new();
    m.play(Sfx::Victory); // ~0.55-0.88 s after the take's rate/decay, priority 10
    assert_eq!(m.live_voices(), 1);
    m.advance(0.5);
    assert_eq!(m.live_voices(), 1, "voice freed before its clip ended");
    m.advance(0.6);
    assert_eq!(m.live_voices(), 0, "voice not freed after its clip ended");
    m.play(Sfx::Victory);
    assert_eq!(m.played(), 2, "window did not reopen on the caller's clock");
}

/// The effects layer reads the same ring through a cursor of its own, so it must see every
/// event the mixer sees (and the mixer must still see them), without either stealing from
/// the other.
#[test]
fn an_effects_cursor_reads_the_same_ring_without_disturbing_the_mixer() {
    let mut e = Events::new();
    let mut cursor = e.written();
    assert_eq!(e.unseen(cursor), 0);

    e.emit(Sfx::MeleeHit, 0.5);
    e.emit(Sfx::Death, 1.0);
    assert_eq!(e.unseen(cursor), 2, "cursor missed an event");
    assert_eq!(e.peak_size_since(cursor), 1.0, "peak not read");

    // The mixer drains independently and still hears both.
    let mut m = Mixer::new();
    e.drain_into(&mut m);
    assert_eq!(m.played(), 2);
    // The effects cursor is unmoved by the drain.
    assert_eq!(e.unseen(cursor), 2);
    cursor = e.written();
    assert_eq!(e.unseen(cursor), 0);
    assert_eq!(e.peak_size_since(cursor), 0.0);
}

/// A burst past the ring's capacity reports only what survived, never a phantom count.
#[test]
fn a_burst_past_capacity_reports_only_the_newest() {
    let mut e = Events::new();
    let cursor = e.written();
    for _ in 0..(CAPACITY + 50) {
        e.emit(Sfx::MeleeHit, 1.0);
    }
    assert_eq!(
        e.unseen(cursor),
        CAPACITY as u64,
        "unseen exceeded the ring"
    );
}
