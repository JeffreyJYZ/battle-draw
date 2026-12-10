//! Key routing: the reference's one global chain, then this app's additions.
//!
//! The reference binds everything in a single handler with no screen split (`1ba73cf.js`,
//! module 326): Escape closes a report, Space pauses, Enter starts a held round or a new battle,
//! `C`/`E`/`M`/Backquote act always, Period steps while paused, Tab cycles the rows (Shift back),
//! and a digit selects a slot. The whole chain is wrapped in `!metaKey && !ctrlKey && !altKey`.
//! [`chain`] reproduces it in that order on every screen; [`additions`] holds the bindings the
//! reference has no line for, which README lists.

use crate::app::AppState;
use crate::editor;
use crate::types::Screen;
use rune::{Key, KeyEvent, Tx};

/// `Enter` or `Numpad Enter`, the reference's `"Enter" | "NumpadEnter"`.
fn is_enter(ev: &KeyEvent) -> bool {
    matches!(ev.key, Key::Enter) || matches!(text(ev), "\r" | "\n")
}

/// `Escape` arrives as its own variant, so a text match never sees it.
fn is_escape(ev: &KeyEvent) -> bool {
    matches!(ev.key, Key::Escape)
}

/// `Tab`, as the host sends it; a script or a test may send the text form.
fn is_tab(ev: &KeyEvent) -> bool {
    matches!(ev.key, Key::Tab) || text(ev) == "\t"
}

fn text(ev: &KeyEvent) -> &str {
    match &ev.key {
        Key::Text(t) => t.as_str(),
        _ => "",
    }
}

/// The reference's guard, `!t.metaKey && !t.ctrlKey && !t.altKey`; Shift stays, as `Tab` reads it.
fn shortcut_held(ev: &KeyEvent) -> bool {
    ev.mods.cmd || ev.mods.ctrl || ev.mods.alt || ev.mods.logo
}

/// One character `1` through `9`: `/^Digit[1-9]$/`.
fn is_slot_digit(t: &str) -> bool {
    t.len() == 1 && matches!(t.as_bytes()[0], b'1'..=b'9')
}

/// Routes a key: the reference's chain first, then our additions. Returns whether it was taken.
pub fn on_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if !shortcut_held(ev) && chain(s, ev, tx) {
        return true;
    }
    additions(s, ev, tx)
}

/// The reference's whole keyboard surface, in its order, with no screen in any condition.
fn chain(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // On the result, `Escape` closes the report and nothing else.
    if s.screen == Screen::Result && is_escape(ev) {
        s.back_to_editor();
        return true;
    }
    // `Space` toggles pause everywhere, the editor and the card included.
    if text(ev) == " " {
        s.paused = !s.paused;
        return true;
    }
    // `Enter` releases a held round, then rebuilds a finished one, and otherwise falls through as
    // the reference's two guarded cases do.
    if is_enter(ev) {
        if s.battle.as_ref().is_some_and(|b| !b.started) {
            s.start_round();
            return true;
        }
        if s.screen == Screen::Result {
            s.rematch();
            return true;
        }
        return false;
    }
    match text(ev) {
        "c" | "C" => {
            s.clear();
            return true;
        }
        "e" | "E" => {
            s.toggle_erase_mode();
            tx.request_poll();
            return true;
        }
        "m" | "M" => {
            s.toggle_mute();
            return true;
        }
        // `Backquote` is the physical key, so its shifted form `~` is the same binding.
        "`" | "~" => {
            s.editor.debug_stats.toggle();
            tx.request_poll();
            return true;
        }
        "." if s.paused => {
            step_once(s);
            tx.request_poll();
            return true;
        }
        _ => {}
    }
    if is_tab(ev) {
        // `toolbar.nextTab(t.shiftKey ? -1 : 1)`: the next row, wrapping, backwards on Shift.
        let n = crate::ui::palette::TAB_LABELS.len();
        let step = if ev.mods.shift { n - 1 } else { 1 };
        let t = (s.editor.tab_index + step) % n;
        s.open_tab(t);
        tx.request_poll();
        return true;
    }
    let digit = text(ev);
    if is_slot_digit(digit) {
        s.select_slot(digit.as_bytes()[0] as usize - b'1' as usize);
        tx.request_poll();
        return true;
    }
    false
}

/// Bindings the reference has no line for; each names the screen it acts on, and README lists it.
fn additions(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // The only modifier chord we own is the Command-key undo pair; any other held chord is
    // nothing of ours either.
    if shortcut_held(ev) && !matches!(ev.key, Key::Command(_)) {
        return false;
    }
    match s.screen {
        // `T` team mode, `U`/`R` undo and redo, the Command-key forms, and `Enter` building the
        // battle from the drawing: the reference has no editor screen to fill that case.
        Screen::Editor => {
            if editor::on_key(s, ev, tx) {
                s.sync_team_mode();
                return true;
            }
            if is_enter(ev) {
                s.start_battle();
                return true;
            }
            false
        }
        // `Escape` leaves a live round, where the reference's report-gated `Escape` does nothing.
        Screen::Battle => {
            if is_escape(ev) {
                s.back_to_editor();
                return true;
            }
            false
        }
        // `R` rebuilds the round from the card; the reference binds only `Enter` there.
        Screen::Result => {
            if matches!(text(ev), "r" | "R") {
                s.rematch();
                return true;
            }
            false
        }
    }
}

/// `Period` on a paused round: exactly one fixed tick, nothing banked (`stepOnce`,
/// `c3e6031.pretty.js:10398-10399`), so resuming catches up nothing it never owed.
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

/// The field sweep: erase cuts the drawing and frees the units a held round already holds
/// (`eraseCircle`, `c3e6031.pretty.js:6959-6969`); a started round's units have left the field.
pub fn erase_field(s: &mut AppState, x: f32, y: f32) {
    // Full brush radius, as in sweep::erase_drawing (`c3:9679`).
    let reach = s.editor.brush_size;
    let circles = editor::sweep::erase_drawing(s, x, y);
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

/// A drag on the held field: the secondary button, or erase mode, sweeps the circle across it, so
/// Start fights exactly the ink left on screen (`:9644-9647`).
pub fn on_field_drag(s: &mut AppState, d: &mut rune::Drag, tx: &mut Tx) {
    if d.phase == rune::Phase::Up {
        // The view never reads `last_erase`, so this phase need not rebuild it.
        s.editor.last_erase = None;
        tx.live_only();
        return;
    }
    s.editor.cursor = editor::BrushCursor::at(true, d.x, d.y);
    if tx.button() == rune::PointerButton::Secondary || s.editor.erase_mode {
        // The sweep cuts the drawing and frees units the held field draws from the world, so
        // this change must commit or the erased units stay on screen.
        erase_field(s, d.x, d.y);
    }
}
