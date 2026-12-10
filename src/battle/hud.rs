//! Battle HUD: the per-unit counts panel, as the reference draws it at bottom left.
//!
//! REPORT.md §1 lists a bottom-left counts panel showing per-unit counts, folding surplus
//! rows into `+N more`. The reference's own fps/stats block (`#stats`) is debug-only and
//! hidden unless asked for, so nothing numeric beyond those counts is drawn.

use crate::data::BRUSHES;
use crate::sim::snapshot::Snapshot;
use crate::types::BrushId;
use crate::ui::chip;
use crate::ui::theme as t;
use rune::{Color, El, canvas, col, row, text};

/// Rows the counts panel shows before folding the rest into `+N more` (reference: 7).
pub const MAX_ROWS: usize = 7;
/// Distance the panel keeps from the window's left and bottom edges (reference: 14).
const PANEL_INSET: f32 = 14.0;
/// One count row's height.
const ROW_H: f32 = 20.0;
/// Side of the brush sprite drawn at the head of a count row.
const SPRITE: f32 = 18.0;

/// Alive units per brush, heaviest first; ties keep brush order.
pub fn counts(snap: &Snapshot) -> Vec<(u32, u32)> {
    let mut per: Vec<(u32, u32)> = Vec::new();
    for u in snap.units.iter().filter(|u| u.alive) {
        let id = u.brush.0;
        match per.iter_mut().find(|(b, _)| *b == id) {
            Some((_, n)) => *n += 1,
            None => per.push((id, 1)),
        }
    }
    per.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    per
}

/// Panel height for `rows` rows, capped at [`MAX_ROWS`].
pub fn panel_height(rows: usize) -> f32 {
    rows.min(MAX_ROWS) as f32 * ROW_H + 12.0
}

/// The bottom-left counts panel.
pub fn counts_panel(snap: &Snapshot, viewport: (f32, f32)) -> El {
    counts_panel_with(counts(snap).as_slice(), viewport)
}

/// The bottom-left counts panel, built from an already-computed per-brush count list
/// (brush id, count), heaviest first. Used by the editor, whose counts come from the
/// drawing's strokes rather than a live snapshot.
pub fn counts_panel_with(counts: &[(u32, u32)], viewport: (f32, f32)) -> El {
    let p = t::palette();
    let all = counts;
    let mut panel = col()
        .key("counts")
        .role("status")
        .label("Units on the field")
        .absolute(
            PANEL_INSET,
            viewport.1 - PANEL_INSET - panel_height(all.len()),
        )
        .gap(2.0)
        .px(6.0)
        .py(6.0)
        .radius(10.0)
        .fill(p.panel)
        .border(1.0, p.hairline);
    for (id, n) in all.iter().take(MAX_ROWS) {
        panel = panel.child(count_row(*id, *n, p.ink, p.ink_muted));
    }
    if all.len() > MAX_ROWS {
        panel = panel.child(
            text(format!("+{} more", all.len() - MAX_ROWS))
                .key("count-more")
                .font(t::display(t::LABEL_SIZE, 500.0))
                .color(p.ink_muted),
        );
    }
    panel
}

/// Alias for [`counts_panel_with`].
pub fn counts_panel_for(counts: &[(u32, u32)], viewport: (f32, f32)) -> El {
    counts_panel_with(counts, viewport)
}

/// Alias for [`counts_panel_with`].
pub fn counts_panel_from_counts(counts: &[(u32, u32)], viewport: (f32, f32)) -> El {
    counts_panel_with(counts, viewport)
}

/// Alias for [`counts_panel_with`].
pub fn counts_panel_counts(counts: &[(u32, u32)], viewport: (f32, f32)) -> El {
    counts_panel_with(counts, viewport)
}

fn count_row(brush: u32, n: u32, ink: Color, muted: Color) -> El {
    let mut r = row().key(format!("count-{brush}")).center_y().gap(6.0);
    if let Some(b) = crate::data::brush_by_id(BrushId(brush)) {
        r = r.child(
            canvas(chip::sprite_shape(b, SPRITE))
                .key("count-sprite")
                .size(SPRITE, SPRITE),
        );
    }
    r.child(
        text(n.to_string())
            .key("count-n")
            .font(t::display(12.0, 700.0))
            .color(ink),
    )
    .child(
        text(brush_name(brush))
            .key("count-name")
            .font(t::display(12.0, 500.0))
            .color(muted),
    )
}

/// The sprite a count row draws for `brush`, if the brush is known. Exposed so a test can check
/// that a row carries its brush's art and that two brushes differ.
pub fn row_sprite(brush: u32) -> Option<rune::Shape> {
    crate::data::brush_by_id(BrushId(brush)).map(|b| chip::sprite_shape(b, SPRITE))
}

fn brush_name(id: u32) -> &'static str {
    BRUSHES.get(id as usize).map(|b| b.name).unwrap_or("unit")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::snapshot::SnapUnit;
    use crate::types::{BrushId, Vec2};

    fn unit(brush: u32, alive: bool) -> SnapUnit {
        SnapUnit {
            pos: Vec2 { x: 0.0, y: 0.0 },
            z: 0.0,
            facing: 0.0,
            hp_ratio: 1.0,
            team: 0,
            alive,
            brush: BrushId(brush),
            phase: 0.0,
            state: 0,
            morale: 1.0,
            plague: false,
            bravery: 1.0,
            radius: 8.63,
            color: crate::data::BRUSHES[brush as usize].color,
            pose: crate::sim::pose::POSE_REST,
            pose_variant: 0,
        }
    }

    #[test]
    fn counts_group_by_brush_and_skip_the_dead() {
        let mut snap = Snapshot::default();
        snap.units = vec![unit(0, true), unit(0, true), unit(2, true), unit(2, false)];
        assert_eq!(counts(&snap), vec![(0, 2), (2, 1)]);
    }

    #[test]
    fn the_panel_grows_with_rows_and_stops_at_the_cap() {
        assert!(panel_height(2) < panel_height(5));
        assert_eq!(panel_height(MAX_ROWS), panel_height(MAX_ROWS + 9));
    }

    #[test]
    fn every_count_row_carries_its_brush_sprite() {
        for id in [0u32, 2, 22] {
            let sh = row_sprite(id).expect("known brush");
            assert!(!sh.is_empty(), "brush {id} drew nothing");
        }
        // Two different brushes produce two different sprites.
        let a = row_sprite(0).unwrap();
        let b = row_sprite(2).unwrap();
        assert_ne!(a.ops, b.ops, "brushes 0 and 2 share one sprite");

        // Rendered rows each carry a sprite image child keyed count-sprite.
        use crate::ui::dump;
        let mut s = crate::app::AppState::new();
        s.editor.drawing.strokes.push(crate::types::Stroke {
            points: vec![
                crate::types::Vec2 { x: 100.0, y: 400.0 },
                crate::types::Vec2 { x: 500.0, y: 400.0 },
            ],
            width: 12.0,
            brush: 0,
        });
        s.editor.drawing.strokes.push(crate::types::Stroke {
            points: vec![
                crate::types::Vec2 { x: 100.0, y: 500.0 },
                crate::types::Vec2 { x: 500.0, y: 500.0 },
            ],
            width: 12.0,
            brush: 2,
        });
        s.start_battle();
        let rows = dump::dump(s, (1280.0, 720.0));
        let sprites: Vec<&String> = rows
            .iter()
            .filter(|r| r.trim_start().starts_with("count-sprite"))
            .collect();
        assert!(
            sprites.len() >= 2,
            "expected a sprite per row, got {}",
            sprites.len()
        );
    }
}
