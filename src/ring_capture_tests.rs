//! Proof that the cursor ring scenes position the cursor and select the tool they claim, and
//! that `cursor-wall`'s smaller ring is the wall factor alone, not a second scale.

use crate::app::AppState;
use crate::demo::{SnapState, scene_cursor, scene_cursor_max, scene_cursor_wall, snap_state};
use crate::editor::{BrushCursor, EditorState};
use crate::types::Screen;
use crate::ui::palette;
use crate::ui::theme;
use crate::{H, W};
use rune::{ElementInfo, Env, Runtime};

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

fn elements_of(state: AppState) -> Vec<ElementInfo> {
    let mut rt = Runtime::new(state, crate::app::view, (W, H), Env::default());
    rt.frame(0.0);
    rt.elements()
}

/// A chip element, not its own interior art.
fn is_chip(e: &ElementInfo) -> bool {
    let key = e.key.as_deref().unwrap_or("");
    key.starts_with("chip-") && key != "chip-art" && key != "chip-silhouette"
}

/// The keys of the chips the palette paints as selected: the selected border colour.
fn selected_chip_keys(els: &[ElementInfo]) -> Vec<String> {
    let want = Some(theme::palette().chip_selected_border);
    els.iter()
        .filter(|e| is_chip(e) && e.border_color == want)
        .filter_map(|e| e.key.clone())
        .collect()
}

/// The ring's painted span across x, off the stroke points the view builds
/// (`editor::view`): cardinal points land on the extremes, so it is the diameter.
fn painted_ring_span(state: &EditorState) -> f32 {
    let shape = crate::editor::cursor_shape(
        state.cursor,
        crate::editor::ring_diameter(state),
        state.shows_erase_ring(),
        state.brush_rgb(),
    );
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for op in &shape.ops {
        if let rune::shape::Op::Stroke { points, .. } = op {
            for p in points {
                lo = lo.min(p[0]);
                hi = hi.max(p[0]);
            }
        }
    }
    assert!(hi > lo, "the ring drew no stroke points");
    hi - lo
}

/// The diagnosis, kept as a test rather than an assumption: brush 22 selected while
/// the Army tab is up renders eight Army chips and none of them selected, so the
/// smaller wall ring has no visible cause. The app is right; the scene was not.
#[test]
fn a_wall_selection_on_the_army_tab_shows_no_selected_chip() {
    let mut s = AppState::headless();
    s.editor.brush_size = theme::MAX_BRUSH_SIZE;
    s.editor.selected_brush = 22;
    s.editor.cursor = BrushCursor::at(true, 640.0, 360.0);
    // Precondition: the pre-fix scene's tab, and brush 22 is not one of its chips.
    let tab = s.editor.tab_index;
    assert_eq!(tab, 0, "the scene no longer leaves the Army tab up");
    let army = palette::brushes_for_tab(tab);
    assert!(
        !army.iter().any(|b| b.id.0 == 22),
        "brush 22 is an Army chip, so the diagnosis does not hold"
    );
    let els = elements_of(s);
    let chips: Vec<&str> = els
        .iter()
        .filter(|e| is_chip(e))
        .filter_map(|e| e.key.as_deref())
        .collect();
    assert!(
        chips.iter().all(|k| *k != "chip-22"),
        "the Army row drew brush 22: {chips:?}"
    );
    let selected = selected_chip_keys(&els);
    assert!(
        selected.is_empty(),
        "an Army chip already reads selected: {selected:?}"
    );
}

/// The fix's proof: the `cursor-wall` scene opens the Terrain tab, so the view
/// builds that row and brush 22's own chip carries the selected ring.
#[test]
fn the_cursor_wall_scene_shows_the_wall_chip_selected_on_the_terrain_tab() {
    let s = snap_state(SnapState::CursorWall);
    let tab = s.editor.tab_index;
    assert_eq!(s.editor.selected_brush, 22, "the wall is not selected");
    assert_eq!(
        palette::brushes_for_tab(tab).first().map(|b| b.id.0),
        Some(22),
        "tab {tab} is not the Terrain row, so the wall chip is not on screen"
    );
    let els = elements_of(s);
    let chips: Vec<&str> = els
        .iter()
        .filter(|e| is_chip(e))
        .filter_map(|e| e.key.as_deref())
        .collect();
    assert!(
        chips.contains(&"chip-22"),
        "the visible row drew no wall chip: {chips:?}"
    );
    let selected = selected_chip_keys(&els);
    assert_eq!(
        selected,
        vec!["chip-22".to_string()],
        "exactly the wall chip must paint the selected ring"
    );
}

/// The ring relation: same stored size and pointer, only the tool differs, so the
/// painted span is `WALL_BRUSH_FACTOR` of the max ring and equals the scene's own
/// reported diameter. Any second scale in the wall scene would break both.
#[test]
fn the_cursor_wall_ring_is_the_wall_factor_of_the_max_ring() {
    let max = snap_state(SnapState::CursorMax);
    let wall = snap_state(SnapState::CursorWall);
    assert_eq!(wall.editor.brush_size, max.editor.brush_size);
    assert_eq!(wall.editor.cursor, max.editor.cursor);
    assert!(!max.editor.shows_erase_ring() && !wall.editor.shows_erase_ring());
    let max_span = painted_ring_span(&max);
    let wall_span = painted_ring_span(&wall);
    let max_want = 2.0 * theme::MAX_BRUSH_SIZE;
    let wall_want = max_want * theme::WALL_BRUSH_FACTOR;
    assert!(
        (max_span - max_want).abs() <= 1e-3,
        "max ring spans {max_span}, want {max_want}"
    );
    assert!(
        (wall_span - wall_want).abs() <= 1e-3,
        "wall ring spans {wall_span}, want {wall_want}"
    );
    assert!(
        (wall_span - crate::editor::ring_diameter(&wall)).abs() <= 1e-3,
        "the view draws {} but the scene reports {}",
        wall_span,
        crate::editor::ring_diameter(&wall)
    );
    let ratio = wall_span / max_span;
    assert!(
        (ratio - theme::WALL_BRUSH_FACTOR).abs() <= 1e-4,
        "wall/max ratio {ratio} is not {}",
        theme::WALL_BRUSH_FACTOR
    );
}
