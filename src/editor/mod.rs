//! Drawing editor: white canvas, freehand draw, radius erase, brush size, undo.

use crate::data::BRUSHES;
use crate::types::{Drawing, Screen, Stroke, Vec2};
use crate::ui::theme;
use rune::{Cx, El, canvas, col};

mod brush_pick;
mod canvas;
mod chrome;
mod count;
mod cursor;
mod erase;
mod hint;
mod history;
mod keys;
#[cfg(test)]
#[path = "keys_live_tests.rs"]
mod keys_live_tests;
mod pointer;
pub mod sweep;

pub use count::{drawing_unit_count, drawing_unit_counts};
pub use cursor::BrushCursor;
pub use cursor::cursor_shape;
pub use history::History;
pub use keys::on_key;
pub use pointer::{on_wheel, ring_diameter, wheel_size};

/// Everything the editor screen holds, as fields of the app state.
///
/// Rune dispatches every handler against the window's one state type, so
/// [`EditorState`] is an alias for the app state and these fields are reached
/// from it through `Deref`. A widget may keep naming `EditorState`; the
/// downcast at dispatch time then lands on the app state.
pub struct EditorFields {
    pub drawing: Drawing,
    pub selected_brush: usize,
    pub brush_size: f32,
    pub current_stroke: Option<Stroke>,
    /// The palette chip currently under the pointer, if any, for the hover tooltip.
    pub hovered_chip: Option<u32>,
    /// A drag is erasing right now: the secondary button, or erase mode with any button.
    pub erasing: bool,
    /// Where the palette panel has been dragged to, in window points. `None` means the default
    /// centred spot; session only, never persisted.
    pub palette_pos: Option<(f32, f32)>,
    /// The `E` erser toggle: while on, a primary drag erases instead of drawing, and the brush
    /// ring shows the reference's red dashed state (`1ba73cf.js` `#brush.erasing`).
    pub erase_mode: bool,
    pub screen: Screen,
    pub tab_index: usize,
    /// Last brush chosen in each tab, keyed by tab index (`1ba73cf.js` `lastPicked`).
    /// `None` means the tab has never been opened, so its first chip is used.
    pub last_picked: [Option<usize>; 4],
    /// `Team battle` toggle.
    pub team_battle: bool,
    /// Stroke-level undo/redo. App-side only: the reference has none.
    pub history: History,
    /// The ring drawn at the pointer.
    pub cursor: BrushCursor,
    /// Where the last erase stroke ended, so one drag sweeps the segment between two pointer
    /// events instead of stamping a circle at each end (`c3e6031.pretty.js:9663-9681`).
    pub last_erase: Option<Vec2>,
    /// The `#stats` debug block `Backquote` toggles (`1ba73cf.js` `toggleStats`). It carries the
    /// loop metres the reference reads off its own loop, so it lives on the always-present state.
    pub debug_stats: crate::ui::stats::Stats,
}

/// The editor screen's name for the state its widgets are written against.
///
/// One rune window has one state type (`AppState`); this alias keeps every
/// editor and chrome handler on that type instead of a second one the runtime
/// never passes.
pub type EditorState = crate::app::AppState;

impl Default for EditorFields {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorFields {
    pub fn new() -> Self {
        Self {
            drawing: Drawing::default(),
            selected_brush: 0,
            brush_size: theme::DEFAULT_BRUSH_SIZE,
            current_stroke: None,
            hovered_chip: None,
            erasing: false,
            palette_pos: None,
            erase_mode: false,
            screen: Screen::Editor,
            tab_index: 0,
            last_picked: [None; 4],
            team_battle: false,
            history: History::new(),
            cursor: BrushCursor::hidden(),
            last_erase: None,
            debug_stats: crate::ui::stats::Stats::new(),
        }
    }

    /// Flips erase mode, clearing any in-progress stroke so the toggle never desyncs a drag.
    pub fn toggle_erase_mode(&mut self) {
        self.erase_mode = !self.erase_mode;
        self.erasing = self.erase_mode;
        self.current_stroke = None;
    }

    /// Whether the brush ring draws the erase state: erase mode on, or a right-drag erasing.
    pub fn shows_erase_ring(&self) -> bool {
        self.erase_mode || self.erasing
    }

    /// The ring a held field draws at the pointer: the editor's full-size eraser ring, always in
    /// its dashed red style because the only gesture the field accepts is an erase
    /// (`battle_debug::decorate` admits the secondary button alone).
    pub fn field_ring_shape(&self) -> rune::Shape {
        cursor::cursor_shape(self.cursor, 2.0 * self.brush_size, true, self.brush_rgb())
    }

    /// The selected brush's sRGB colour triple. Callers still pass it to `cursor_shape`, but the
    /// bundle never assigns `--brush-color`, so the painted disc stays black at 7% (2026-12-16).
    pub fn brush_rgb(&self) -> (f32, f32, f32) {
        BRUSHES
            .get(self.selected_brush)
            .map(|b| b.color)
            .unwrap_or(cursor::NEUTRAL_RING)
    }

    /// The tab the selected brush lives on, so selecting a brush elsewhere reveals its row.
    pub fn tab_for_selected(&self) -> usize {
        let id = BRUSHES
            .get(self.selected_brush)
            .map(|b| b.category)
            .unwrap_or(crate::types::BrushCategory::Army);
        crate::ui::palette::CATEGORIES
            .iter()
            .position(|c| *c == id)
            .unwrap_or(0)
    }

    pub fn open_tab(&mut self, tab: usize) {
        let tab = tab % crate::ui::palette::TAB_LABELS.len();
        self.tab_index = tab;
        let fallback = crate::ui::palette::brushes_for_tab(tab)
            .first()
            .map(|b| b.id.0 as usize)
            .unwrap_or(self.selected_brush);
        let brush = self.last_picked[tab].unwrap_or(fallback);
        self.selected_brush = brush;
    }

    pub fn cycle_category(&mut self) {
        let next = (self.tab_index + 1) % crate::ui::palette::TAB_LABELS.len();
        self.open_tab(next);
    }

    /// Remember the brush just picked as the last pick for the open tab.
    pub fn remember_pick(&mut self, brush: usize) {
        self.last_picked[self.tab_index] = Some(brush);
    }

    /// Empties the canvas as one undoable step.
    pub fn clear(&mut self) {
        self.history.clear(&mut self.drawing);
        self.forget_in_flight();
    }

    /// Appends `stroke` to the drawing as a recorded, undoable step. The real path is the
    /// drag commit in [`pointer::on_drag`]; tests use this to build a drawing the same way.
    #[cfg(test)]
    pub fn plan_push(&mut self, stroke: Stroke) {
        self.history.push(&mut self.drawing, stroke);
    }

    /// Reverses the last drawing action; false when there is nothing to undo.
    pub fn undo(&mut self) -> bool {
        let changed = self.history.undo(&mut self.drawing);
        if changed {
            self.forget_in_flight();
        }
        changed
    }

    /// Reapplies the last undone action; false when there is nothing to redo.
    pub fn redo(&mut self) -> bool {
        let changed = self.history.redo(&mut self.drawing);
        if changed {
            self.forget_in_flight();
        }
        changed
    }

    /// Drops the transient gesture state: a half-drawn stroke, and the sweep's last point.
    /// A stale sweep point would make the next erase cut the segment between the pre-undo
    /// anchor and the pointer, a path the pointer never crossed.
    fn forget_in_flight(&mut self) {
        self.current_stroke = None;
        self.last_erase = None;
    }

    /// Units this drawing would spawn, counted the way the sim stamps them.
    pub fn unit_count(&self) -> u32 {
        crate::editor::drawing_unit_count(&self.drawing)
    }

    /// Per-brush unit counts this drawing would spawn, in first-appearance order — not heaviest
    /// first. Corrected 2026-12-16 to match [`crate::editor::count::drawing_unit_counts`] and
    /// PARITY row 97.
    pub fn unit_counts(&self) -> Vec<(u32, u32)> {
        crate::editor::drawing_unit_counts(&self.drawing)
    }

    /// Whether any unit would appear from the current drawing. The reference only shows the
    /// unit-count pill when its predicate holds, so the caller hides it when this is false.
    pub fn has_units(&self) -> bool {
        self.unit_count() > 0
    }
}

/// The editor screen: white canvas under a full-window chrome layer.
pub fn view(s: &EditorState, cx: &mut Cx<EditorState>) -> El {
    let viewport = cx.window_size();
    let w = viewport.0.max(1.0);
    let h = viewport.1.max(1.0);
    let shape = canvas::canvas_shape(&s.drawing.strokes, s.current_stroke.as_ref(), w, h);
    let ring_size = pointer::ring_diameter(s);
    let ring = cursor::cursor_shape(s.cursor, ring_size, s.shows_erase_ring(), s.brush_rgb());

    let mut root = col()
        .key("root")
        .w_full()
        .h_full()
        .child(
            canvas(shape)
                .key("canvas")
                .w_full()
                .h_full()
                .absolute(0.0, 0.0)
                .pointer_buttons([rune::PointerButton::Secondary])
                .cursor(rune::Cursor::Hidden)
                .on_drag(pointer::on_drag)
                .on_pointer_move_local(pointer::on_move)
                .on_hover_change(pointer::on_hover_change)
                .on_wheel(|st: &mut EditorState, ev: rune::WheelEvent, tx| {
                    pointer::on_wheel(st, ev.dy, tx)
                }),
        )
        .child(
            canvas(ring)
                .key("brush-cursor")
                .w_full()
                .h_full()
                .absolute(0.0, 0.0),
        )
        .child(chrome::layer(s, viewport));
    if s.paused {
        root = root.child(crate::battle::chrome::paused_pill(false, viewport));
    }
    root
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "pointer_live_tests.rs"]
mod pointer_live_tests;

#[cfg(test)]
#[path = "undo_redo_tests.rs"]
mod undo_redo_tests;

#[cfg(test)]
#[path = "tab_memory_tests.rs"]
mod tab_memory_tests;

#[cfg(test)]
#[path = "editor_counts_tests.rs"]
mod editor_counts_tests;

#[cfg(test)]
#[path = "terrain_preview_tests.rs"]
mod terrain_preview_tests;
