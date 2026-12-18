//! The peel slip's own named row (`c3:7220` `v(0.25, 2, 5, 0.1)`,
//! `:7679-7680` `case f.d.Slip: return [l("slip")]`), driven through the event
//! the port already routed. No symbol added by this slice is named: `Event::Slip`,
//! `Key`, `Voice::preset`, `Voice::gate`, `GATES` and the mixer readers all
//! exist at `a99ec69`, so restoring the old unnamed arm compiles this module
//! and turns only its new assertions red.

use super::Mixer;
use super::catalog::Event;
use super::names::{GATES, Key};
use super::presets::Preset;
use super::source::Who;

/// `c3:7679-7680`: one `slip` layer, named, on its own gated row, with the
/// bundle's default gain, rate and delay. The row fields are read through the
/// voice so the old unnamed arm fails before it can claim a row.
#[test]
fn slip_names_its_own_row_and_voice() {
    let route = Event::Slip.route(Who::NONE, 1.0, 0.0, 0.0);
    assert!(route.audible, "Slip went silent");
    let layers = route.voices();
    assert_eq!(layers.len(), 1, "Slip layer count moved");
    let layer = layers[0];
    let voice = layer.voice.expect("Slip has no named voice");
    assert!(matches!(layer.key, Key::Voice(_)), "Slip key is unnamed");
    assert_eq!(voice.preset(), Preset::Voice, "Slip left the Voice family");
    assert_eq!(layer.gain, 1.0, "Slip gain moved");
    assert_eq!(layer.rate, 1.0, "Slip rate moved");
    assert_eq!(layer.delay, 0.0, "Slip delay moved");
    let gate = voice.gate().expect("Slip has no gate");
    let row = GATES[gate as usize].row;
    assert_eq!(
        (row.volume, row.priority, row.max_window, row.jitter),
        (0.25, 5, 2, 0.1),
        "slip row moved"
    );
    assert!(
        GATES[gate as usize].per_second.is_none(),
        "slip gained a budget"
    );
}

/// The named row reaches the mixer: priority 5, not the grunt's 3, and a
/// 0.25-volume gain inside the mixer's `0.85..1.15` jitter window. A seeded
/// mixer makes the draw reproducible, so a silence or the old grunt level is
/// a deterministic failure.
#[test]
fn slip_starts_at_its_own_priority_and_gain() {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(Event::Slip, Who::NONE, 1.0, 0.5, 1.0, 0.5);
    assert_eq!(m.started_voices().len(), 1, "Slip layer count");
    assert_eq!(m.live_priorities(), vec![5], "Slip kept the grunt priority");
    let gain = m.last_voice().expect("Slip started no voice").0;
    assert!(
        (0.25 * 0.85..=0.25 * 1.15).contains(&gain),
        "Slip gain {gain}"
    );
}

/// `Voice::empty()` must stay false: the bank lists `slip` with one sample
/// (`AUDIO.md` §2), unlike the silent `Block` family. Reading `empty()` on the
/// old tree would name no voice at all, so the first test owns that failure.
#[test]
fn slip_keeps_the_voice_family_that_starts() {
    let route = Event::Slip.route(Who::NONE, 1.0, 0.0, 0.0);
    assert!(route.audible, "Slip went silent");
    assert!(
        route.voices().iter().all(|l| !l.empty),
        "Slip named an empty bank voice"
    );
}
