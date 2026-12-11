//! Controls on each screen: the editor's icon buttons, the battle's start/pause/sound, the
//! step and stats keys, and the result's two actions.

use super::support::*;
use crate::app::AppState;
use crate::types::Screen;
use rune::{Key, KeyEvent};

/// Erase and clear each run once: the fill follows the mode, and one clear is one undo step.
#[test]
fn editor_buttons_press_exactly_once() {
    let mut rt = runtime(AppState::headless(), REF);
    click_key(&mut rt, "icon-erase");
    settle(&mut rt);
    assert!(rt.state.editor.erase_mode);
    assert_eq!(
        info(&rt.elements(), "icon-erase").fill,
        crate::ui::theme::palette().chip_selected
    );
    click_key(&mut rt, "icon-erase");
    settle(&mut rt);
    assert!(!rt.state.editor.erase_mode);
    assert_eq!(info(&rt.elements(), "icon-erase").fill, rune::Color::WHITE);
    rt.state.editor.drawing.strokes.push(stroke());
    click_key(&mut rt, "icon-clear");
    assert!(rt.state.editor.drawing.strokes.is_empty());
    assert!(rt.state.editor.undo(), "one clear is one undo step");
    assert_eq!(rt.state.editor.drawing.strokes.len(), 1);
}

/// The speaker mutes on both screens: the editor used to draw it dead while the battle made it
/// live, which is backwards from what a player learns.
#[test]
fn the_speaker_mutes_from_the_editor_too() {
    let mut rt = runtime(AppState::headless(), REF);
    click_key(&mut rt, "icon-sound");
    assert!(rt.state.muted);
    assert_eq!(rt.state.mute_pref.writes(), 1);
    click_key(&mut rt, "icon-sound");
    assert!(!rt.state.muted);
    assert_eq!(rt.state.mute_pref.writes(), 2);
}

/// Start, pause and sound each act once per click, at every size.
#[test]
fn battle_buttons_press_exactly_once() {
    for size in SIZES {
        let mut rt = runtime(battle_state(true), size);
        click_key(&mut rt, "start");
        settle(&mut rt);
        assert!(rt.state.battle.as_ref().unwrap().started);
        assert!(!rt.state.paused);
        assert!(!present(&rt, "start"));
        click_key(&mut rt, "icon-pause");
        settle(&mut rt);
        assert!(rt.state.paused);
        assert!(present(&rt, "paused"));
        // The pause control offers a resume mark while the round is frozen; it is a drawn
        // vector on the shared strip (`topbar::glyph_for`), not a text glyph.
        assert!(present(&rt, "icon-pause"));
        click_key(&mut rt, "icon-pause");
        assert!(!rt.state.paused);
        click_key(&mut rt, "icon-sound");
        assert!(rt.state.muted);
        assert_eq!(rt.state.mute_pref.writes(), 1);
        click_key(&mut rt, "icon-sound");
        assert!(!rt.state.muted);
        assert_eq!(rt.state.mute_pref.writes(), 2);
    }
}

/// The step and stats keys, which have no button, each act once: one tick, one toggle.
#[test]
fn step_and_stats_keys_each_act_once() {
    let mut rt = runtime(battle_state(false), REF);
    rt.on_key = Some(crate::run::on_key);
    rt.frame(0.0);
    rt.key(KeyEvent::from(Key::Text(" ".into())));
    rt.frame(1.0 / 60.0);
    assert!(rt.state.paused);
    let ticks = rt.state.ticks;
    rt.key(KeyEvent::from(Key::Text(".".into())));
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.ticks, ticks + 1, "a step is exactly one tick");
    assert!(!rt.state.editor.debug_stats.open());
    rt.key(KeyEvent::from(Key::Text("`".into())));
    settle(&mut rt);
    assert!(rt.state.editor.debug_stats.open());
    assert!(present(&rt, "stats"));
    rt.key(KeyEvent::from(Key::Text("`".into())));
    settle(&mut rt);
    assert!(!rt.state.editor.debug_stats.open());
    assert!(!present(&rt, "stats"));
}

/// Close returns to the editor and drops the round; New battle builds exactly one round.
#[test]
fn result_buttons_do_their_one_action() {
    let mut rt = runtime(result_state(), REF);
    click_key(&mut rt, "result-action-Close");
    assert_eq!(rt.state.screen, Screen::Editor);
    assert!(rt.state.battle.is_none() && rt.state.outcome.is_none() && rt.state.report.is_none());

    let mut rt = runtime(result_state(), REF);
    let seed = rt.state.seed;
    click_key(&mut rt, "result-action-New battle");
    assert_eq!(rt.state.screen, Screen::Battle);
    assert_eq!(rt.state.seed, seed + 1, "one press builds one battle");
    assert!(rt.state.battle.is_some() && rt.state.outcome.is_none());
}
