//! Bottom pills: unit count bottom-left; brush stepper and team toggle bottom-right.

use crate::editor::EditorState;
use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, el, row, text};

#[path = "pills_stepper.rs"]
mod stepper;
pub use stepper::{BRUSH_STEP_DY, BRUSH_STEP_W, brush_stepper_rect, dot_diameter, step_size};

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

/// Bottom-right cluster: stepper left of the toggle; the wrapper carries no press.
/// `brush_size` is the stored radius the stepper steps; `painted_diameter` is
/// the diameter the selected tool paints (and the ring shows).
pub fn team_toggle(viewport: (f32, f32), on: bool, brush_size: f32, painted_diameter: f32) -> El {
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
        .child(stepper::stepper_at(
            -(BRUSH_STEP_W + stepper::STEP_GAP),
            0.0,
            brush_size,
            painted_diameter,
        ))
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
