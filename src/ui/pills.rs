//! Bottom pills: unit count bottom-left; brush stepper and team toggle bottom-right.

use crate::editor::EditorState;
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, el, row, text};

/// Stepper width: buttons, dot slot and readout inside 104 pt, clearing the panel at 1024 pt.
pub const BRUSH_STEP_W: f32 = 104.0;
pub const BRUSH_STEP_DY: f32 = 100.0;
const STEP_GAP: f32 = 8.0;
const STEP_BTN: f32 = 20.0;
const DOT_MAX: f32 = 20.0;
const DOT_MIN: f32 = 4.0;

/// The rounded pill at bottom left: unit icon, live unit count, brush name.
pub fn unit_pill(viewport: (f32, f32), count: u32, brush: &str) -> El {
    let p = t::palette();
    let label = format!("{count}  {brush}");
    let w = layout::pill_width(&label);
    let r = layout::unit_pill_rect(viewport, w);
    row()
        .key("unit-pill")
        .role("status")
        .label(label)
        .size(r[2], r[3])
        .absolute(r[0], r[1])
        .center_y()
        .gap(t::PILL_GAP)
        .px(t::PILL_PAD_X)
        .radius(t::PILL_RADIUS)
        .fill(Color::WHITE)
        .border(1.0, p.hairline)
        .child(
            el().key("unit-pill-icon")
                .size(14.0, 14.0)
                .radius(4.0)
                .fill(p.chip_selected_border),
        )
        .child(
            text(count.to_string())
                .key("unit-pill-count")
                .font(t::display(14.0, 700.0))
                .color(p.tab_active),
        )
        .child(
            text(brush.to_string())
                .key("unit-pill-brush")
                .font(t::display(t::LABEL_SIZE, 500.0))
                .color(p.ink_muted),
        )
}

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

/// Dot diameter: sqrt from DOT_MIN (smallest radius) to DOT_MAX (largest); readout exact.
pub fn dot_diameter(size: f32) -> f32 {
    let u = ((size - t::MIN_BRUSH_SIZE) / (t::MAX_BRUSH_SIZE - t::MIN_BRUSH_SIZE)).clamp(0.0, 1.0);
    DOT_MIN + (DOT_MAX - DOT_MIN) * u.sqrt()
}

pub fn step_size(size: f32, grow: bool) -> f32 {
    crate::editor::wheel_size(size, if grow { -BRUSH_STEP_DY } else { BRUSH_STEP_DY })
}

fn stepper_at(x: f32, y: f32, size: f32) -> El {
    let p = t::palette();
    let n = size.round() as i32;
    let d = dot_diameter(size);
    row()
        .key("brush-size")
        .role("group")
        .label(format!("Brush size {n}"))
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
        b = b.on_press_tx(move |s: &mut EditorState, tx| {
            crate::editor::on_wheel(s, dy, tx);
        });
    }
    b
}

/// Bottom-right cluster: stepper left of the toggle; the wrapper carries no press.
pub fn team_toggle(viewport: (f32, f32), on: bool, brush_size: f32) -> El {
    let p = t::palette();
    let r = layout::toggle_rect(viewport);
    let toggle = row()
        .key("team-toggle")
        .role("switch")
        .label("Team battle")
        .size(r[2], r[3])
        .absolute(0.0, 0.0)
        .center_y()
        .gap(5.0)
        .px(6.0)
        .radius(r[3] * 0.5)
        .fill(Color::WHITE)
        .border(1.0, p.hairline)
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut EditorState| s.team_battle = !s.team_battle)
        .child(
            el().key("toggle-track")
                .size(t::TOGGLE_TRACK_W, t::TOGGLE_TRACK_H)
                .radius(t::TOGGLE_TRACK_H * 0.5)
                .fill(if on { p.track_on } else { p.track_off })
                .child(knob(on)),
        )
        .child(
            text("Team battle")
                .key("toggle-label")
                .font(t::display(12.0, 500.0))
                .color(p.tab_active),
        );
    el().size(r[2], r[3])
        .absolute(r[0], r[1])
        .child(toggle)
        .child(stepper_at(-(BRUSH_STEP_W + STEP_GAP), 0.0, brush_size))
}

fn knob(on: bool) -> El {
    let x = if on {
        t::TOGGLE_TRACK_W - t::TOGGLE_KNOB - 2.0
    } else {
        2.0
    };
    el().key("toggle-knob")
        .size(t::TOGGLE_KNOB, t::TOGGLE_KNOB)
        .radius(t::TOGGLE_KNOB * 0.5)
        .absolute(x, (t::TOGGLE_TRACK_H - t::TOGGLE_KNOB) * 0.5)
        .fill(t::palette().knob)
        .shadow(1.0, 2.0, crate::ui::theme::color_a((0.0, 0.0, 0.0), 0.25))
}

#[cfg(test)]
#[path = "pills_tests.rs"]
mod tests;
