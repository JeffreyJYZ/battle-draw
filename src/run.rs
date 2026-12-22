//! Frame loop and the headless run: what drives [`AppState`] forward.

use crate::app::AppState;
use crate::sim::battle::Battle;
use crate::types::Screen;
use rune::Tx;

#[path = "run_keys.rs"]
mod keys;
pub use keys::{erase_field, on_field_drag, on_key, step_once};

/// Hand a battle's queued events and its held flame beds to the mixer. `live`
/// is false while the round is not advancing (held, paused, done), which is the
/// reference's paused argument to `flames` (`c3e6031.pretty.js:8248`): an empty
/// list releases any bed still sounding.
fn pump_audio(audio: &mut crate::audio::Engine, b: &mut Battle, dt: f32, live: bool) {
    let (beds, n) = if live {
        crate::sim::voices::flame_beds(&b.world)
    } else {
        (
            [crate::audio::FlameBed::default(); crate::audio::MAX_FLAME_BEDS],
            0,
        )
    };
    audio.set_flame_beds(&beds[..n], b.world.w);
    let (march, crowd) = if live {
        crate::sim::voices::March::read(&b.world).beds()
    } else {
        (false, false)
    };
    audio.set_march_beds(march, crowd);
    audio.pump(&mut b.world.sounds, dt);
}

/// One frame: fixed 1/60 s ticks, capped at 4 per frame, then one render.
pub fn poll(s: &mut AppState, now: f64, tx: &mut Tx) -> bool {
    // The team switch lives on the editor's chrome, so the app applies its edge once
    // per frame, before anything reads the field.
    s.sync_team_mode();
    let frame_dt = match s.last_time {
        Some(t) => (now - t).min(0.25) as f32,
        None => 0.0,
    };
    s.last_time = Some(now);
    if frame_dt > 0.0 {
        s.editor.debug_stats.sample_frame(frame_dt);
    }
    if s.screen != Screen::Battle {
        return false;
    }
    // A held round is frozen: the clock is not advanced, so nothing is banked for the
    // first tick after Start. That is the reference's `holding` gate (`:6169`, `:6690`),
    // which only team mode ever enters.
    // Its queued sounds still drain, so a voice already asked for is not held with it.
    if s.battle.as_ref().map(|b| !b.started).unwrap_or(true) {
        if let Some(b) = s.battle.as_mut() {
            pump_audio(&mut s.audio, b, frame_dt, false);
        }
        return false;
    }
    if s.battle.as_ref().map(|b| b.done).unwrap_or(false) {
        s.finish_if_done();
        if let Some(b) = s.battle.as_mut() {
            pump_audio(&mut s.audio, b, frame_dt, false);
        }
        return true;
    }
    if s.paused {
        if let Some(b) = s.battle.as_mut() {
            pump_audio(&mut s.audio, b, frame_dt, false);
        }
        return false;
    }
    let ticks = s.clock.advance(frame_dt).min(4);
    s.ticks += u64::from(ticks);
    let tick_started = std::time::Instant::now();
    for _ in 0..ticks {
        match s.battle.as_mut() {
            Some(b) if !b.done => b.tick(1.0 / 60.0),
            _ => break,
        }
    }
    if ticks > 0 {
        let ms = tick_started.elapsed().as_secs_f32() * 1e3 / f32::from(ticks as u16);
        s.editor.debug_stats.sample_tick(ms);
    }
    // Every tick's new events go out once, after the ticks and before the next frame is asked
    // for: a burst is bounded by the ring, so 5000 hits in one tick is not 5000 voices.
    if let Some(b) = s.battle.as_mut() {
        pump_audio(&mut s.audio, b, frame_dt, true);
    }
    tx.request_poll();
    true
}

/// Runs the sim to a result with no renderer, as the demo and tests do.
///
/// Only a team round is held, so the headless caller says whether it presses Start
/// itself: `start_now = true` releases a held round and runs it unattended (the demo),
/// and `false` leaves it held exactly as a click would, so a test can prove the units do
/// not move before the trigger. A normal round ignores the flag: it is already running.
pub fn run_to_result(s: &mut AppState, max_frames: u32, start_now: bool) -> bool {
    let mut tx = Tx::default();
    if start_now {
        s.start_round();
    }
    for i in 0..max_frames {
        if s.screen != Screen::Battle {
            break;
        }
        poll(s, 1.0 / 60.0 * f64::from(i + 1), &mut tx);
    }
    s.screen == Screen::Result
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "run_tests_keys.rs"]
mod key_tests;
