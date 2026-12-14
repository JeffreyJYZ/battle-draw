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

pub fn render(
    battle: &Battle,
    paused: bool,
    muted: bool,
    audio_error: Option<&str>,
    viewport: (f32, f32),
) -> El {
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
        audio_error,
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
    audio_error: Option<&str>,
    holding: bool,
    viewport: (f32, f32),
) -> El {
    let mut root = col().key("battle").w_full().h_full().child(field_el(snap));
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
    // A unit-less round has nothing to count, and a zero-row panel would paint as a 12 pt
    // hairline ring in the corner. The editor hides its panel in the same state.
    if teams {
        let rows = hud::team_counts(snap);
        if !rows.is_empty() {
            root = root.child(hud::counts_panel_teams(&rows, viewport));
        }
    } else {
        let counts = hud::counts(snap);
        if !counts.is_empty() {
            root = root.child(hud::counts_panel_with(&counts, viewport));
        }
    }
    if holding {
        root = root.child(chrome::start_button(viewport));
    }
    if paused {
        root = root.child(chrome::paused_pill(teams, viewport));
        root = root.child(chrome::step_button(teams, viewport));
    }
    root = root.child(chrome::back_button(viewport));
    for button in chrome::buttons(paused, muted, viewport, audio_error) {
        root = root.child(button);
    }
    root
}

/// The fight's own painting: ground, terrain and units, with no counts panel, midline,
/// labels, buttons or pause state. The result screen lays this frame over the viewport;
/// it never asks for a live snapshot, so the field stays frozen behind the card.
pub fn field_only(battle: &Battle) -> El {
    let mut snap = Snapshot::default();
    snap.rebuild(&battle.world);
    field_el(&snap)
}

/// One canvas of one snapshot, sorted back to front. Shared by the live battle and the
/// result's frozen frame so both draw the same field in the same depth order.
fn field_el(snap: &Snapshot) -> El {
    // Depth order: one sort per frame into a reused vec, never a pass per unit.
    let mut order: Vec<usize> = (0..snap.units.len()).collect();
    order.sort_by(|&a, &b| {
        snap.units[a]
            .pos
            .y
            .partial_cmp(&snap.units[b].pos.y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    canvas(field::shape(snap, &order, t::CANVAS_W, t::CANVAS_H))
        .key("canvas")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0)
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
        for key in [
            "midline",
            "team-red",
            "team-blue",
            "counts",
            "icon-erase",
            "icon-clear",
            "icon-pause",
            "icon-sound",
        ] {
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

    /// The battle strip is the editor's strip: the same rects from `layout::icon_rects`, not a
    /// window-edge inset, so it does not jump when the battle starts.
    #[test]
    fn the_controls_use_the_shared_content_edge_strip() {
        let rows = dump(team_battle(), SIZE);
        let rects = crate::ui::layout::icon_rects(SIZE);
        for (key, i) in [("pause", 2), ("sound", 3)] {
            let r = rect_of(row_with_key(&rows, &format!("icon-{key}")).expect(key));
            let want = rects[i];
            assert!(
                (0..3).all(|j| (r[j] - want[j]).abs() < 0.06),
                "{key} at {r:?}, layout says {want:?}"
            );
        }
    }

    /// A round with no units must not paint the counts panel: at zero rows it is a 12 pt
    /// hairline ring in the corner, which reads as a stray dot.
    #[test]
    fn a_unit_less_battle_draws_no_counts_panel() {
        let mut s = AppState::headless();
        s.start_battle();
        let rows = dump(s, SIZE);
        assert!(
            row_with_key(&rows, "counts").is_none(),
            "an empty round still drew the counts panel:\n{rows:#?}"
        );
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
        render(&b, false, false, None, SIZE);
        assert_eq!(effects::frame(|e| e.particles.iter().count()), 0);
    }
}
