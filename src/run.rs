//! Frame loop, key routing and the headless run: what drives [`AppState`] forward.

use crate::app::AppState;
use crate::editor;
use crate::types::Screen;
use rune::Tx;

/// Keys for the screen showing. Returns whether the key was consumed.
pub fn on_key(s: &mut AppState, ev: &rune::KeyEvent, tx: &mut Tx) -> bool {
    let key = match &ev.key {
        rune::Key::Text(t) => t.as_str(),
        _ => return false,
    };
    match s.screen {
        Screen::Editor => {
            if editor::on_key(&mut s.editor, ev, tx) {
                return true;
            }
            if matches!(key, "\r" | "\n") {
                s.start_battle();
                return true;
            }
            false
        }
        Screen::Battle => match key {
            " " => {
                s.paused = !s.paused;
                true
            }
            "m" | "M" => {
                s.toggle_mute();
                true
            }
            "Escape" => {
                s.back_to_editor();
                true
            }
            _ => false,
        },
        Screen::Result => match key {
            "r" | "R" => {
                s.rematch();
                true
            }
            "e" | "E" | "Escape" => {
                s.back_to_editor();
                true
            }
            _ => false,
        },
    }
}

/// One frame: fixed 1/60 s ticks, capped at 4 per frame, then one render.
pub fn poll(s: &mut AppState, now: f64, tx: &mut Tx) -> bool {
    let frame_dt = match s.last_time {
        Some(t) => (now - t).min(0.25) as f32,
        None => 0.0,
    };
    s.last_time = Some(now);
    if s.screen != Screen::Battle {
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
pub fn run_to_result(s: &mut AppState, max_frames: u32) -> bool {
    let mut tx = Tx::default();
    for i in 0..max_frames {
        if s.screen != Screen::Battle {
            break;
        }
        poll(s, 1.0 / 60.0 * f64::from(i + 1), &mut tx);
    }
    s.screen == Screen::Result
}
