//! Key routing and the two keys that act on the field: `Period`'s single step and erase's sweep.
//!
//! Split from [`super`] so the frame loop stays one readable file. Everything here takes the same
//! [`AppState`] the loop drives, so a key is one call away from the state it changes.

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
                // `Period` while paused steps exactly one tick (`1ba73cf.js`
                // `"Period"===t.code&&e.paused&&e.stepOnce()`).
                "." if s.paused => {
                    step_once(s);
                    tx.request_poll();
                    true
                }
                // `Backquote` toggles the debug stats block (`1ba73cf.js` `toggleStats`).
                "`" | "~" => {
                    s.editor.debug_stats.toggle();
                    tx.request_poll();
                    true
                }
                "m" | "M" => {
                    s.toggle_mute();
                    true
                }
                // `KeyE` toggles the eraser on every screen in the reference: its `onKey` has no
                // screen split, and the canvas it erases is the field itself (`1ba73cf.js`).
                "e" | "E" => {
                    s.editor.toggle_erase_mode();
                    tx.request_poll();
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

/// `Period` on a paused round: exactly one fixed tick, with nothing banked in the clock.
///
/// Extracted `stepOnce()` (`c3e6031.pretty.js:10398-10399`, loop `:8749-8751`): the tick runs
/// once and `acc` is untouched, so resuming does not catch up a frame it never owed.
pub fn step_once(s: &mut AppState) -> bool {
    if !s.paused {
        return false;
    }
    let Some(b) = s.battle.as_mut() else {
        return false;
    };
    if b.done || !b.started {
        return false;
    }
    b.tick(1.0 / 60.0);
    s.ticks += 1;
    if let Some(b) = s.battle.as_mut() {
        s.audio.pump(&mut b.world.sounds, 1.0 / 60.0);
    }
    s.finish_if_done();
    true
}

/// The field sweep: erase cuts the drawing and frees the units a held round already holds.
///
/// Extracted `eraseCircle` (`c3e6031.pretty.js:6959-6969`): every live unit whose centre is in
/// the circle is freed, and the cohorts are recounted so the morale that reads them follows
/// (`groups.update`, `:2871`). Only a held round is swept: the drawing is the field until Start,
/// and a fighting round's units have moved off it.
pub fn erase_field(s: &mut AppState, x: f32, y: f32) {
    let reach = s.editor.brush_size * 0.5;
    let circles = editor::sweep::erase_drawing(&mut s.editor, x, y);
    let Some(b) = s.battle.as_mut() else {
        return;
    };
    if b.started {
        return;
    }
    let mut freed = 0;
    for c in &circles {
        freed += editor::sweep::erase_units(&mut b.world.units, *c, reach);
    }
    if freed > 0 {
        b.world.sync_cohorts();
    }
}

/// A drag on the held field: the secondary button, or erase mode, sweeps the circle across it.
///
/// The reference erases on the same canvas it draws on (`:9644-9647`), so the held field is swept
/// here the way the editor's canvas is swept there; the drawing is cut by the same call, which
/// keeps the round Start will fight identical to the ink on screen.
pub fn on_field_drag(s: &mut AppState, d: &mut rune::Drag, tx: &mut Tx) {
    if d.phase == rune::Phase::Up {
        s.editor.last_erase = None;
        tx.live_only();
        return;
    }
    s.editor.cursor = editor::BrushCursor::at(true, d.x, d.y);
    if tx.button() == rune::PointerButton::Secondary || s.editor.erase_mode {
        erase_field(s, d.x, d.y);
    }
    tx.live_only();
}
