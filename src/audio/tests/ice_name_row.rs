//! `ice-crack` (`c3:7304`) and `ice-break` (`c3:7305`) now name their own gated
//! rows, driven through the events the port already routed. `Event::IceCrack`/
//! `Event::IceBreak`, `Key`, `Voice::preset`, `Voice::gate`, `GATES` and the
//! mixer readers all exist, so restoring the old unnamed arms compiles this
//! module and turns only its new assertions red.

use super::Mixer;
use super::catalog::Event;
use super::names::{GATES, Key};
use super::presets::Preset;
use super::source::Who;

#[test]
fn ice_crack_names_its_own_row_and_voice() {
    let route = Event::IceCrack.route(Who::NONE, 1.0, 0.0, 0.0);
    assert!(route.audible, "IceCrack went silent");
    let layers = route.voices();
    assert_eq!(layers.len(), 1, "IceCrack layer count moved");
    let layer = layers[0];
    let voice = layer.voice.expect("IceCrack has no named voice");
    assert!(
        matches!(layer.key, Key::Voice(_)),
        "IceCrack key is unnamed"
    );
    assert_eq!(voice.preset(), Preset::Splash, "IceCrack left Splash");
    assert_eq!(layer.gain, 0.8, "IceCrack gain moved");
    assert_eq!(layer.rate, 1.1, "IceCrack rate moved");
    assert_eq!(layer.delay, 0.0, "IceCrack delay moved");
    let gate = voice.gate().expect("IceCrack has no gate");
    let row = GATES[gate as usize].row;
    assert_eq!(
        (row.volume, row.priority, row.max_window, row.jitter),
        (0.2, 4, 2, 0.08),
        "ice-crack row moved"
    );
    assert!(
        GATES[gate as usize].per_second.is_none(),
        "ice-crack gained a budget"
    );
}

#[test]
fn ice_break_names_its_own_row_and_voice() {
    let route = Event::IceBreak.route(Who::NONE, 1.0, 0.0, 0.0);
    assert!(route.audible, "IceBreak went silent");
    let layers = route.voices();
    assert_eq!(layers.len(), 1, "IceBreak layer count moved");
    let layer = layers[0];
    let voice = layer.voice.expect("IceBreak has no named voice");
    assert!(
        matches!(layer.key, Key::Voice(_)),
        "IceBreak key is unnamed"
    );
    assert_eq!(voice.preset(), Preset::Splash, "IceBreak left Splash");
    assert_eq!(layer.gain, 1.0, "IceBreak gain moved");
    assert_eq!(layer.rate, 1.0, "IceBreak rate moved");
    assert_eq!(layer.delay, 0.0, "IceBreak delay moved");
    let gate = voice.gate().expect("IceBreak has no gate");
    let row = GATES[gate as usize].row;
    assert_eq!(
        (row.volume, row.priority, row.max_window, row.jitter),
        (0.4, 8, 2, 0.08),
        "ice-break row moved"
    );
    assert!(
        GATES[gate as usize].per_second.is_none(),
        "ice-break gained a budget"
    );
}

#[test]
fn ice_crack_starts_at_its_own_priority_and_gain() {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(Event::IceCrack, Who::NONE, 1.0, 0.5, 1.0, 0.5);
    assert_eq!(m.started_voices().len(), 1, "IceCrack layer count");
    assert_eq!(m.live_priorities(), vec![4], "IceCrack kept wrong priority");
    let gain = m.last_voice().expect("IceCrack started no voice").0;
    assert!(
        (0.8 * 0.2 * 0.85..=0.8 * 0.2 * 1.15).contains(&gain),
        "IceCrack gain {gain}"
    );
}

#[test]
fn ice_break_starts_at_its_own_priority_and_gain() {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(Event::IceBreak, Who::NONE, 1.0, 0.5, 1.0, 0.5);
    assert_eq!(m.started_voices().len(), 1, "IceBreak layer count");
    assert_eq!(m.live_priorities(), vec![8], "IceBreak kept wrong priority");
    let gain = m.last_voice().expect("IceBreak started no voice").0;
    assert!(
        (0.4 * 0.85..=0.4 * 1.15).contains(&gain),
        "IceBreak gain {gain}"
    );
}

#[test]
fn ice_crack_keeps_the_voice_family_that_starts() {
    let route = Event::IceCrack.route(Who::NONE, 1.0, 0.0, 0.0);
    assert!(route.audible, "IceCrack went silent");
    assert!(
        route.voices().iter().all(|l| !l.empty),
        "IceCrack named an empty bank voice"
    );
}

#[test]
fn ice_break_keeps_the_voice_family_that_starts() {
    let route = Event::IceBreak.route(Who::NONE, 1.0, 0.0, 0.0);
    assert!(route.audible, "IceBreak went silent");
    assert!(
        route.voices().iter().all(|l| !l.empty),
        "IceBreak named an empty bank voice"
    );
}
