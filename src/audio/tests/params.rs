//! Per-layer parameters and the preset flags: gain, rate and delay from the arm
//! table (`c3e6031.pretty.js:7452-7698`), and `burst` / `always` at the pool.

use super::catalog::Event;
use super::mixer::Mixer;
use super::presets::{PRESETS, Preset};
use super::source::{Brush, Who};
use super::*;

/// The preset rows carry the reference's flags and budget (`:7242`, `:7250`, `:7280`).
#[test]
fn the_preset_table_carries_the_reference_flags() {
    assert_eq!(PRESETS[Preset::Splash as usize].per_second, Some(6.0));
    assert!(PRESETS[Preset::Charge as usize].always);
    assert!(PRESETS[Preset::Spell as usize].burst);
    assert_eq!(PRESETS[Preset::Hit as usize].per_second, None);
}

/// Two layers of one event carry the arm table's own gain and rate (`:7639`,
/// `:7644`): a Boar's death is `death` at 0.7 / 1.0 and `boar` at 0.8 / 1.05.
#[test]
fn layers_of_one_event_differ_in_gain_and_rate() {
    let route = Event::Death.route(Who::new(Brush::Boar), 1.0, 0.0, 0.0);
    let layers = route.voices();
    assert_eq!(layers.len(), 2, "Boar death should name two layers");
    assert_ne!(layers[0].gain, layers[1].gain, "layer gains are equal");
    assert_ne!(layers[0].rate, layers[1].rate, "layer rates are equal");
}

/// A delayed layer holds its pool slot but reads nothing until its own delay has
/// passed (`:7521`, `:8550`): the Roman charge crowd starts 0.18 s late.
#[test]
fn a_delayed_layer_starts_late_by_its_own_delay() {
    let mut m = Mixer::new();
    m.play_event_from(
        Event::Charge,
        Who::new(Brush::Roman),
        12.0,
        50.0,
        100.0,
        0.0,
    );
    let before = m.live_views();
    assert_eq!(before.len(), 2, "charge should name two layers");
    assert_eq!(before[0].wait, 0.0);
    let delay = before[1].wait;
    assert!(delay > 0.0, "the crowd layer carries no delay");

    // Render all but the last 100 frames of the delay: still silent, slot held.
    let mut buf = vec![0.0f32; (delay as usize - 100) * 2];
    m.mix_into(&mut buf);
    let mid = m.live_views();
    assert_eq!(mid.len(), 2, "the delayed voice freed its slot early");
    assert_eq!(mid[1].pos, 0.0, "the delayed layer read before its delay");
    assert!(mid[1].wait > 0.0);
    assert!(mid[0].pos > 0.0, "the base layer never started");

    // Two hundred more frames: the delay runs out and the layer starts.
    let mut buf = vec![0.0f32; 200 * 2];
    m.mix_into(&mut buf);
    let after = m.live_views();
    assert_eq!(after[1].wait, 0.0);
    assert!(after[1].pos > 0.0, "the delayed layer never started");
}

/// `burst` skips the full 8-per-frame cap (`:8221`); a plain sound does not.
#[test]
fn a_burst_sound_skips_a_full_frame_cap() {
    let mut m = Mixer::new();
    for _ in 0..FRAME_STARTS {
        m.play(Sfx::Spawn); // Place: max 99, no flags
    }
    assert_eq!(m.played(), FRAME_STARTS as u64);
    let before = m.played();
    m.play_event(Event::Lightning, 1.0, 50.0, 100.0); // Spell: burst
    assert_eq!(
        m.played(),
        before + 1,
        "burst sound refused by the frame cap"
    );
    m.play_event(Event::Splash, 1.0, 50.0, 100.0); // Splash: plain
    assert_eq!(
        m.played(),
        before + 1,
        "plain sound passed a full frame cap"
    );
}

/// `always` skips the frame cap too (`:8221-8224`), as the Roman charge does.
#[test]
fn an_always_sound_skips_a_full_frame_cap() {
    let mut m = Mixer::new();
    for _ in 0..FRAME_STARTS {
        m.play(Sfx::Spawn);
    }
    let before = m.played();
    m.play_event_from(
        Event::Charge,
        Who::new(Brush::Roman),
        12.0,
        50.0,
        100.0,
        0.0,
    );
    assert_eq!(
        m.played(),
        before + 2,
        "always layers refused by the frame cap"
    );
}
