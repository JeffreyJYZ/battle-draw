//! The strip's dead controls must read as dead: paler ring, muted glyph, no pointer, no press.
//! Driven through the real runtime, so a click here is a player's click on the built bar.

use super::{BarMode, DISABLED_RING_ALPHA, button_ink, button_ring, is_live, keys};
use crate::app::AppState;
use crate::ui::theme as t;
use rune::{Cursor, Env, Runtime};

const V: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

fn runtime(state: AppState) -> Runtime<AppState> {
    let mut rt = Runtime::new(state, crate::app::view, V, Env::default());
    rt.frame(0.0);
    rt
}

fn elem(rt: &Runtime<AppState>, key: &str) -> rune::ElementInfo {
    rt.elements()
        .iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
        .clone()
}

fn centre(rt: &Runtime<AppState>, key: &str) -> (f32, f32) {
    let r = elem(rt, key).rect;
    (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5)
}

fn click(rt: &mut Runtime<AppState>, key: &str) {
    let (x, y) = centre(rt, key);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

fn cursor_at(rt: &mut Runtime<AppState>, key: &str) -> Cursor {
    let (x, y) = centre(rt, key);
    rt.pointer_move(x, y);
    rt.cursor()
}

fn test_stroke() -> crate::types::Stroke {
    crate::types::Stroke {
        points: vec![
            crate::types::Vec2 { x: 100.0, y: 400.0 },
            crate::types::Vec2 { x: 500.0, y: 400.0 },
        ],
        width: 12.0,
        brush: 0,
    }
}

fn editor_with_stroke() -> AppState {
    let mut s = AppState::headless();
    s.editor.drawing.strokes.push(test_stroke());
    s
}

/// A normal round with units on the left of the midline, so the battle screen renders.
fn battle() -> AppState {
    let mut s = AppState::headless();
    s.editor.drawing.strokes.push(test_stroke());
    s.start_battle();
    s
}

/// Every strip button on both screens: the ring and glyph ink follow `is_live`, and the
/// pointer follows it too. The builder's own `button_ring`/`button_ink` say what each state
/// draws; the runtime's border and cursor say what was actually built.
#[test]
fn each_strip_button_draws_and_points_by_its_live_state() {
    let p = t::palette();
    for (mode, make) in [
        (BarMode::Editor, AppState::headless as fn() -> AppState),
        (BarMode::Battle, battle as fn() -> AppState),
    ] {
        let mut rt = runtime(make());
        for key in keys(mode) {
            let live = is_live(mode, key);
            let el_key = format!("icon-{key}");
            assert_eq!(
                elem(&rt, &el_key).border_color,
                Some(button_ring(mode, key)),
                "{el_key} ring is not the {mode:?} ring for live={live}"
            );
            let (want_ring, want_ink) = if live {
                (p.hairline, p.icon)
            } else {
                (p.hairline.alpha(DISABLED_RING_ALPHA), p.ink_muted)
            };
            assert_eq!(
                button_ring(mode, key),
                want_ring,
                "{el_key} ring wrong for live={live}"
            );
            assert_eq!(
                button_ink(mode, key),
                want_ink,
                "{el_key} ink wrong for live={live}"
            );
            assert_eq!(
                cursor_at(&mut rt, &el_key),
                if live {
                    Cursor::Pointer
                } else {
                    Cursor::Default
                },
                "{el_key} cursor does not match live={live}"
            );
        }
    }
}

type Snap = (bool, usize, bool, bool);

fn snap(rt: &Runtime<AppState>) -> Snap {
    (
        rt.state.editor.erase_mode,
        rt.state.editor.drawing.strokes.len(),
        rt.state.muted,
        rt.state.paused,
    )
}

/// What one press on `key` does to a snapshot: its one action if live, nothing if dead.
fn pressed(mode: BarMode, key: &str, b: Snap) -> Snap {
    match (mode, key) {
        (BarMode::Editor, "erase") => (!b.0, b.1, b.2, b.3),
        (BarMode::Editor, "clear") => (b.0, 0, b.2, b.3),
        (BarMode::Battle, "pause") => (b.0, b.1, b.2, !b.3),
        (_, "sound") => (b.0, b.1, !b.2, b.3),
        _ => b,
    }
}

/// A press on a live control acts exactly once; a press on a dead one changes nothing.
/// Fresh runtime per button, so each snapshot is the state the click started from.
#[test]
fn only_live_strip_buttons_take_a_press() {
    for (mode, make) in [
        (BarMode::Editor, editor_with_stroke as fn() -> AppState),
        (BarMode::Battle, battle as fn() -> AppState),
    ] {
        for key in keys(mode) {
            let mut rt = runtime(make());
            let before = snap(&rt);
            click(&mut rt, &format!("icon-{key}"));
            assert_eq!(
                snap(&rt),
                pressed(mode, key, before),
                "{mode:?} {key} press did not match its {live} state",
                live = is_live(mode, key)
            );
        }
    }
}

fn broken_audio(in_battle: bool) -> AppState {
    let mut s = if in_battle {
        battle()
    } else {
        AppState::headless()
    };
    s.audio_error = Some("no default output device".to_string());
    s
}

/// A failed audio device is its own state, not "disabled": the speaker keeps its live ring,
/// its pointer and its press on both screens, while the truly dead battle controls stay dead.
#[test]
fn a_failed_audio_device_does_not_disable_the_speaker() {
    let p = t::palette();
    for in_battle in [false, true] {
        let mut rt = runtime(broken_audio(in_battle));
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("audio-error")),
            "the failure reason is not shown"
        );
        assert_eq!(
            elem(&rt, "icon-sound").border_color,
            Some(p.hairline),
            "a failed device faded the speaker's ring"
        );
        assert_eq!(cursor_at(&mut rt, "icon-sound"), Cursor::Pointer);
        click(&mut rt, "icon-sound");
        assert!(rt.state.muted, "a failed device took the speaker's press");
    }

    let mut rt = runtime(broken_audio(true));
    assert_eq!(
        elem(&rt, "icon-erase").border_color,
        Some(button_ring(BarMode::Battle, "erase")),
        "the audio failure changed a dead control's ring"
    );
    assert_eq!(cursor_at(&mut rt, "icon-erase"), Cursor::Default);
}
