//! The device-free engine surface: what `--no-audio` runs, with the mixer still
//! ticking so the sim's events stay harmless.

use super::super::events::Events;
use super::super::{Engine, Sfx};

/// With no output stream, `pump` drains the ring and advances the clock by the
/// caller's `dt`; mute is a render state, not a routing one.
#[test]
fn the_engine_without_a_device_advances_and_plays() {
    let engine = Engine::new_muted(false, false);
    assert!(!engine.output(), "a test engine opened a device");
    assert!(!engine.enabled(), "a disabled engine reported enabled");
    assert!(!engine.muted());

    let mut events = Events::new();
    events.emit_at(Sfx::Victory, 1.0, 0.0, 100.0);
    engine.pump(&mut events, 0.016);
    assert!(engine.played() > 0, "the pump started nothing");
    assert_eq!(events.pending(), 0, "the pump left events queued");

    engine.set_muted(true);
    assert!(engine.muted());
    let before = engine.played();
    events.emit(Sfx::Victory, 1.0);
    engine.pump(&mut events, 0.016);
    assert!(
        engine.played() > before,
        "a muted engine stopped routing events"
    );
    engine.set_muted(false);
    assert!(!engine.muted());
}

/// A normal launch delegates to the default-device path (`None`), so it behaves
/// exactly like `new_muted(..., true)` on every observable field: same default
/// device, same error sentence shape, same `audio_error()` surface.
#[test]
fn a_normal_launch_asks_for_the_default_device() {
    let a = Engine::from_args_muted(false);
    let b = Engine::new_muted(true, false);
    assert_eq!(a.output(), b.output());
    assert_eq!(a.enabled(), b.enabled());
    assert_eq!(a.audio_error(), b.audio_error());
    assert_eq!(a.muted(), b.muted());
    // A named (impossible) device is the only path that can produce a real Err;
    // the default path never asks for a name.
    let c = Engine::new_muted_device(true, false, Some("__none__"));
    assert_eq!(c.audio_error(), b.audio_error(), "test build has no device");
}
