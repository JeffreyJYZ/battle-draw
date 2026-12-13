//! The editor's chrome layer: top bar, hint line, palette, bottom pills. No debug text.

use super::EditorState;
use crate::battle::hud;
use crate::ui::theme as t;
use crate::ui::{layout, palette, pills, topbar};
use rune::{Color, El, el, text};

/// Everything drawn over the canvas, in paint order.
///
/// The top bar sits first, then the hint line under it. The unit-count pill is conditional: a
/// click with no stroke under the brush radius spawns no units, and the reference shows no pill
/// in that state.
pub fn layer(s: &EditorState, viewport: (f32, f32)) -> El {
    let mut root = rune::el()
        .key("chrome")
        .w_full()
        .h_full()
        .child(topbar::bar(
            viewport,
            s.muted,
            s.erase_mode,
            s.audio_error.as_deref(),
        ));
    // While paused the PAUSED pill owns the strip under the top bar (`#paused` at 52 pt in
    // the reference, over `#hint` at 46 pt, which the reference hides unless it carries an
    // error): the hint yields instead of reading through the pill.
    if !s.paused {
        root = root.child(super::hint::hint_bar(viewport));
    }
    let panel = placed_panel_rect(viewport, s.palette_pos);
    root = root.child(palette::panel(
        viewport,
        s.tab_index,
        s.selected_brush as u32,
        s.hovered_chip,
        s.history.can_undo(),
        s.history.can_redo(),
        s.palette_pos,
    ));
    if s.has_units() {
        root = root.child(hud::counts_panel_with(s.unit_counts().as_slice(), viewport));
        // A drawn army needs a visible way to begin: the reference only offers Enter on this
        // screen, which a player cannot discover, so we keep a red Start pill whenever there is
        // something to fight. Deliberate divergence; see docs/reports/2026-12-13-start-button-gate.md.
        root = root.child(start_button(viewport, panel));
    }
    root.child(pills::team_toggle(
        viewport,
        s.team_battle,
        s.brush_size,
        super::pointer::ring_diameter(s),
    ))
}

/// Clearance between the Start pill and the palette panel it belongs to, shadow included.
pub const START_PANEL_GAP: f32 = 16.0;

/// The panel rect the palette paints, at its dragged position clamped inside the window.
fn placed_panel_rect(viewport: (f32, f32), pos: Option<(f32, f32)>) -> layout::Rect {
    match pos {
        Some(p) => layout::panel_rect_at(layout::clamp_panel_pos(viewport, p)),
        None => layout::panel_rect(viewport),
    }
}

/// Start's rect against the placed palette: centred on the panel, one gap above its top
/// edge. When that spot would sit in the hint strip at the top of the window, the pill
/// flips one gap below the panel instead of overlapping the panel or the top bar, and the
/// result is clamped inside the viewport either way.
pub fn start_rect(viewport: (f32, f32), panel: layout::Rect) -> layout::Rect {
    use crate::battle::chrome::{START_H, START_W};
    let x = (panel[0] + panel[2] * 0.5 - START_W * 0.5).clamp(0.0, (viewport.0 - START_W).max(0.0));
    let above = panel[1] - START_PANEL_GAP - START_H;
    let y = if above >= t::HINT_Y + t::HINT_H {
        above
    } else {
        panel[1] + panel[3] + START_PANEL_GAP
    };
    let y = y.clamp(0.0, (viewport.1 - START_H).max(0.0));
    [x, y, START_W, START_H]
}

/// The editor's red Start control: the same big red pill as the battle's held round, but it
/// begins a battle from the current drawing (`AppState::start_battle`) instead of releasing a
/// held one. It anchors to the placed palette, so dragging the panel carries it along.
pub fn start_button(viewport: (f32, f32), panel: layout::Rect) -> El {
    let ink = rune::color::hex("#1d1a22").unwrap_or(Color::BLACK);
    let fill = rune::color::hex("#f74444").unwrap_or(Color::WHITE);
    let r = start_rect(viewport, panel);
    el().key("start")
        .role("button")
        .label("Start (Enter)")
        .size(r[2], r[3])
        .absolute(r[0], r[1])
        .center()
        .radius(crate::battle::chrome::START_H * 0.5)
        .fill(fill)
        .border(2.5, ink)
        .shadow(3.5, 0.0, ink)
        .cursor(rune::Cursor::Pointer)
        .on_press(|s: &mut crate::app::AppState| s.start_battle())
        .child(
            text("START")
                .key("start-text")
                .font(t::title(24.0).tracking(0.7))
                .color(Color::WHITE)
                .text_shadow(0.0, 1.7, 0.0, ink),
        )
}

#[cfg(test)]
#[path = "chrome_collisions_tests.rs"]
mod collisions_tests;
#[cfg(test)]
#[path = "chrome_tests.rs"]
mod tests;
