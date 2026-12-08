//! The start gates: the frame cap and its exemptions, the per-second budget, the
//! per-sound window, and the decay-then-count smoothing.

use super::catalog::Event;
use super::gates::Gates;
use super::names::{Id, Key};
use super::presets::Preset;
use super::voice::Voice;
use super::*;

#[test]
fn frame_budget_and_window() {
    let mut g = Gates::new();
    for i in 0..FRAME_STARTS {
        let now = i as f32 * 0.001;
        assert!(g.frame_open(now, false), "start {i} refused");
        g.note_frame(now);
    }
    assert!(!g.frame_open(0.05, false), "frame budget should be full");
    assert!(
        g.frame_open(WINDOW + 0.01, false),
        "frame budget should reopen"
    );
}

/// `always` and `burst` skip the 8-per-frame cap (`:8221-8224`), but their starts
/// still count inside the window.
#[test]
fn the_frame_cap_exempts_always_and_burst() {
    let mut g = Gates::new();
    for _ in 0..FRAME_STARTS {
        g.note_frame(0.0);
    }
    assert!(!g.frame_open(0.05, false));
    assert!(g.frame_open(0.05, true), "an exempt sound was refused");
    g.note_frame(0.05);
    // The exempt start extends the window for everyone, as `started.push` does.
    assert!(!g.frame_open(0.099, false));
    assert!(g.frame_open(0.101, false));
}

#[test]
fn per_sound_budget() {
    let mut g = Gates::new();
    let hit = Key::Preset(Preset::Hit);
    assert!(g.allow(hit, 2.0, 0.0));
    assert!(g.allow(hit, 2.0, 0.01));
    assert!(
        !g.allow(hit, 2.0, 0.02),
        "third start inside the window must be refused"
    );
    assert!(g.allow(hit, 2.0, WINDOW + 0.02), "window should reopen");
    assert!(
        g.allow(Key::Preset(Preset::Bite), 2.0, 0.03),
        "a different name has its own budget"
    );
}

#[test]
fn recent_counts_only_inside_the_window() {
    let mut g = Gates::new();
    let key = Key::Voice(Voice::Steam);
    assert_eq!(g.recent(key, 0.0), 0);
    assert!(g.allow(key, 99.0, 0.0));
    assert!(g.allow(key, 99.0, 0.05));
    assert_eq!(g.recent(key, 0.09), 2);
    assert_eq!(g.recent(key, WINDOW + 0.01), 1);
    assert_eq!(g.recent(key, WINDOW + 0.06), 0);
}

/// The per-second test (`:8228-8237`): at or under the budget every draw passes;
/// over it, only a draw under `budget / asked` does.
#[test]
fn per_second_budget_falls_with_the_asked_count() {
    let mut g = Gates::new();
    for _ in 0..4 {
        g.note_asked(Id::Steam);
    }
    // asked 4 against a budget of 2: half the draws pass.
    assert!(g.per_second_allows(Id::Steam, 2.0, 0.49));
    assert!(!g.per_second_allows(Id::Steam, 2.0, 0.51));
    // At or under budget nothing is refused.
    assert!(g.per_second_allows(Id::Steam, 4.0, 0.999));
    assert!(g.per_second_allows(Id::Steam, 9.0, 0.999));
    // Another name has its own count.
    assert!(g.per_second_allows(Id::SlimeHop, 2.0, 0.999));
}

/// `asked` decays with a 1 s time constant (`:8198-8200`), so a quiet second
/// restores most of the budget.
#[test]
fn asked_decays_over_a_second() {
    let mut g = Gates::new();
    for _ in 0..40 {
        g.note_asked(Id::Steam);
    }
    assert!(!g.per_second_allows(Id::Steam, 2.0, 0.1));
    // One second later the 40 have decayed by e, then one request is counted.
    g.settle(1.0, 0);
    g.note_asked(Id::Steam);
    let want = 40.0 / std::f32::consts::E + 1.0;
    assert!((g.asked(Id::Steam) - want).abs() < 1e-3, "decay-then-count");
    let ratio = 2.0 / want;
    assert!(g.per_second_allows(Id::Steam, 2.0, ratio * 0.9));
    assert!(!g.per_second_allows(Id::Steam, 2.0, ratio * 1.1));
}

/// The limiter is keyed by reference name (`:8238-8240`, `:7723-7729`), never by
/// the preset a name collapses into: `lightning-water` at its own window holds
/// while `spell` starts.
#[test]
fn lightning_water_at_its_limit_does_not_block_spell() {
    let water = Event::WaterShock.route(Who::NONE, 1.0, 0.37, 0.0).voices()[0].key;
    let spell = Event::Spell.route(Who::NONE, 1.0, 0.0, 0.0).voices()[0].key;
    assert_ne!(water, spell, "two reference names share a limiter key");
    let mut g = Gates::new();
    // lightning-water: max 12, r = 0, so 24 starts fill the window.
    for i in 0..24 {
        assert!(g.allow(water, 24.0, i as f32 * 0.001), "start {i} refused");
    }
    assert!(
        !g.allow(water, 24.0, 0.03),
        "lightning-water's window must hold"
    );
    assert!(
        g.allow(spell, 2.0, 0.031),
        "spell was blocked by lightning-water's window"
    );
}

/// `steam` and `splash` are different reference names even though both collapse
/// into the Splash preset, so each has its own window.
#[test]
fn steam_and_splash_have_independent_windows() {
    let mut g = Gates::new();
    let (steam, splash) = (Key::Voice(Voice::Steam), Key::Voice(Voice::Splash));
    assert!(g.allow(steam, 2.0, 0.0));
    assert!(g.allow(steam, 2.0, 0.01));
    assert!(!g.allow(steam, 2.0, 0.02), "steam's window must hold");
    assert!(
        g.allow(splash, 2.0, 0.03),
        "splash was blocked by steam's window"
    );
    assert!(g.allow(splash, 2.0, 0.04));
    assert!(!g.allow(splash, 2.0, 0.05), "splash's window must hold");
    assert!(
        g.allow(steam, 2.0, WINDOW + 0.01),
        "steam's window did not reopen"
    );
}

/// A name's window is its own clock: another name starting inside it neither
/// extends it nor counts towards its cap.
#[test]
fn a_names_window_closes_and_reopens_on_its_own_cadence() {
    let mut g = Gates::new();
    let steam = Key::Voice(Voice::Steam);
    assert!(g.allow(steam, 2.0, 0.0));
    assert!(g.allow(steam, 2.0, 0.02));
    assert!(!g.allow(steam, 2.0, 0.03), "steam's cap must hold");
    assert!(g.allow(Key::Voice(Voice::Splash), 2.0, 0.05));
    // The 0.0 start has expired at 0.1 s, the 0.02 one has not: one left.
    assert_eq!(g.recent(steam, WINDOW + 0.001), 1);
    assert!(
        g.allow(steam, 2.0, WINDOW + 0.001),
        "steam's window did not reopen on its own cadence"
    );
}

/// `demand = demand·exp(-dt) + audible` (`:8198-8199`): the old value decays
/// first, then this frame's count is added, and `r` reads the result.
#[test]
fn demand_decays_then_counts_the_frame() {
    let mut g = Gates::new();
    assert_eq!(g.demand_r(), 0.0, "an empty frame is below the floor");
    g.settle(0.0, 30);
    assert_eq!(g.demand(), 30.0);
    assert!((g.demand_r() - 1.0).abs() < 1e-6, "30 saturates r");
    g.settle(0.5, 4);
    let want = 30.0 * (-0.5f32).exp() + 4.0;
    assert!((g.demand() - want).abs() < 1e-4, "{} != {want}", g.demand());
    assert!(
        (g.demand_r() - ((want - 8.0) / 22.0).clamp(0.0, 1.0)).abs() < 1e-6,
        "r does not read the settled demand"
    );
}
