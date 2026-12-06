//! Drawing editor: canvas surface, freehand draw, erase, brush size.

use crate::budget::check_budget;
use crate::data::BRUSHES;
use crate::types::{Drawing, Screen, Stroke, Vec2};
use crate::ui::theme;
use rune::{Color, Cx, El, Shape, canvas, col, row, text};

pub struct EditorState {
    pub drawing: Drawing,
    pub selected_brush: usize,
    pub brush_size: f32,
    pub current_stroke: Option<Stroke>,
    pub erasing: bool,
    pub screen: Screen,
    pub tab_index: usize,
}

impl EditorState {
    pub fn new() -> Self {
        Self {
            drawing: Drawing::default(),
            selected_brush: 0,
            brush_size: theme::DEFAULT_BRUSH_SIZE,
            current_stroke: None,
            erasing: false,
            screen: Screen::Editor,
            tab_index: 0,
        }
    }

    pub fn cycle_category(&mut self) {
        self.tab_index = (self.tab_index + 1) % 4;
    }

    pub fn clear(&mut self) {
        self.drawing.strokes.clear();
        self.current_stroke = None;
    }

    pub fn budget(&self) -> crate::types::BudgetCheck {
        check_budget(&self.drawing)
    }
}

pub fn view(s: &EditorState, _cx: &mut Cx<EditorState>) -> El {
    let w = theme::CANVAS_W;
    let h = theme::CANVAS_H;
    let mut sh = Shape::new().view_box(w, h);
    // background
    sh = sh.clone().rect(
        [0.0, 0.0, w, h],
        Color {
            r: theme::BG_COLOR.0,
            g: theme::BG_COLOR.1,
            b: theme::BG_COLOR.2,
            a: 1.0,
        },
    );
    // grid
    let gs = theme::GRID_SPACING;
    let mut x = 0.0;
    while x <= w {
        sh = sh.clone().line(
            [x, 0.0],
            [x, h],
            1.0,
            rune::LineCap::Butt,
            Color {
                r: theme::GRID_COLOR.0,
                g: theme::GRID_COLOR.1,
                b: theme::GRID_COLOR.2,
                a: 1.0,
            },
        );
        x += gs;
    }
    let mut y = 0.0;
    while y <= h {
        sh = sh.clone().line(
            [0.0, y],
            [w, y],
            1.0,
            rune::LineCap::Butt,
            Color {
                r: theme::GRID_COLOR.0,
                g: theme::GRID_COLOR.1,
                b: theme::GRID_COLOR.2,
                a: 1.0,
            },
        );
        y += gs;
    }
    // strokes
    for st in &s.drawing.strokes {
        draw_stroke(&mut sh, st);
    }
    if let Some(st) = &s.current_stroke {
        draw_stroke(&mut sh, st);
    }

    col()
        .key("root")
        .w_full()
        .h_full()
        .child(
            canvas(sh)
                .key("canvas")
                .w_full()
                .h_full()
                .absolute(0.0, 0.0)
                .pointer_buttons([rune::PointerButton::Secondary])
                .on_drag(move |st: &mut EditorState, d: &mut rune::Drag, tx| {
                    if d.phase == rune::Phase::Down {
                        if tx.button() == rune::PointerButton::Secondary {
                            st.erasing = true;
                        } else {
                            st.erasing = false;
                            let brush = st.selected_brush as u32;
                            st.current_stroke = Some(Stroke {
                                points: vec![Vec2 { x: d.x, y: d.y }],
                                width: st.brush_size,
                                brush,
                            });
                        }
                        tx.live_only();
                    } else if d.phase == rune::Phase::Move {
                        if st.erasing {
                            // erase strokes near pointer
                            st.drawing.strokes.retain(|stroke| {
                                !stroke.points.iter().any(|p| {
                                    let dx = p.x - d.x;
                                    let dy = p.y - d.y;
                                    (dx * dx + dy * dy).sqrt() < st.brush_size * 2.0
                                })
                            });
                        } else if let Some(cs) = &mut st.current_stroke {
                            cs.points.push(Vec2 { x: d.x, y: d.y });
                        }
                        tx.live_only();
                    } else if d.phase == rune::Phase::Up {
                        if !st.erasing
                            && let Some(cs) = st.current_stroke.take()
                        {
                            st.drawing.strokes.push(cs);
                        }
                        st.erasing = false;
                        tx.live_only();
                    }
                })
                .on_wheel(move |st: &mut EditorState, ev: rune::WheelEvent, tx| {
                    let delta = if ev.dy > 0.0 {
                        -theme::BRUSH_SCROLL_STEP
                    } else {
                        theme::BRUSH_SCROLL_STEP
                    };
                    st.brush_size =
                        (st.brush_size + delta).clamp(theme::MIN_BRUSH_SIZE, theme::MAX_BRUSH_SIZE);
                    tx.live_only();
                    true
                }),
        )
        .child(hud(s))
}

fn draw_stroke(sh: &mut Shape, st: &Stroke) {
    if st.points.len() < 2 {
        if let Some(p) = st.points.first() {
            let b = BRUSHES.get(st.brush as usize);
            let (r, g, bcol) = b.map(|br| br.color).unwrap_or((1.0, 1.0, 1.0));
            let col = Color {
                r,
                g,
                b: bcol,
                a: 1.0,
            };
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
    let b = BRUSHES.get(st.brush as usize);
    let (r, g, bcol) = b.map(|br| br.color).unwrap_or((1.0, 1.0, 1.0));
    let col = Color {
        r,
        g,
        b: bcol,
        a: 1.0,
    };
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

fn hud(s: &EditorState) -> El {
    row().key("hud").absolute(10.0, 10.0).gap(8.0).child(
        text(format!(
            "brush {}  size {:.0}  strokes {}",
            BRUSHES.get(s.selected_brush).map(|b| b.name).unwrap_or("?"),
            s.brush_size,
            s.drawing.strokes.len()
        ))
        .key("info")
        .font(rune::TextStyle::new(12.0, 500.0))
        .color(Color {
            r: 0.9,
            g: 0.9,
            b: 0.95,
            a: 1.0,
        }),
    )
}

pub fn on_key(s: &mut EditorState, ev: &rune::KeyEvent, _tx: &mut rune::Tx) -> bool {
    use rune::Key;
    match &ev.key {
        Key::Text(t) if t == "\t" => {
            s.cycle_category();
            true
        }
        Key::Text(t) if t == " " => {
            // Space: no-op placeholder (pause in original)
            true
        }
        Key::Text(t) if t == "m" || t == "M" => {
            // mute placeholder
            true
        }
        Key::Text(t) if t == "c" || t == "C" => {
            s.clear();
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_state_defaults() {
        let e = EditorState::new();
        assert_eq!(e.brush_size, theme::DEFAULT_BRUSH_SIZE);
        assert!(e.drawing.strokes.is_empty());
        assert_eq!(e.screen, Screen::Editor);
    }

    #[test]
    fn clear_removes_strokes() {
        let mut e = EditorState::new();
        e.drawing.strokes.push(Stroke {
            points: vec![Vec2 { x: 0.0, y: 0.0 }],
            width: 4.0,
            brush: 0,
        });
        e.clear();
        assert!(e.drawing.strokes.is_empty());
    }

    #[test]
    fn cycle_category_wraps() {
        let mut e = EditorState::new();
        e.cycle_category();
        assert_eq!(e.tab_index, 1);
        for _ in 0..3 {
            e.cycle_category();
        }
        assert_eq!(e.tab_index, 0);
    }

    #[test]
    fn budget_empty_ok() {
        let e = EditorState::new();
        assert!(e.budget().ok);
    }
}
