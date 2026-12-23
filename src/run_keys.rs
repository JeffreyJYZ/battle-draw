//! Key routing: the reference's one global chain, then this app's additions.
//!
//! The reference binds everything in a single handler with no screen split (`1ba73cf.js`,
//! module 326): Escape closes a report, Space pauses, Enter starts a held round or a new battle,
//! `C`/`E`/`M`/Backquote act always, Period steps while paused, Tab cycles the rows (Shift back),
//! and a digit selects a slot. The whole chain is wrapped in `!metaKey && !ctrlKey && !altKey`.
//!
//! The reference has one screen — one canvas that is the game at all times — so "always" means
//! "whatever the player is looking at". This port has three screens, so [`chain`] keeps its order
//! and gates each key on the screen whose state it can actually change: the drawing keys only
//! while the editor is in front of the player, Space on the editor (whose hint advertises it) and
//! a live round, Backquote on either live screen (2026-12-16). The reference's own gate
//! (`if(this.report){Escape only}`) becomes
//! [`Screen::Result`]: the port merges its banner and report card into that one screen.
//! [`additions`] holds the bindings the reference has no line for, which README lists.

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

/// One character `1` through `9`, matched as text. Rune's `KeyEvent` carries only the logical
/// `Key` and `Mods` (`rune-edit/src/keys.rs:413-417`); the physical `Digit1`/`Numpad1` code lives
/// in `PhysicalInput` (`rune/src/input/physical_input.rs:32-54`) and never reaches this handler.
/// So a numpad digit also picks a slot, unlike the bundle's `/^Digit[1-9]$/` on `event.code`
/// (recorded divergence, 2026-12-16).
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

/// The reference's chain, in its order, each key gated on the screen it can change.
///
/// The reference wraps the whole chain in the report state: with a report open only Escape
/// does anything (`1ba73cf.js` `onKey`, `if(this.report)"Escape"===t.code&&(this.report=null);else
/// …`). The port's result screen is the merged banner-plus-card, so it is that "report open"
/// state and nothing but Escape acts there. On the other two screens a key is taken only when
/// its target is visible: the drawing and palette keys need the editor's canvas; Space pauses the
/// editor too, since its hint advertises the key and the editor already draws the paused pill
/// (`editor/mod.rs:258-260`); Backquote toggles the always-present stats state on both screens
/// (2026-12-16), though `stats::block` needs a `&Battle` and draws only on the battle.
fn chain(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // The reference's report gate: on the card only Escape acts.
    if s.screen == Screen::Result {
        if is_escape(ev) {
            s.back_to_editor();
            return true;
        }
        return false;
    }
    // `Space` pauses the editor as its hint says and a live round as the binding says
    // (`1ba73cf.js` `onKey`). The editor has no sim to freeze, but its view already draws the
    // paused pill (`editor/mod.rs:258-260`), so the advertised key has a visible effect there
    // (2026-12-16); drawing and erasing still work when the pill shows.
    if text(ev) == " " {
        s.paused = !s.paused;
        return true;
    }
    // `Enter` releases a held round (`startRound`). The card's rematch and the editor's start
    // are additions, because the reference has no screen for either; on a running round there
    // is nothing left to release.
    if is_enter(ev) {
        if s.screen == Screen::Battle && s.battle.as_ref().is_some_and(|b| !b.started) {
            s.start_round();
            return true;
        }
        return false;
    }
    // `M` is the one reference key bound on both live screens: the battle has its speaker and
    // the editor's hint line advertises it, and the persisted flag serves the whole session.
    if matches!(text(ev), "m" | "M") {
        s.toggle_mute();
        return true;
    }
    // `Backquote` is the physical key, so its shifted form `~` is the same binding. The state it
    // toggles lives on the always-present `EditorFields`, and the bundle's one-screen app has no
    // screen gate, so the editor takes it too (2026-12-16). The card is already gated above.
    if matches!(text(ev), "`" | "~") {
        s.editor.debug_stats.toggle();
        tx.request_poll();
        return true;
    }
    // Everything below edits the drawing or its chrome, which only the editor shows. A `C` or an
    // `E` pressed behind a field or a card would change ink the player cannot see, and the round
    // rebuilt from that ink is the one that can never end.
    let editor = s.screen == Screen::Editor;
    match text(ev) {
        "c" | "C" if editor => {
            s.clear();
            return true;
        }
        "e" | "E" if editor => {
            s.toggle_erase_mode();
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
    if is_tab(ev) && editor {
        // `toolbar.nextTab(t.shiftKey ? -1 : 1)`: the next row, wrapping, backwards on Shift.
        let n = crate::ui::palette::TAB_LABELS.len();
        let step = if ev.mods.shift { n - 1 } else { 1 };
        let t = (s.editor.tab_index + step) % n;
        s.open_tab(t);
        tx.request_poll();
        return true;
    }
    let digit = text(ev);
    if editor && is_slot_digit(digit) {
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
        // `R` and `Enter` rebuild the round from the card; the reference binds only `Enter`
        // there, and its report gate stops everything else.
        Screen::Result => {
            if matches!(text(ev), "r" | "R") || is_enter(ev) {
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
        b.world.recount_cohort_sizes();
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
