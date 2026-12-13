use super::*;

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
