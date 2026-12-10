//! The battle screen's two debug surfaces: erasing the held field, and the `#stats` block.
//!
//! In the reference the canvas is the field at all times: while `holding` is up the player keeps
//! drawing and erasing, and `eraseCircle` takes the units inside the circle out of the round that
//! is about to start (`c3e6031.pretty.js:6959-6969`, `:9644-9647`). This port draws in the editor
//! and fights here, so the same eraser is offered on the held field: a right-drag sweeps the
//! circle, the drawing is cut with it, and Start fights exactly the survivors.
//!
//! The field also shows the reference's `#brush` ring while it is held, built from the same
//! `cursor` the editor uses. The pointer move writes that state, so it must commit: an
//! `Tx::live_only` here would leave the ring one move behind (docs/reports/2026-12-10-battle-screen-audit.md, F3).

use crate::app::AppState;
use crate::editor;
use crate::sim::battle::Battle;
use crate::ui::stats;
use rune::{El, canvas};

/// Appends the held field's eraser, its ring, and once toggled on, the `#stats` block to `el`.
pub fn decorate(el: El, battle: &Battle, s: &AppState, viewport: (f32, f32)) -> El {
    let mut el = el;
    if !battle.started {
        // `pointer_buttons` is what admits a secondary press to `on_drag` (`El::pointer_buttons`),
        // so without it a right-drag would only fire `on_secondary_press` and erase nothing.
        el = el
            .pointer_buttons([rune::PointerButton::Secondary])
            .on_drag(|s: &mut AppState, d: &mut rune::Drag, tx: &mut rune::Tx| {
                crate::run::on_field_drag(s, d, tx)
            })
            .on_pointer_move_local(
                |s: &mut AppState, p: rune::PointerEvent, _tx: &mut rune::Tx| {
                    // The ring below is built from this cursor, so the move must commit or it
                    // draws at the previous position.
                    s.editor.cursor = editor::BrushCursor::at(true, p.x, p.y);
                },
            )
            .child(
                canvas(s.editor.field_ring_shape())
                    .key("brush-cursor")
                    .w_full()
                    .h_full()
                    .absolute(0.0, 0.0),
            );
    }
    if s.editor.debug_stats.open() {
        el = el.child(stats::block(&s.editor.debug_stats, battle, viewport));
    }
    el
}
