//! Our additions, the bindings the reference has no line for, and the keys it ignores.

use super::screens::{all_screens, alt, chord, cmd, ctrl, only_on, unchanged_on};
use super::*;

/// `Escape` leaves a live round on both battle states; the reference's `Escape` case is gated on
/// the report, so this is an addition that cannot collide with the chain.
#[test]
fn escape_leaves_a_live_round() {
    let mut rt = held_battle();
    let before = snap(&rt);
    press(&mut rt, Key::Escape);
    only_on("held battle", &before, &snap(&rt), &["screen", "alive"]);
    assert_eq!(rt.state.screen, Screen::Editor);
    assert!(rt.state.battle.is_none(), "the round must be dropped");

    let mut rt = paused_battle();
    let before = snap(&rt);
    press(&mut rt, Key::Escape);
    only_on(
        "running battle",
        &before,
        &snap(&rt),
        &["screen", "alive", "time", "started", "paused"],
    );
    assert_eq!(rt.state.screen, Screen::Editor);
    assert!(
        !rt.state.paused,
        "leaving a paused round must clear the pause with it"
    );
    assert!(rt.state.battle.is_none(), "the round must be dropped");
}

/// `R` rebuilds the round from the card; the reference binds only `Enter` there.
#[test]
fn r_rebuilds_the_round_from_the_card() {
    let mut rt = result();
    let before = snap(&rt);
    text(&mut rt, "r");
    only_on(
        "result",
        &before,
        &snap(&rt),
        &[
            "screen", "seed", "started", "alive", "outcome", "ticks", "time", "done",
        ],
    );
    assert_eq!(rt.state.screen, Screen::Battle);
    assert_eq!(rt.state.seed, before.seed + 1);
}

/// `Enter` on the editor builds the battle from the drawing; the reference has no editor screen,
/// so its chain leaves that case empty.
#[test]
fn enter_on_the_editor_builds_the_battle() {
    let mut rt = editor();
    draw_two_squads(&mut rt);
    let before = snap(&rt);
    press(&mut rt, Key::Enter);
    only_on(
        "editor",
        &before,
        &snap(&rt),
        &["screen", "started", "alive", "seed"],
    );
    assert_eq!(rt.state.screen, Screen::Battle);
    assert!(
        rt.state.battle.as_ref().unwrap().started,
        "normal mode is never held"
    );
}

/// The editor's own keys: `T` team mode, `U`/`R` undo and redo, and the Command-key forms.
#[test]
fn the_editors_own_keys_act_once() {
    let mut rt = editor();
    draw_two_squads(&mut rt);
    let before = snap(&rt);
    text(&mut rt, "t");
    rt.frame(DT);
    only_on("editor", &before, &snap(&rt), &["team", "strokes"]);
    assert!(rt.state.editor.team_battle, "T must toggle team mode");

    let mut rt = editor();
    draw_two_squads(&mut rt);
    let before = snap(&rt);
    text(&mut rt, "u");
    only_on("editor", &before, &snap(&rt), &["strokes"]);
    assert_eq!(rt.state.editor.drawing.strokes.len(), 1, "U must undo");
    let undone = snap(&rt);
    text(&mut rt, "r");
    only_on("editor", &undone, &snap(&rt), &["strokes"]);
    assert_eq!(rt.state.editor.drawing.strokes.len(), 2, "R must redo");

    let mut rt = editor();
    draw_two_squads(&mut rt);
    let before = snap(&rt);
    chord(
        &mut rt,
        Key::Command('z'),
        Mods {
            cmd: true,
            ..Mods::default()
        },
    );
    only_on("editor", &before, &snap(&rt), &["strokes"]);
    assert_eq!(rt.state.editor.drawing.strokes.len(), 1, "Cmd-Z must undo");
    let undone = snap(&rt);
    chord(
        &mut rt,
        Key::Command('y'),
        Mods {
            cmd: true,
            ..Mods::default()
        },
    );
    only_on("editor", &undone, &snap(&rt), &["strokes"]);
    assert_eq!(rt.state.editor.drawing.strokes.len(), 2, "Cmd-Y must redo");
}

/// The reference ignores a key held with meta, control or alt, and one it has no line for.
#[test]
fn keys_the_reference_ignores_change_nothing() {
    let chords = [
        ("cmd+Space", Key::Text(" ".into()), cmd()),
        ("alt+M", Key::Text("m".into()), alt()),
        ("ctrl+C", Key::Text("c".into()), ctrl()),
        ("cmd+E", Key::Text("e".into()), cmd()),
        ("ctrl+Period", Key::Text(".".into()), ctrl()),
        ("Z", Key::Text("z".into()), Mods::default()),
        ("Q", Key::Text("q".into()), Mods::default()),
    ];
    for (where_, mut rt) in all_screens() {
        for (name, key, mods) in &chords {
            let before = snap(&rt);
            chord(&mut rt, key.clone(), *mods);
            unchanged_on(&format!("{where_} / {name}"), &before, &snap(&rt));
        }
        // `Escape` is only ours on a live round; on the editor it has nothing to do.
        if rt.state.screen == Screen::Editor {
            let before = snap(&rt);
            press(&mut rt, Key::Escape);
            unchanged_on("editor / Escape", &before, &snap(&rt));
        }
    }
}

/// Tab is the one key Rune's focus traversal also handles, so its modifier guard is pinned on the
/// handler: the chord must be refused before any screen is consulted.
#[test]
fn a_modifier_held_tab_is_refused_by_the_handler() {
    let mut s = AppState::headless();
    let mut tx = Tx::default();
    let before = (s.editor.tab_index, s.editor.selected_brush);
    for (key, mods) in [
        (Key::Tab, cmd()),
        (Key::Text("\t".into()), ctrl()),
        (Key::Text("\t".into()), alt()),
    ] {
        assert!(
            !crate::run::on_key(&mut s, &KeyEvent { key, mods }, &mut tx),
            "a held modifier must refuse the Tab binding"
        );
        assert_eq!(
            (s.editor.tab_index, s.editor.selected_brush),
            before,
            "a chorded Tab must not move the row"
        );
    }
}
