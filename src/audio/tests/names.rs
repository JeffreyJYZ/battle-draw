//! The per-name gate table: every reference `perSecond` budget, the frame-cap
//! exemptions, and `lightning-water`'s own row (`c3e6031.pretty.js:7205-7356`).

use super::catalog::Event;
use super::gates::Gates;
use super::mixer::Mixer;
use super::names::{GATES, Id, Key};
use super::source::{Brush, Who};
use super::voice::Voice;

/// Every `perSecond` in the bundle is on its own name (`:7225-7280`), never on a
/// preset group; `splash-big` has none even though it shares Splash's row.
#[test]
fn the_name_table_carries_every_reference_budget() {
    let gate = |v: Voice| &GATES[v.gate().expect("a gated name") as usize];
    assert_eq!(gate(Voice::Steam).per_second, Some(3.0)); // `:7225`
    assert_eq!(gate(Voice::SlimeHop).per_second, Some(9.0)); // `:7226`
    assert_eq!(gate(Voice::SlimeSplit).per_second, Some(6.0)); // `:7227`
    assert_eq!(gate(Voice::GiantHit).per_second, Some(1.0)); // `:7232`
    assert_eq!(gate(Voice::Cough).per_second, Some(4.0)); // `:7253`
    assert_eq!(gate(Voice::GatorHiss).per_second, Some(0.3)); // `:7277`
    assert_eq!(gate(Voice::PiranhaBite).per_second, Some(2.0)); // `:7279`
    assert_eq!(gate(Voice::Splash).per_second, Some(6.0)); // `:7280`
    assert!(gate(Voice::LightningWater).burst); // `:7242`
    assert!(gate(Voice::RomanCharge).always); // `:7250`
    assert!(gate(Voice::RomanChargeCrowd).always); // `:7251`
    assert!(!gate(Voice::GatorHiss).always);
}

/// `lightning-water` has its own row (`:7239-7243`): 0.2 / max 12 / priority 7 /
/// jitter 0.15, over the Electric row its preset shares.
#[test]
fn lightning_water_carries_its_own_row() {
    let gate = &GATES[Id::LightningWater as usize];
    let row = &gate.row;
    assert_eq!(row.volume, 0.2);
    assert_eq!(row.max_window, 12);
    assert_eq!(row.priority, 7);
    assert_eq!(row.jitter, 0.15);
}

/// Each budget refuses once its own `asked` count is past it: the odds are
/// `perSecond / asked`, so a near-certain draw fails while asked > budget.
#[test]
fn every_name_budget_refuses_past_its_limit() {
    let budgets = [
        (Voice::Steam, 3.0),
        (Voice::SlimeHop, 9.0),
        (Voice::SlimeSplit, 6.0),
        (Voice::GiantHit, 1.0),
        (Voice::Cough, 4.0),
        (Voice::GatorHiss, 0.3),
        (Voice::PiranhaBite, 2.0),
        (Voice::Splash, 6.0),
    ];
    for (voice, budget) in budgets {
        let id = voice.gate().expect("a budgeted name");
        let mut g = Gates::new();
        for _ in 0..((budget as usize) + 1) {
            g.note_asked(id);
        }
        assert!(
            !g.per_second_allows(id, budget, 0.999),
            "{voice:?} passed past its {budget}/s budget"
        );
        // At the budget the same draw passes.
        let mut at = Gates::new();
        for _ in 0..(budget as usize) {
            at.note_asked(id);
        }
        assert!(
            at.per_second_allows(id, budget, 0.999),
            "{voice:?} refused at its {budget}/s budget"
        );
    }
}

/// Play one routed event and return the voices it started, the last gain and the
/// live priorities. The stream is seeded so a budgeted name's first draw passes
/// (`gator-hiss` is 0.3/s, and this seed draws 0.236).
fn fire(event: Event, who: Who, size: f32) -> (Vec<Voice>, f32, Vec<u8>) {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(event, who, size, 0.5, 1.0, 0.0);
    let voices = m
        .started_voices()
        .iter()
        .map(|v| v.voice.expect("a named voice"))
        .collect();
    let gain = m.last_voice().map(|v| v.0).unwrap_or(0.0);
    (voices, gain, m.live_priorities())
}

/// Each gated name fires from its real route, carries its own priority, and its
/// gain comes from its own row. The gain bounds are `volume * layer gain * size *
/// the jitter range [0.85, 1.15]`; a preset-row fallback lands outside them for
/// cough, gator-hiss, giant-hit, piranha-bite, steam and slime-split (P8).
#[test]
fn every_gate_row_fires_from_its_route_at_its_own_level() {
    let cases = [
        (Event::Steam, Who::NONE, 1.0, Voice::Steam, 2u8, 0.15, 1.0),
        (
            Event::Hop,
            Who::new(Brush::Slime),
            1.0,
            Voice::SlimeHop,
            1,
            0.15,
            1.0,
        ),
        (Event::Split, Who::NONE, 1.0, Voice::SlimeSplit, 4, 0.2, 1.0),
        (
            Event::Hurt,
            Who::new(Brush::Giant),
            1.0,
            Voice::GiantHit,
            5,
            0.25,
            1.2,
        ),
        (
            Event::Cough,
            Who::new(Brush::Soldier),
            1.0,
            Voice::Cough,
            2,
            0.15,
            1.0,
        ),
        (
            Event::Charge,
            Who::new(Brush::Alligator),
            1.0,
            Voice::GatorHiss,
            6,
            0.15,
            1.0,
        ),
        (
            Event::Strike,
            Who::new(Brush::Piranha),
            1.0,
            Voice::PiranhaBite,
            3,
            0.15,
            1.0,
        ),
        (
            Event::Splash,
            Who::new(Brush::Soldier),
            1.0,
            Voice::Splash,
            1,
            0.22,
            1.0,
        ),
        (
            Event::Charge,
            Who::new(Brush::Roman),
            3.0,
            Voice::RomanCharge,
            8,
            0.3,
            1.0,
        ),
    ];
    for (event, who, size, voice, priority, volume, layer_gain) in cases {
        let (started, gain, priorities) = fire(event, who, size);
        assert_eq!(started, vec![voice], "{event:?} did not start {voice:?}");
        assert_eq!(priorities, vec![priority], "{voice:?} priority");
        // The bundle folds `size` into the arm's `t.gain`; `layer_gain` already
        // carries it where the arm uses it, and `play` adds no second factor.
        let want: f32 = volume * layer_gain;
        let lo = (want * 0.85).min(crate::audio::VOICE_PEAK);
        let hi = (want * 1.15).min(crate::audio::VOICE_PEAK);
        assert!(
            gain >= lo - 1e-4 && gain <= hi + 1e-4,
            "{voice:?} gain {gain} outside its row's [{lo}, {hi}]"
        );
    }
}

/// `lightning-water` is a burst name with its own 12-start window: one shock
/// starts all its layers, each under the same reference name and priority.
#[test]
fn water_shock_fires_every_lightning_water_layer_at_its_own_row() {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.play_event_from(Event::WaterShock, Who::NONE, 1.0, 0.5, 1.0, 0.0);
    assert_eq!(
        m.started_voices().len(),
        3,
        "a draw of 0 asks for three layers"
    );
    assert!(
        m.started_voices()
            .iter()
            .all(|v| v.voice == Some(Voice::LightningWater)),
        "a shock layer lost its name"
    );
    assert_eq!(
        m.live_priorities(),
        vec![7, 7, 7],
        "lightning-water priority"
    );
}

/// A Roman charge at `n >= 11` names the crowd layer too (`:7521`), and both
/// rows are `always`.
#[test]
fn a_roman_crowd_charge_fires_both_charge_rows() {
    let (started, _, priorities) = fire(Event::Charge, Who::new(Brush::Roman), 11.0);
    assert_eq!(started, vec![Voice::RomanCharge, Voice::RomanChargeCrowd]);
    assert_eq!(priorities, vec![8, 8]);
}

/// The per-name window is the name's own `max`, not its preset's: `cough` allows
/// four starts at `r = 0` (max 2), where its Voice preset's max 1 allowed two;
/// `piranha-bite` allows two (max 1), where Bite's max 2 allowed four.
#[test]
fn a_gated_name_uses_its_own_max_window_not_its_presets() {
    let mut cough = Mixer::new();
    cough.set_state(0);
    for i in 0..5 {
        cough.play_event_from(Event::Cough, Who::new(Brush::Soldier), 1.0, 0.5, 1.0, 0.0);
        assert_eq!(
            cough.played(),
            (i + 1).min(4),
            "cough start {} against its own max 2",
            i + 1
        );
    }
    let mut bite = Mixer::new();
    bite.set_state(0);
    for i in 0..3 {
        bite.play_event_from(Event::Strike, Who::new(Brush::Piranha), 1.0, 0.5, 1.0, 0.0);
        assert_eq!(
            bite.played(),
            (i + 1).min(2),
            "piranha start {} against its own max 1",
            i + 1
        );
    }
}

/// Every gated name is a distinct limiter key: the window is per reference name,
/// never per preset group, so `steam` and `splash` (both Splash) never share a cap.
#[test]
fn each_gated_name_keys_its_own_window() {
    let names = [
        Voice::Steam,
        Voice::SlimeHop,
        Voice::SlimeSplit,
        Voice::GiantHit,
        Voice::Cough,
        Voice::GatorHiss,
        Voice::PiranhaBite,
        Voice::Splash,
        Voice::LightningWater,
        Voice::RomanCharge,
        Voice::RomanChargeCrowd,
    ];
    for (i, a) in names.iter().enumerate() {
        for b in &names[i + 1..] {
            assert_ne!(
                Key::Voice(*a),
                Key::Voice(*b),
                "{a:?} and {b:?} share a limiter key"
            );
        }
    }
}

/// Two different events in one frame start under their own keys: `steam` and
/// `splash` are separate reference names that collapse into one preset, and one
/// must not drop the other.
#[test]
fn two_events_in_one_frame_do_not_share_a_key() {
    let mut m = Mixer::new();
    m.set_state(0);
    m.set_recording(true);
    m.begin_frame();
    m.queue_event_from(Event::Steam, Who::NONE, 1.0, 0.5, 1.0, 0.0);
    m.queue_event_from(Event::Splash, Who::new(Brush::Soldier), 1.0, 0.5, 1.0, 0.0);
    m.finish_frame();
    assert_eq!(m.started_voices().len(), 2, "one event dropped the other");
}
