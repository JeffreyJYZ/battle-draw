//! Editor preview vs field for terrain: sprite count equals spawned prop count.

use crate::editor::canvas::stroke_sprites;
use crate::sim::spawn::spawn_terrain;
use crate::types::{Drawing, Stroke, Vec2};

#[test]
fn terrain_preview_count_matches_spawned_props() {
    for brush in 22u32..=28 {
        for (width, len) in [(10.0f32, 80.0f32), (14.0, 200.0), (24.0, 400.0)] {
            let st = Stroke {
                points: vec![Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: len, y: 0.0 }],
                width,
                brush,
            };
            let d = Drawing {
                strokes: vec![st.clone()],
            };
            let spawned = spawn_terrain(&d).len();
            let drawn = stroke_sprites(&st);
            assert_eq!(
                drawn, spawned,
                "brush {brush} width {width} len {len}: drawn {drawn} spawned {spawned}"
            );
        }
    }
}

#[test]
fn terrain_brushes_each_get_their_own_count_row() {
    use crate::app::AppState;
    let mut s = AppState::new();
    for (i, brush) in (22u32..=28).enumerate() {
        s.editor.drawing.strokes.push(crate::types::Stroke {
            points: vec![
                crate::types::Vec2 {
                    x: 100.0,
                    y: 120.0 + i as f32 * 80.0,
                },
                crate::types::Vec2 {
                    x: 900.0,
                    y: 120.0 + i as f32 * 80.0,
                },
            ],
            width: 12.0,
            brush,
        });
    }
    let editor = s.editor.unit_counts();
    // Every terrain brush is its own row.
    for brush in 22u32..=28 {
        assert!(
            editor.iter().any(|(b, _)| *b == brush),
            "brush {brush} missing from editor counts"
        );
    }
    // Counts match the spawner, brush by brush.
    let spawned = crate::sim::spawn::spawn_terrain(&s.editor.drawing);
    for brush in 22u32..=28 {
        let e = editor.iter().find(|(b, _)| *b == brush).unwrap().1;
        let sp2 = spawned
            .iter()
            .filter(|t| crate::sim::terrain::brush_for_kind(t.kind).0 == brush)
            .count() as u32;
        assert_eq!(e, sp2, "brush {brush}: editor {e} spawned {sp2}");
    }
    // Rows render in the dump.
    let rows = crate::ui::dump::dump(s, (1280.0, 720.0));
    for brush in 22u32..=28 {
        let key = format!("count-{brush}");
        assert!(
            crate::ui::dump::row_with_key(&rows, &key).is_some(),
            "missing rendered row {key}"
        );
    }
}

#[test]
fn terrain_preview_empty_stroke_spawns_nothing() {
    for brush in 22u32..=28 {
        let st = Stroke {
            points: vec![],
            width: 10.0,
            brush,
        };
        assert_eq!(stroke_sprites(&st), 0);
        let d = Drawing { strokes: vec![st] };
        assert!(spawn_terrain(&d).is_empty());
    }
}
