//! Picking a brush: the palette's slot keys and the tab the selection lives on.
//!
//! The reference's toolbar keeps the open category in `tab` and selects a chip by its index
//! *within that row*: `selectSlot(slot)` reads `members(this.tab)[slot]` and hands the tool to
//! `selectIndex` (`1ba73cf.js`), so `Digit 1` is the first chip of the row on screen, never a
//! brush's catalogue number. `selectSlot` ignores a slot the row does not have.

use super::EditorState;
use crate::data::BRUSHES;

impl EditorState {
    /// Jump the panel to the tab holding the selected brush.
    pub fn show_selected_brush(&mut self) {
        self.tab_index = self.tab_for_selected();
        let b = self.selected_brush;
        self.remember_pick(b);
    }

    /// Selects the `slot`th chip of the open tab, 0-based; out of range selects nothing.
    pub fn select_slot(&mut self, slot: usize) {
        if let Some(b) = crate::ui::palette::brushes_for_tab(self.tab_index).get(slot) {
            self.selected_brush = b.id.0 as usize;
            let s = self.selected_brush;
            self.remember_pick(s);
        }
    }

    pub fn brush_name(&self) -> &'static str {
        BRUSHES
            .get(self.selected_brush)
            .map(|b| b.name)
            .unwrap_or("?")
    }
}
