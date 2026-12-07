//! Drawing editor: white canvas, freehand draw, erase, brush size, undo, saved drawings.

use crate::data::BRUSHES;
use crate::types::{Drawing, Screen, Stroke};
use crate::ui::theme;
use rune::{Cx, El, canvas, col};

mod canvas;
mod chrome;
mod count;
mod cursor;
mod history;
mod keys;
mod library;
mod library_view;
mod pointer;

pub use count::drawing_unit_count;
pub use cursor::BrushCursor;
pub use history::History;
pub use keys::on_key;
pub use library::Library;

/// Everything the editor screen holds.
pub struct EditorState {
    pub drawing: Drawing,
    pub selected_brush: usize,
    pub brush_size: f32,
    pub current_stroke: Option<Stroke>,
    pub erasing: bool,
    pub screen: Screen,
    pub tab_index: usize,
    /// `Team battle` toggle.
    pub team_battle: bool,
    /// Stroke-level undo/redo. App-side only: the reference has none.
    pub history: History,
    /// Saved drawings on disk and the picker's state.
    pub library: Library,
    /// The ring drawn at the pointer.
    pub cursor: BrushCursor,
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorState {
    pub fn new() -> Self {
        Self {
            drawing: Drawing::default(),
            selected_brush: 0,
            brush_size: theme::DEFAULT_BRUSH_SIZE,
            current_stroke: None,
            erasing: false,
            screen: Screen::Editor,
            tab_index: 0,
            team_battle: false,
            history: History::new(),
            library: Library::new(),
            cursor: BrushCursor::hidden(),
        }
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

    /// Jump the panel to the tab holding the selected brush.
    pub fn show_selected_brush(&mut self) {
        self.tab_index = self.tab_for_selected();
    }

    pub fn cycle_category(&mut self) {
        self.tab_index = (self.tab_index + 1) % crate::ui::palette::TAB_LABELS.len();
    }

    /// Selects the next brush on the active tab, wrapping to the first.
    pub fn cycle_brush(&mut self) {
        let brushes = crate::ui::palette::brushes_for_tab(self.tab_index);
        if brushes.is_empty() {
            return;
        }
        let next = brushes
            .iter()
            .position(|b| b.id.0 as usize == self.selected_brush)
            .map(|i| (i + 1) % brushes.len())
            .unwrap_or(0);
        self.selected_brush = brushes[next].id.0 as usize;
    }

    /// Empties the canvas as one undoable step.
    pub fn clear(&mut self) {
        self.history.clear(&mut self.drawing);
        self.current_stroke = None;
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
            self.current_stroke = None;
        }
        changed
    }

    /// Reapplies the last undone action; false when there is nothing to redo.
    pub fn redo(&mut self) -> bool {
        let changed = self.history.redo(&mut self.drawing);
        if changed {
            self.current_stroke = None;
        }
        changed
    }

    /// Saves the drawing into a new slot, or over the selected one when `overwrite` is set.
    pub fn save(&mut self, overwrite: bool) -> Option<String> {
        self.library.save(&self.drawing, overwrite)
    }

    /// Shows or hides the saved-drawings panel, reading the disk once on open.
    pub fn toggle_library(&mut self) {
        self.library.open = !self.library.open;
        if self.library.open {
            self.library.refresh();
            if self.library.sel.is_none() && !self.library.names.is_empty() {
                self.library.sel = Some(0);
            }
        }
    }

    /// Loads the selected slot, replacing the drawing and resetting history.
    pub fn load_selected(&mut self) -> bool {
        let Some(name) = self.library.selected_name().map(str::to_string) else {
            return false;
        };
        if !self.library.load(&mut self.drawing, &name) {
            return false;
        }
        self.history.reset();
        true
    }

    /// Deletes the selected slot from disk.
    pub fn delete_selected(&mut self) {
        if let Some(name) = self.library.selected_name().map(str::to_string) {
            self.library.delete(&name);
            if self.library.names.is_empty() {
                self.library.open = false;
            }
        }
    }

    /// Units this drawing would spawn, counted the way the sim stamps them.
    pub fn unit_count(&self) -> u32 {
        crate::editor::drawing_unit_count(&self.drawing)
    }

    /// Whether any unit would appear from the current drawing. The reference only shows the
    /// unit-count pill when its predicate holds, so the caller hides it when this is false.
    pub fn has_units(&self) -> bool {
        self.unit_count() > 0
    }

    pub fn brush_name(&self) -> &'static str {
        BRUSHES
            .get(self.selected_brush)
            .map(|b| b.name)
            .unwrap_or("?")
    }
}

/// The editor screen: white canvas under a full-window chrome layer.
pub fn view(s: &EditorState, cx: &mut Cx<EditorState>) -> El {
    let viewport = cx.window_size();
    let w = viewport.0.max(1.0);
    let h = viewport.1.max(1.0);
    let shape = canvas::canvas_shape(&s.drawing.strokes, s.current_stroke.as_ref(), w, h);
    let ring = cursor::cursor_shape(s.cursor, s.brush_size, s.erasing);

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
    if let Some(panel) = library_view::panel(viewport, s) {
        root = root.child(panel);
    }
    root
}

#[cfg(test)]
mod tests;
