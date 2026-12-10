//! Proof that the cursor ring scenes really position the cursor and select the
//! tool they claim, so a capture cannot pass by showing an empty canvas.

use crate::demo::{SnapState, scene_cursor, scene_cursor_max, scene_cursor_wall, snap_state};
use crate::types::Screen;
use crate::ui::theme;

#[test]
fn cursor_scene_sets_cursor_and_default_tool() {
    let mut s = crate::app::AppState::headless();
    scene_cursor(&mut s);
    assert_eq!(s.screen, Screen::Editor);
    assert!(s.editor.cursor.visible, "cursor not visible");
    assert_eq!((s.editor.cursor.x, s.editor.cursor.y), (640.0, 360.0));
    assert_eq!(s.editor.brush_size, theme::DEFAULT_BRUSH_SIZE);
    // default brush is not the wall tool
    assert_ne!(s.editor.selected_brush as u32, 22);
}

#[test]
fn cursor_max_scene_sets_max_size() {
    let mut s = crate::app::AppState::headless();
    scene_cursor_max(&mut s);
    assert!(s.editor.cursor.visible);
    assert_eq!((s.editor.cursor.x, s.editor.cursor.y), (640.0, 360.0));
    assert_eq!(s.editor.brush_size, theme::MAX_BRUSH_SIZE);
    assert_ne!(s.editor.selected_brush as u32, 22);
}

#[test]
fn cursor_wall_scene_sets_wall_at_max() {
    let mut s = crate::app::AppState::headless();
    scene_cursor_wall(&mut s);
    assert!(s.editor.cursor.visible);
    assert_eq!((s.editor.cursor.x, s.editor.cursor.y), (640.0, 360.0));
    assert_eq!(s.editor.brush_size, theme::MAX_BRUSH_SIZE);
    assert_eq!(s.editor.selected_brush as u32, 22);
}

#[test]
fn snap_state_round_trips_cursor_variants() {
    for (name, expected) in [
        ("cursor", SnapState::Cursor),
        ("cursor-max", SnapState::CursorMax),
        ("cursor-wall", SnapState::CursorWall),
    ] {
        assert_eq!(SnapState::from_str(name), Some(expected), "{name}");
        let s = snap_state(expected);
        assert!(s.editor.cursor.visible, "{name} cursor hidden");
    }
}
