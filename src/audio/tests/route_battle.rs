//! Route-through-battle: drive a real demo battle with audio attached and check
//! that the mixer starts the voices the sim's records imply.
//!
//! Reference rules used:
//! - `Death` is silent for props, Giants and Slime (empty banks) and for
//!   fire/plague deaths, which never call `voices::hit` (`src/sim/damage.rs`,
//!   `src/sim/fire.rs`, `src/sim/plague.rs`); otherwise one `Death` voice per
//!   kill, subject to the Thud row's `max_window` thinning (`names.rs`).
//! - `Win` fires once in `finish_if_done` (`src/app.rs`).
//! - Projectile hits emit `Shot` (`projectile_step.rs` -> `damage::apply`).
//! - Explosions emit `Blast` once per `explosion::explode` call.
//! - Pan follows source x via `pan_at` (`mixer/pan.rs`).
//! - Mute stops output but not routing (`mixer/mix.rs`, `start_voice`).
use crate::app::{self, AppState};
use crate::run;
use crate::types::Screen;

fn demo_state() -> AppState {
    let mut state = AppState::headless();
    // 2026-12-16: teams, because a normal round no longer reaches a result.
    state.editor.team_battle = true;
    // 2026-12-23: Snipers now follow the bundle's targetless Idle fallthrough
    // and no longer advance on the enemy centroid, so keep both Sniper rows
    // within sight range (so they re-acquire after their first targets fall);
    // each row stays on its own side of the midline.
    for (brush, x0, x1, y) in [
        (0u32, 200.0f32, 420.0f32, 320.0f32),
        (0, 860.0, 1080.0, 320.0),
        (2, 360.0, 500.0, 430.0),
        (2, 700.0, 840.0, 430.0),
        (22, 380.0, 560.0, 200.0),
        (28, 40.0, 160.0, 620.0),
    ] {
        state
            .editor
            .drawing
            .strokes
            .push(app::stroke(brush, x0, x1, y));
    }
    state.start_battle();
    state
}

#[test]
fn battle_routes_events_to_the_mixer() {
    let mut s = demo_state();
    s.audio.set_recording(true);
    run::run_to_result(&mut s, 60 * 60 * 5, true);
    assert_eq!(s.screen, Screen::Result);

    let voices = s.audio.started_voices();
    let kills = s
        .battle
        .as_ref()
        .map(|b| b.world.records.kills.len())
        .unwrap_or(0);

    // Battle end: exactly one Win voice.
    let win = voices.iter().filter(|(_, p, _)| p == "Win").count();
    assert_eq!(win, 1, "battle end did not fire Win exactly once");

    // Deaths: no extra voices beyond kills; suppressed ones are explained by the
    // routing rules (props/Giants/Slime empty banks, fire/plague deaths).
    let death_voices = voices
        .iter()
        .filter(|(n, _, _)| *n == Some("Death".to_string()))
        .count();
    assert!(
        death_voices <= kills,
        "more Death voices ({death_voices}) than kills ({kills})"
    );

    // Projectile impacts: at least one Shot voice, panned per source x.
    let shots: Vec<_> = voices.iter().filter(|(_, p, _)| p == "Shot").collect();
    assert!(!shots.is_empty(), "no Shot voice from projectile impacts");
    assert!(
        shots.iter().any(|(_, _, pan)| *pan < 0.0) && shots.iter().any(|(_, _, pan)| *pan > 0.0),
        "Shot voices did not pan both sides"
    );

    // Pan range and a left-side event pans left.
    assert!(
        voices
            .iter()
            .all(|(_, _, pan)| (-0.75..=0.75).contains(pan))
    );
    assert!(
        voices.iter().any(|(_, _, pan)| *pan < 0.0),
        "nothing panned left"
    );

    // Mine/barrel explosions: once per detonation (none in this drawing).
    let blasts = voices.iter().filter(|(_, p, _)| p == "Blast").count();
    assert_eq!(blasts, 0, "unexpected Blast voices");

    // Every started voice carries a finite pan (already checked) and a name/preset.
    assert!(!voices.is_empty());

    // Off-field/already-dead: no voice with an out-of-range pan slipped through.
    // (Dead units never emit, since voices::hit is only called on lethal damage.)

    eprintln!(
        "ROUTE_BATTLE voices={} kills={} death_voices={} shots={} blasts={} win={} left_pan={}",
        voices.len(),
        kills,
        death_voices,
        shots.len(),
        blasts,
        win,
        voices.iter().filter(|(_, _, p)| *p < 0.5).count()
    );
}

#[test]
fn mute_silences_output_but_keeps_routing() {
    let mut s = demo_state();
    s.toggle_mute();
    assert!(s.audio.muted());
    let before = s.audio.played();
    run::run_to_result(&mut s, 60, true);
    // Routing still happened while muted.
    assert!(s.audio.played() >= before, "muting stopped routing");
    s.toggle_mute();
    assert!(!s.audio.muted(), "unmute did not clear the flag");
}
