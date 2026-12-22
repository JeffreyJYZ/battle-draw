//! The brush-size stepper: minus and plus buttons, a dot, and the readout.
//! The readout is the painted diameter: twice the effective radius the sim
//! stamps with, wall factor included, which is the ring's diameter.

use crate::editor::EditorState;
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, el, row, text};

/// Stepper width: buttons, dot slot and readout inside 104 pt, clearing the panel at 1024 pt.
pub const BRUSH_STEP_W: f32 = 104.0;
pub const BRUSH_STEP_DY: f32 = 100.0;
pub(super) const STEP_GAP: f32 = 8.0;
const STEP_BTN: f32 = 20.0;
const DOT_MAX: f32 = 20.0;
const DOT_MIN: f32 = 4.0;

/// The stepper's rect: the toggle's own height, its right edge one gap left of the toggle.
pub fn brush_stepper_rect(viewport: (f32, f32)) -> layout::Rect {
    let tg = layout::toggle_rect(viewport);
    [
        tg[0] - STEP_GAP - BRUSH_STEP_W,
        tg[1],
        BRUSH_STEP_W,
        t::TOGGLE_H,
    ]
}

/// Dot diameter for a painted diameter: linear in the diameter, clamped to the slot.
///
/// The value the stepper reads is the painted diameter (twice the effective
/// radius the sim stamps with), so the dot maps that diameter linearly from
/// DOT_MIN at the smallest painted diameter to DOT_MAX at the largest. Equal
/// diameter steps move the dot by equal amounts, as they move the ring.
pub fn dot_diameter(painted_diameter: f32) -> f32 {
    let lo = 2.0 * t::MIN_BRUSH_SIZE;
    let hi = 2.0 * t::MAX_BRUSH_SIZE;
    let u = ((painted_diameter - lo) / (hi - lo)).clamp(0.0, 1.0);
    DOT_MIN + (DOT_MAX - DOT_MIN) * u
}

pub fn step_size(size: f32, grow: bool) -> f32 {
    crate::editor::wheel_size(size, if grow { -BRUSH_STEP_DY } else { BRUSH_STEP_DY })
}

/// The stepper readout. `size` is the stored brush radius the wheel steps and
/// the buttons clamp against; `painted_diameter` is what the next stroke
/// paints across (the ring's diameter, wall factor included), and it is what
/// the label and the dot say.
pub(super) fn stepper_at(x: f32, y: f32, size: f32, painted_diameter: f32) -> El {
    let p = t::palette();
    let n = painted_diameter.round() as i32;
    let d = dot_diameter(painted_diameter);
    row()
        .key("brush-size")
        .role("group")
        .label(format!("Brush diameter {n}"))
        .size(BRUSH_STEP_W, t::TOGGLE_H)
        .absolute(x, y)
        .center_y()
        .gap(4.0)
        .px(4.0)
        .radius(t::TOGGLE_H * 0.5)
        .fill(Color::WHITE)
        .border(1.0, p.hairline)
        .on_drag(|_: &mut EditorState, _d: &mut rune::Drag, _tx: &mut rune::Tx| {})
        .child(step_button(false, size))
        .child(
            el().key("brush-dot-slot")
                .size(DOT_MAX, DOT_MAX)
                .center()
                .child(
                    el().key("brush-dot")
                        .size(d, d)
                        .radius(d * 0.5)
                        .fill(p.tab_active),
                ),
        )
        .child(
            text(n.to_string())
                .key("brush-size-label")
                .w(24.0)
                .font(t::display(12.0, 500.0))
                .color(p.tab_active),
        )
        .child(step_button(true, size))
}

/// One stepper button: live it steps through `on_wheel`; at the limit no press, dimmed mark.
fn step_button(grow: bool, size: f32) -> El {
    let p = t::palette();
    let enabled = (step_size(size, grow) - size).abs() > 1e-6;
    let key = ["brush-size-minus", "brush-size-plus"][grow as usize];
    let label = ["Decrease brush size", "Increase brush size"][grow as usize];
    let fill = [Color::TRANSPARENT, p.chip_selected][enabled as usize];
    let cursor = [Cursor::Default, Cursor::Pointer][enabled as usize];
    let mut b = el()
        .key(key)
        .role("button")
        .label(label)
        .size(STEP_BTN, STEP_BTN)
        .center()
        .radius(STEP_BTN * 0.5)
        .fill(fill)
        .cursor(cursor)
        .on_drag(|_: &mut EditorState, _d: &mut rune::Drag, _tx: &mut rune::Tx| {})
        .child(
            text(if grow { "+" } else { "−" })
                .key(format!("{key}-mark"))
                .font(t::display(16.0, 500.0))
                .color(if enabled { p.icon } else { p.ink_muted }),
        );
    if enabled {
        let dy = if grow { -BRUSH_STEP_DY } else { BRUSH_STEP_DY };
        b = b.on_press(move |s: &mut EditorState, tx: &mut rune::Tx| {
            crate::editor::on_wheel(s, dy, tx);
        });
    }
    b
}
