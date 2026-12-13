//! Palette history pair: the undo/redo buttons at the right end of the tab row.

use crate::editor::EditorState;
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, LineCap, Shape, canvas, el};

/// The undo/redo buttons' rects, `[undo, redo]` in window points: at the right end of the
/// tab row, inside the panel padding, on the tab row's centre line. The centred tab row ends
/// well before them, so they never overlap a tab or a chip, and the panel rect is unchanged.
pub fn history_rects(panel_rect: layout::Rect) -> [layout::Rect; 2] {
    let size = t::HISTORY_BTN_SIZE;
    let y = panel_rect[1] + t::PANEL_PAD_Y + (t::TAB_H - size) * 0.5;
    let redo_x = panel_rect[0] + panel_rect[2] - t::PANEL_PAD_X - size;
    let undo_x = redo_x - t::HISTORY_BTN_GAP - size;
    [[undo_x, y, size, size], [redo_x, y, size, size]]
}

/// The ink a history button's arrow is drawn in: full for a live one, the muted grey for a
/// disabled one, the same cue the top strip uses so a dead button reads as dead.
pub fn history_ink(enabled: bool) -> Color {
    let p = t::palette();
    if enabled { p.icon } else { p.ink_muted }
}

/// How much of the live ring a disabled history button keeps: half-strength over the white
/// panel, mirroring the top strip's disabled ring (`topbar::button_ring`) so the two strips
/// share one disabled language instead of the palette inventing a second one.
const DISABLED_RING_ALPHA: f32 = 0.5;

/// The ring a history button is drawn in: the hairline at full strength for a live one,
/// half-strength for a disabled one, ring and glyph fading together as the top strip's inert
/// controls do. A disabled history button keeps neither the live ring nor the live ink.
pub fn history_ring(enabled: bool) -> Color {
    let p = t::palette();
    if enabled {
        p.hairline
    } else {
        p.hairline.alpha(DISABLED_RING_ALPHA)
    }
}

/// The fill a history button is drawn in: the selected-chip pale blue for a live one, the
/// stepper buttons' enabled cue, and plain white for a disabled one, so a live button reads
/// live from its disc alone before the arrow is even resolved. There is no hover or pressed
/// paint state anywhere in the app, so the pair has exactly these two looks.
pub fn history_fill(enabled: bool) -> Color {
    let p = t::palette();
    if enabled {
        p.chip_selected
    } else {
        Color::WHITE
    }
}

const UNDO_HEAD: &str = "M6.6 3.6 L3.0 7.2 L6.6 10.8";
const UNDO_SHAFT: &str = "M3.6 7.2 H9.2 C11.6 7.2 13.2 9.0 13.2 11.6";
const REDO_HEAD: &str = "M9.4 3.6 L13.0 7.2 L9.4 10.8";
const REDO_SHAFT: &str = "M12.4 7.2 H6.8 C4.4 7.2 2.8 9.0 2.8 11.6";

/// One curved-arrow glyph in the history icon box: undo points left, redo is its mirror.
pub fn history_shape(redo: bool, ink: Color) -> Shape {
    let sh = Shape::new().view_box(t::HISTORY_ICON_SIZE, t::HISTORY_ICON_SIZE);
    let (head, shaft) = if redo {
        (REDO_HEAD, REDO_SHAFT)
    } else {
        (UNDO_HEAD, UNDO_SHAFT)
    };
    sh.stroke_svg(head, 1.6, LineCap::Round, ink)
        .stroke_svg(shaft, 1.6, LineCap::Round, ink)
}

/// One history button inside the panel header. A live one presses through to the same
/// `EditorState::undo`/`redo` the keys call; a disabled one takes no press, the top strip's
/// inert treatment. Either way it owns an empty drag, like a chip, so a press that starts
/// here selects history instead of moving the panel. The keys are `history-*`, not
/// `icon-*`: the `icon-` prefix is the top strip's, and its tests count that prefix.
pub(super) fn history_button(panel_rect: layout::Rect, redo: bool, enabled: bool) -> El {
    let rects = history_rects(panel_rect);
    let r = if redo { rects[1] } else { rects[0] };
    let (key, label) = if redo {
        ("history-redo", "Redo (R)")
    } else {
        ("history-undo", "Undo (U)")
    };
    let mut b = el()
        .key(key)
        .role("button")
        .label(label)
        .size(r[2], r[3])
        .absolute(r[0] - panel_rect[0], r[1] - panel_rect[1])
        .center()
        .radius(t::HISTORY_BTN_SIZE * 0.5)
        .fill(history_fill(enabled))
        .border(1.0, history_ring(enabled))
        .cursor(if enabled {
            Cursor::Pointer
        } else {
            Cursor::Default
        })
        .on_drag(|_: &mut EditorState, _d: &mut rune::Drag, _tx: &mut rune::Tx| {})
        .child(
            canvas(history_shape(redo, history_ink(enabled)))
                .key(format!("{key}-glyph"))
                .size(t::HISTORY_ICON_SIZE, t::HISTORY_ICON_SIZE),
        );
    if enabled {
        b = if redo {
            b.on_press(|s: &mut EditorState| {
                s.redo();
            })
        } else {
            b.on_press(|s: &mut EditorState| {
                s.undo();
            })
        };
    }
    b
}
