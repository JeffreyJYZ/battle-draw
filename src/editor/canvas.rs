//! Canvas painting: the white field and every stroke on it.

use crate::data::BRUSHES;
use crate::types::Stroke;
use crate::ui::theme;
use rune::{Color, Shape};

/// The full-bleed canvas shape for a viewport: white, then the committed and in-progress
/// strokes in paint order.
pub fn canvas_shape(strokes: &[Stroke], current: Option<&Stroke>, w: f32, h: f32) -> Shape {
    let p = theme::palette();
    let mut sh = Shape::new().view_box(w, h).rect([0.0, 0.0, w, h], p.canvas);
    for st in strokes {
        draw_stroke(&mut sh, st);
    }
    if let Some(st) = current {
        draw_stroke(&mut sh, st);
    }
    sh
}

/// A stroke's colour: the brush's tint, or near-black when the id is unknown.
pub fn stroke_color(st: &Stroke) -> Color {
    let (r, g, b) = BRUSHES
        .get(st.brush as usize)
        .map(|br| br.color)
        .unwrap_or((0.12, 0.12, 0.14));
    Color { r, g, b, a: 1.0 }
}

/// Paints one stroke: a round-capped polyline, or a filled square for a single point.
pub fn draw_stroke(sh: &mut Shape, st: &Stroke) {
    let col = stroke_color(st);
    if st.points.len() < 2 {
        if let Some(p) = st.points.first() {
            *sh = sh.clone().rect(
                [
                    p.x - st.width / 2.0,
                    p.y - st.width / 2.0,
                    st.width,
                    st.width,
                ],
                col,
            );
        }
        return;
    }
    for w in st.points.windows(2) {
        *sh = sh.clone().line(
            [w[0].x, w[0].y],
            [w[1].x, w[1].y],
            st.width,
            rune::LineCap::Round,
            col,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Vec2;

    fn stroke(points: Vec<Vec2>) -> Stroke {
        Stroke {
            points,
            width: 10.0,
            brush: 0,
        }
    }

    #[test]
    fn an_empty_canvas_is_still_a_shape() {
        let sh = canvas_shape(&[], None, 400.0, 300.0);
        assert!(!sh.is_empty());
    }

    #[test]
    fn drawing_does_not_panic_on_one_point_or_many() {
        let one = stroke(vec![Vec2 { x: 5.0, y: 5.0 }]);
        let many = stroke(vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 10.0, y: 0.0 },
            Vec2 { x: 10.0, y: 10.0 },
        ]);
        let _ = canvas_shape(&[many], Some(&one), 400.0, 300.0);
    }

    #[test]
    fn the_canvas_starts_white() {
        assert_eq!(theme::palette().canvas, Color::WHITE);
    }
}
