//! Battle rendering: the canvas, chrome and HUD over a sim snapshot.
//!
//! No editor chrome here: the canvas, top bar, palette and pills belong to `src/editor/`.
//! Everything over a running fight comes from `battle::hud` and `battle::chrome`, and the
//! painted field itself from `battle::field`.
//!
//! Presentation juice (hit flashes, death ghosts, puffs) lives in
//! `battle::effects`; this file only asks it for the frame's state and draws what it says.

use crate::battle::effects;
use crate::battle::{chrome, field, hud};
use crate::sim::battle::{Battle, Mode};
use crate::sim::snapshot::Snapshot;
use crate::ui::theme as t;
use rune::{El, canvas, col};

pub fn render(battle: &Battle, paused: bool, muted: bool, viewport: (f32, f32)) -> El {
    let mut snap = Snapshot::default();
    snap.rebuild(&battle.world);
    // One presentation update per frame, before the field is built, so the flash and pool
    // state this frame draws are this frame's. Presentation only: the sim is already
    // ticked and nothing here writes back to it. Reads the world in place, so it allocates
    // nothing of its own. A held round has no new events, so it is skipped there too.
    if !paused && battle.started {
        effects::frame(|e| e.update(&battle.world, &battle.world.sounds));
    }
    render_snapshot(
        &snap,
        matches!(battle.mode, Mode::Team),
        paused,
        muted,
        !battle.started,
        viewport,
    )
}

/// Lays out one snapshot. Split out so tests can render a hand-built one.
pub fn render_snapshot(
    snap: &Snapshot,
    teams: bool,
    paused: bool,
    muted: bool,
    holding: bool,
    viewport: (f32, f32),
) -> El {
    // Depth order: one sort per frame into a reused vec, never a pass per unit.
    let mut order: Vec<usize> = (0..snap.units.len()).collect();
    order.sort_by(|&a, &b| {
        snap.units[a]
            .pos
            .y
            .partial_cmp(&snap.units[b].pos.y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let (w, h) = (t::CANVAS_W, t::CANVAS_H);
    let canvas_shape = field::shape(snap, &order, w, h);

    let mut root = col().key("battle").w_full().h_full().child(
        canvas(canvas_shape)
            .key("canvas")
            .w_full()
            .h_full()
            .absolute(0.0, 0.0),
    );
    if teams {
        root = root
            .child(chrome::midline(viewport))
            .child(chrome::team_label(
                "team-red",
                "Red team",
                0.25,
                t::TEAM_RED,
                viewport,
            ))
            .child(chrome::team_label(
                "team-blue",
                "Blue team",
                0.75,
                t::TEAM_BLUE,
                viewport,
            ));
    }
    root = root.child(hud::counts_panel(snap, viewport));
    if holding {
        root = root.child(chrome::start_button(viewport));
    }
    if paused {
        root = root.child(chrome::paused_pill(teams, viewport));
    }
    root.child(chrome::buttons(paused, muted, viewport))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{AppState, stroke};
    use crate::ui::dump::{dump, rect_of, row_with_key, text_of};

    const SIZE: (f32, f32) = (t::CANVAS_W, t::CANVAS_H);

    fn team_battle() -> AppState {
        let mut s = AppState::new();
        s.editor.team_battle = true;
        s.editor
            .drawing
            .strokes
            .push(stroke(0, 200.0, 420.0, 300.0));
        s.editor
            .drawing
            .strokes
            .push(stroke(0, 860.0, 1080.0, 300.0));
        s.start_battle();
        s
    }

    #[test]
    fn team_mode_draws_midline_labels_counts_and_buttons() {
        let rows = dump(team_battle(), SIZE);
        for key in ["midline", "team-red", "team-blue", "counts", "controls"] {
            assert!(row_with_key(&rows, key).is_some(), "missing {key}");
        }
    }

    #[test]
    fn normal_mode_draws_no_midline() {
        let mut s = AppState::new();
        s.editor
            .drawing
            .strokes
            .push(stroke(0, 200.0, 420.0, 300.0));
        s.start_battle();
        let rows = dump(s, SIZE);
        assert!(row_with_key(&rows, "midline").is_none());
        assert!(row_with_key(&rows, "counts").is_some());
    }

    /// The reference's midline is a 2 px dotted rule, not a solid divider
    /// (`#midline{border-left:2px dotted rgba(0,0,0,.22)}`), so it is a dot every 4 px.
    #[test]
    fn the_midline_is_dotted_at_the_reference_pitch() {
        let rows = dump(team_battle(), SIZE);
        let dots = rows
            .iter()
            .filter(|r| {
                let row = r.trim_start();
                row.starts_with("midline-dot-")
            })
            .count();
        assert_eq!(dots, (SIZE.1 / chrome::MIDLINE_PERIOD).ceil() as usize);
    }

    /// `#controls{right:14px;top:10px}` with two 34 px buttons 8 px apart.
    #[test]
    fn the_controls_keep_the_reference_inset() {
        let rows = dump(team_battle(), SIZE);
        let c = rect_of(row_with_key(&rows, "controls").expect("no controls"));
        assert_eq!(c[0], SIZE.0 - 14.0 - 76.0);
        assert_eq!(c[1], 10.0);
    }

    /// Team labels sit on the reference's 50 px line.
    #[test]
    fn the_team_labels_sit_on_the_reference_line() {
        let rows = dump(team_battle(), SIZE);
        for key in ["team-red", "team-blue"] {
            let r = rect_of(row_with_key(&rows, key).expect(key));
            assert_eq!(r[1], chrome::TEAM_LABEL_Y, "{key} is off the line");
        }
    }

    #[test]
    fn paused_draws_the_pill() {
        let mut s = team_battle();
        s.paused = true;
        let rows = dump(s, SIZE);
        let pill = row_with_key(&rows, "paused").expect("no paused pill");
        assert!(pill.contains("Paused"), "{pill}");
    }

    #[test]
    fn battle_screen_carries_no_debug_text() {
        let rows = dump(team_battle(), SIZE);
        for row in &rows {
            let drawn = text_of(row);
            for needle in ["fps", "tick ", "bullets", "units ", "strokes="] {
                assert!(!drawn.contains(needle), "debug text {needle:?}: {row}");
            }
        }
    }

    #[test]
    fn canvas_is_first_and_full_bleed() {
        let rows = dump(team_battle(), SIZE);
        assert!(rows[1].contains("canvas"), "first child is {:?}", rows[0]);
        let canvas = row_with_key(&rows, "canvas").expect("no canvas");
        assert_eq!(rect_of(canvas), [0.0, 0.0, SIZE.0, SIZE.1]);
    }

    /// There is no camera shake: the reference has none (`rg -i shake` hits only the archer's
    /// bowstring, `c3e6031.pretty.js:22213`), so nothing offsets the field. A fresh battle
    /// renders clean and raises no debris.
    #[test]
    fn a_battle_field_is_never_offset() {
        use crate::sim::battle::Battle;
        effects::reset();
        let mut b = Battle::new_normal(
            &crate::types::Drawing { strokes: vec![] },
            &crate::types::Drawing { strokes: vec![] },
            1,
        );
        b.world.time = 0.5;
        render(&b, false, false, SIZE);
        assert_eq!(effects::frame(|e| e.particles.iter().count()), 0);
    }
}
