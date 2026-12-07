//! Bottom pills: the unit-count pill at bottom left, the `Team battle` toggle at bottom right.
//!
//! Both sit on the drawing area's bottom line, which the reference shows flush to the canvas.

use crate::ui::layout;
use crate::ui::theme as t;
use rune::{Color, Cursor, El, el, row, text};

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

/// The `Team battle` toggle at bottom right: 121 × 28, track and label side by side.
pub fn team_toggle(viewport: (f32, f32), on: bool) -> El {
    let p = t::palette();
    let r = layout::toggle_rect(viewport);
    row()
        .key("team-toggle")
        .role("switch")
        .label("Team battle")
        .size(r[2], r[3])
        .absolute(r[0], r[1])
        .center_y()
        .gap(5.0)
        .px(6.0)
        .radius(r[3] * 0.5)
        .fill(Color::WHITE)
        .border(1.0, p.hairline)
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut crate::editor::EditorState| {
            s.team_battle = !s.team_battle;
        })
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
        )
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
mod tests {
    use super::*;

    #[test]
    fn unit_pill_never_unreadable() {
        for name in ["Rat", "Flamethrower", "Banana Peel", "Necromancer"] {
            assert!(layout::pill_width(name) >= t::UNIT_PILL_MIN_W);
        }
    }

    #[test]
    fn the_toggle_is_the_reference_size() {
        let r = layout::toggle_rect((t::REF_W, t::REF_H));
        assert!((r[2] - 121.0).abs() < 1e-3);
        assert!((r[3] - 28.0).abs() < 1e-3);
    }

    #[test]
    fn the_toggle_fits_its_own_contents() {
        // Track + gap + label + padding must fit inside the reference's 121 pt pill.
        let label = "Team battle".chars().count() as f32 * 6.2;
        let need = 6.0 + t::TOGGLE_TRACK_W + 5.0 + label + 6.0;
        assert!(need <= 121.0, "contents need {need} of 121");
    }

    #[test]
    fn toggle_knob_stays_inside_its_track() {
        let travel = t::TOGGLE_TRACK_W - t::TOGGLE_KNOB - 2.0;
        assert!(travel > 0.0);
        assert!(travel + t::TOGGLE_KNOB <= t::TOGGLE_TRACK_W);
    }
}
