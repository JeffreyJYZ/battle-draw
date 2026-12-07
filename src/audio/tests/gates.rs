//! The start gates: the frame cap and its exemptions, the per-second budget, the
//! per-sound window, and the decay-then-count smoothing.

use super::gates::Gates;
use super::names::Id;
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
    assert!(g.allow(0, 2.0, 0.0));
    assert!(g.allow(0, 2.0, 0.01));
    assert!(
        !g.allow(0, 2.0, 0.02),
        "third start inside the window must be refused"
    );
    assert!(g.allow(0, 2.0, WINDOW + 0.02), "window should reopen");
    assert!(
        g.allow(1, 2.0, 0.03),
        "a different preset has its own budget"
    );
}

#[test]
fn recent_counts_only_inside_the_window() {
    let mut g = Gates::new();
    assert_eq!(g.recent(0, 0.0), 0);
    assert!(g.allow(0, 99.0, 0.0));
    assert!(g.allow(0, 99.0, 0.05));
    assert_eq!(g.recent(0, 0.09), 2);
    assert_eq!(g.recent(0, WINDOW + 0.01), 1);
    assert_eq!(g.recent(0, WINDOW + 0.06), 0);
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
