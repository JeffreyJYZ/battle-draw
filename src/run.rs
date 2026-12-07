//! Frame loop, key routing and the headless run: what drives [`AppState`] forward.

use crate::app::AppState;
use crate::editor;
use crate::types::Screen;
use rune::{Key, KeyEvent, Tx};

/// `Enter` or `Numpad Enter`, as the reference's `"Enter" | "NumpadEnter"` (`1ba73cf.js`).
fn is_enter(ev: &KeyEvent) -> bool {
    match &ev.key {
        Key::Enter => true,
        Key::Text(t) => matches!(t.as_str(), "\r" | "\n"),
        _ => false,
    }
}

/// `Escape` arrives as its own key variant, so a text match never sees it.
fn is_escape(ev: &KeyEvent) -> bool {
    matches!(ev.key, Key::Escape)
}

/// Keys for the screen showing. Returns whether the key was consumed.
pub fn on_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let key = match &ev.key {
        Key::Text(t) => t.as_str(),
        _ => "",
    };
    match s.screen {
        Screen::Editor => {
            if editor::on_key(&mut s.editor, ev, tx) {
                s.sync_team_mode();
                return true;
            }
            if is_enter(ev) {
                // The first Enter builds the battle the toggle selects. Team mode holds
                // it (`setTeams` → `setHolding(true)`, `c3e6031.pretty.js:10414`), so its
                // Start pill shows and nothing ticks; normal mode is never held
                // (`holding` starts `false`, `:6803`), so it fights at once.
                s.start_battle();
                return true;
            }
            false
        }
        Screen::Battle => {
            if is_enter(ev) {
                // Extracted `onKey`: `Enter` while `holding` calls `startRound()`
                // (`1ba73cf.js`), the same call the Start button makes.
                s.start_round();
                return true;
            }
            match key {
                " " => {
                    s.paused = !s.paused;
                    true
                }
                "m" | "M" => {
                    s.toggle_mute();
                    true
                }
                _ if is_escape(ev) => {
                    s.back_to_editor();
                    true
                }
                _ => false,
            }
        }
        Screen::Result => {
            // The two labels carry their own keys: `New battle (Enter)` and `Close (Esc)`.
            if is_enter(ev) {
                s.rematch();
                return true;
            }
            if is_escape(ev) {
                s.back_to_editor();
                return true;
            }
            match key {
                "r" | "R" => {
                    s.rematch();
                    true
                }
                "e" | "E" => {
                    s.back_to_editor();
                    true
                }
                _ => false,
            }
        }
    }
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
    if s.screen != Screen::Battle {
        return false;
    }
    // A held round is frozen: the clock is not advanced, so nothing is banked for the
    // first tick after Start. That is the reference's `holding` gate (`:6169`, `:6690`),
    // which only team mode ever enters.
    // Its queued sounds still drain, so a voice already asked for is not held with it.
    if s.battle.as_ref().map(|b| !b.started).unwrap_or(true) {
        if let Some(b) = s.battle.as_mut() {
            s.audio.pump(&mut b.world.sounds, frame_dt);
        }
        return false;
    }
    if s.battle.as_ref().map(|b| b.done).unwrap_or(false) {
        s.finish_if_done();
        if let Some(b) = s.battle.as_mut() {
            s.audio.pump(&mut b.world.sounds, frame_dt);
        }
        return true;
    }
    if s.paused {
        if let Some(b) = s.battle.as_mut() {
            s.audio.pump(&mut b.world.sounds, frame_dt);
        }
        return false;
    }
    let ticks = s.clock.advance(frame_dt).min(4);
    s.ticks += u64::from(ticks);
    for _ in 0..ticks {
        match s.battle.as_mut() {
            Some(b) if !b.done => b.tick(1.0 / 60.0),
            _ => break,
        }
    }
    // Every tick's new events go out once, after the ticks and before the next frame is asked
    // for: a burst is bounded by the ring, so 5000 hits in one tick is not 5000 voices.
    if let Some(b) = s.battle.as_mut() {
        s.audio.pump(&mut b.world.sounds, frame_dt);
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
