//! Undo/redo end to end: long gestures, mixed actions, screen transitions, and how the
//! team toggle, clear and brush picks interact with the history.

use super::pointer;
use super::*;

fn editor() -> EditorState {
    // Headless keeps the pref in memory: nothing here reads or writes the real settings file.
    crate::prefs::reset_opened_default_path();
    let e = EditorState::headless();
    assert!(
        !crate::prefs::opened_default_path(),
        "the real prefs file was opened"
    );
    e
}

fn stroke(brush: u32, x: f32) -> Stroke {
    Stroke {
        points: vec![
            Vec2 { x, y: 100.0 },
            Vec2 {
                x: x + 40.0,
                y: 100.0,
            },
        ],
        width: 12.0,
        brush,
    }
}

/// Exact snapshot equality: undo must restore the very same values, not merely as many
/// strokes of the same kind.
fn same(a: &[Stroke], b: &[Stroke]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.brush == y.brush
                && x.width == y.width
                && x.points.len() == y.points.len()
                && x.points.iter().zip(&y.points).all(|(p, q)| p == q)
        })
}

fn snapshot(e: &EditorState) -> Vec<Stroke> {
    e.drawing.strokes.clone()
}

fn assert_drawing(e: &EditorState, want: &[Stroke], what: &str) {
    assert!(
        same(&e.drawing.strokes, want),
        "{what}: drawing is {:?}, want {want:?}",
        e.drawing.strokes
    );
    let counted = drawing_unit_count(&Drawing {
        strokes: want.to_vec(),
    });
    assert_eq!(
        e.unit_count(),
        counted,
        "{what}: the unit count disagrees with the drawing"
    );
}

fn press(e: &mut EditorState, text: &str) -> bool {
    let ev = rune::KeyEvent {
        key: rune::Key::Text(text.to_string()),
        mods: rune::Mods::default(),
    };
    let mut tx = rune::Tx::default();
    on_key(e, &ev, &mut tx)
}

/// Digits and C belong to `run_keys::chain`, not the direct handler, since the 2026-12-16
/// dead-arm removal. Drive the same router the player's key goes through.
fn press_live(e: &mut EditorState, text: &str) -> bool {
    let ev = rune::KeyEvent {
        key: rune::Key::Text(text.to_string()),
        mods: rune::Mods::default(),
    };
    let mut tx = rune::Tx::default();
    crate::run::on_key(e, &ev, &mut tx)
}

#[test]
fn many_strokes_undo_and_redo_step_through_every_snapshot() {
    let mut e = editor();
    // Editor state that undo must never touch.
    e.selected_brush = 3;
    e.brush_size = 17.0;
    e.tab_index = 1;

    let mut snaps = vec![snapshot(&e)];
    for i in 0..24u32 {
        e.plan_push(stroke(i % 5, i as f32 * 10.0));
        snaps.push(snapshot(&e));
    }

    for i in (0..24).rev() {
        assert!(e.undo(), "undo to snapshot {i}");
        assert_drawing(&e, &snaps[i], &format!("after undo to {i}"));
    }
    assert!(!e.undo(), "undo past the first stroke must be a no-op");
    assert_drawing(&e, &snaps[0], "after the extra undo");

    for (i, snap) in snaps.iter().enumerate().take(25).skip(1) {
        assert!(e.redo(), "redo to snapshot {i}");
        assert_drawing(&e, snap, &format!("after redo to {i}"));
    }
    assert!(!e.redo(), "redo past the newest stroke must be a no-op");
    assert_eq!(
        (e.selected_brush, e.brush_size, e.tab_index),
        (3, 17.0, 1),
        "undo/redo changed the brush selection"
    );
}

#[test]
fn a_new_stroke_after_undo_drops_the_redo_branch() {
    let mut e = editor();
    let a = stroke(0, 100.0);
    let b = stroke(1, 300.0);
    let c = stroke(2, 500.0);
    e.plan_push(a.clone());
    e.plan_push(b);
    assert!(e.undo());
    assert_drawing(&e, std::slice::from_ref(&a), "after undoing b");

    e.plan_push(c.clone());
    assert!(!e.redo(), "the stale redo must be dropped, not applied");
    assert_drawing(&e, &[a.clone(), c], "after the new stroke");

    assert!(e.undo());
    assert_drawing(&e, &[a], "undo returns to the state before the new stroke");
}

#[test]
fn a_mixed_draw_erase_clear_sequence_rewinds_and_replays_exactly() {
    let mut e = editor();
    e.brush_size = 12.0;
    e.plan_push(stroke(0, 100.0));
    e.plan_push(stroke(2, 300.0));
    let after_draw = snapshot(&e);

    pointer::erase_near(&mut e, 120.0, 100.0);
    let after_erase = snapshot(&e);
    assert_ne!(
        after_draw.len(),
        after_erase.len(),
        "the erase did not change the drawing"
    );

    e.clear();
    let after_clear = snapshot(&e);
    assert!(after_clear.is_empty());

    assert!(e.undo());
    assert_drawing(&e, &after_erase, "undo of the clear");
    assert!(e.undo());
    assert_drawing(&e, &after_draw, "undo of the erase");
    assert!(e.undo());
    assert_eq!(e.drawing.strokes.len(), 1, "undo of the second stroke");

    assert!(e.redo());
    assert_drawing(&e, &after_draw, "redo of the second stroke");
    assert!(e.redo());
    assert_drawing(&e, &after_erase, "redo of the erase");
    assert!(e.redo());
    assert_drawing(&e, &after_clear, "redo of the clear");
}

#[test]
fn the_team_toggle_is_not_an_undo_step() {
    let mut e = editor();
    let a = stroke(0, 100.0);
    let b = stroke(0, 900.0);
    e.plan_push(a.clone());
    e.plan_push(b.clone());

    assert!(press(&mut e, "t"));
    e.sync_team_mode();
    assert!(e.team_battle);
    assert_drawing(
        &e,
        &[a.clone(), b.clone()],
        "entering team mode keeps the drawing",
    );

    // The toggle records nothing, so undo steps back through the drawing's own history,
    // not through the switch.
    assert!(e.undo());
    assert_drawing(
        &e,
        std::slice::from_ref(&a),
        "undo after the toggle steps back one stroke, not the toggle",
    );
    assert!(e.team_battle, "undo does not switch team mode back off");

    assert!(e.redo());
    assert_drawing(&e, &[a.clone(), b.clone()], "redo restores the stroke");

    // Leaving team mode keeps the drawing too.
    assert!(press(&mut e, "t"));
    e.sync_team_mode();
    assert!(!e.team_battle);
    assert_drawing(&e, &[a, b], "leaving team mode kept the drawing");
}

#[test]
fn clear_and_brush_picks_keep_the_history_honest() {
    let mut e = editor();
    e.plan_push(stroke(0, 100.0));

    let row = crate::ui::palette::brushes_for_tab(e.tab_index);
    assert!(row.len() > 1, "the first tab needs a second chip");
    assert!(press_live(&mut e, "2"));
    let picked = e.selected_brush;
    assert_eq!(picked, row[1].id.0 as usize);

    e.plan_push(stroke(picked as u32, 300.0));
    assert!(press_live(&mut e, "c"));
    assert!(e.drawing.strokes.is_empty());

    assert!(e.undo());
    assert_eq!(e.drawing.strokes.len(), 2, "one undo restores the clear");
    assert_eq!(e.selected_brush, picked, "undo reverted the brush pick");

    assert!(e.undo());
    assert_eq!(e.drawing.strokes.len(), 1);
    assert_eq!(e.selected_brush, picked, "undo reverted the brush pick");
}

#[test]
fn undo_across_a_screen_transition_leaves_the_battle_and_the_drawing_alone() {
    let mut e = editor();
    let a = stroke(0, 200.0);
    let b = stroke(0, 900.0);
    e.plan_push(a.clone());
    e.plan_push(b.clone());

    e.start_battle();
    assert_eq!(e.screen, Screen::Battle);
    let battle = e.battle.as_ref().expect("battle built");
    let units = battle.world.units.len();
    let alive = battle.world.units.iter().filter(|u| u.alive).count();
    let pose: Vec<(f32, f32)> = battle
        .world
        .units
        .iter()
        .map(|u| (u.pos.x, u.pos.y))
        .collect();
    assert!(units > 0, "the battle has no units to protect");

    // Undo while the battle is live: it edits the editor drawing, never the fight.
    assert!(e.undo());
    assert_drawing(&e, std::slice::from_ref(&a), "undo during the battle");
    let battle = e.battle.as_ref().expect("battle still there");
    assert_eq!(battle.world.units.len(), units, "the battle lost a unit");
    assert_eq!(battle.world.units.iter().filter(|u| u.alive).count(), alive);
    let still: Vec<(f32, f32)> = battle
        .world
        .units
        .iter()
        .map(|u| (u.pos.x, u.pos.y))
        .collect();
    assert_eq!(still, pose, "an editor undo moved the live battle");

    e.back_to_editor();
    assert!(e.battle.is_none());
    assert_drawing(
        &e,
        std::slice::from_ref(&a),
        "the drawing after coming back",
    );
    assert!(e.redo());
    assert_drawing(&e, &[a, b], "redo after coming back");
}

#[test]
fn undo_forgets_the_in_flight_erase_segment() {
    let mut e = editor();
    e.brush_size = 20.0;
    e.plan_push(Stroke {
        points: vec![Vec2 { x: 100.0, y: 100.0 }, Vec2 { x: 500.0, y: 100.0 }],
        width: 12.0,
        brush: 0,
    });

    pointer::erase_near(&mut e, 200.0, 100.0);
    assert!(e.last_erase.is_some(), "the sweep anchor was not set");
    assert!(e.undo());
    assert_eq!(
        e.last_erase, None,
        "undo left the sweep anchor from before the rewind"
    );

    // The next erase starts at the pointer. A stale anchor at 200 would sweep the whole
    // segment 200..400 and cut three pieces out of the restored line; a fresh one cuts
    // only around 400 and leaves two.
    pointer::erase_near(&mut e, 400.0, 100.0);
    assert_eq!(
        e.drawing.strokes.len(),
        2,
        "the erase after undo swept a segment the pointer never crossed"
    );
}
