//! The headless proof path: no window, no GPU surface, no focus.
//!
//! `--demo` seeds a drawing on both sides of the midline, runs the sim to a result, lays the
//! result screen out through Rune's headless runtime for a few settled frames, prints what it
//! found, and exits non-zero if no battle finished or the result frame did not draw.

use crate::app::{self, AppState};
use crate::run;
use crate::sim::battle::Mode;
use crate::ui::result::TeamId;
use crate::{H, W};

/// Frames the result screen is laid out for before the outcome is reported.
pub const RESULT_FRAMES: u32 = 3;
/// Sim frames a battle is allowed before the demo calls it unfinished (five minutes at 60 Hz).
const MAX_SIM_FRAMES: u32 = 60 * 60 * 5;

pub fn run() -> i32 {
    let normal = one_battle(false);
    let team = one_battle(true);
    let terrain = terrain_demo();
    if normal && team && terrain { 0 } else { 1 }
}

/// Proof that a terrain brush in the drawing creates terrain, and that a unit
/// interacts with it: a soldier squad walks onto a mine field and a water pool,
/// and the demo reports the terrain count and the damage the mine did.
fn terrain_demo() -> bool {
    let mut state = AppState::headless();
    // Brush 25 = Mines, 23 = Water, 22 = Wall (terrain, not units).
    for (brush, x0, x1, y, w) in [
        (25u32, 500.0f32, 620.0f32, 320.0f32, 10.0f32),
        (23, 640.0, 780.0, 320.0, 14.0),
        (22, 820.0, 880.0, 240.0, 12.0),
    ] {
        state
            .editor
            .drawing
            .strokes
            .push(app::stroke(brush, x0, x1, y));
        if let Some(s) = state.editor.drawing.strokes.last_mut() {
            s.width = w;
        }
    }
    state
        .editor
        .drawing
        .strokes
        .push(app::stroke(0, 240.0, 360.0, 320.0));
    // An enemy squad across the field, so the left one advances through the
    // mine field and the pool rather than standing still.
    state
        .editor
        .drawing
        .strokes
        .push(app::stroke(0, 1000.0, 1120.0, 320.0));
    state.start_battle();
    let Some(b) = state.battle.as_ref() else {
        eprintln!("DEMO terrain start_battle made no battle");
        return false;
    };
    let terrains = b.world.terrains.len();
    let mines = b
        .world
        .terrains
        .iter()
        .filter(|t| t.kind == crate::sim::terrain::TerrainKind::Mines)
        .count();
    let id_hp: Vec<(u32, f32)> = b.world.units.iter().map(|u| (u.id, u.hp)).collect();
    if terrains == 0 || mines == 0 {
        eprintln!("DEMO terrain terrains={terrains} mines={mines} (expected non-empty)");
        return false;
    }
    if !run::run_to_result(&mut state, MAX_SIM_FRAMES, true) {
        eprintln!("DEMO terrain no result");
        return false;
    }
    let (mines_after, damage) = state
        .battle
        .as_ref()
        .map(|b| {
            let left = b
                .world
                .terrains
                .iter()
                .filter(|t| t.kind == crate::sim::terrain::TerrainKind::Mines)
                .count();
            // Damage taken by the units that existed when the battle started.
            let taken: f32 = id_hp
                .iter()
                .map(|&(id, hp0)| {
                    let now = b
                        .world
                        .units
                        .iter()
                        .find(|u| u.id == id)
                        .map(|u| u.hp)
                        .unwrap_or(0.0);
                    (hp0 - now).max(0.0)
                })
                .sum();
            (left, taken)
        })
        .unwrap_or((mines, 0.0));
    println!(
        "DEMO terrain terrains={terrains} mines={mines}->{mines_after} unit_damage={damage:.0} \
         result_frame={}",
        layout_result(state)
    );
    mines_after < mines && damage > 0.0
}

/// One full run in `teams` mode; prints its line and reports whether it completed.
fn one_battle(teams: bool) -> bool {
    let mut state = AppState::headless();
    state.editor.team_battle = teams;
    // Two blocks a side: soldiers in front, snipers behind, where a player would draw.
    for (brush, x0, x1, y) in [
        (0u32, 200.0f32, 420.0f32, 320.0f32),
        (0, 860.0, 1080.0, 320.0),
        (2, 240.0, 380.0, 430.0),
        (2, 900.0, 1040.0, 430.0),
    ] {
        state
            .editor
            .drawing
            .strokes
            .push(app::stroke(brush, x0, x1, y));
    }
    state.start_battle();

    let mode = match state.battle.as_ref().map(|b| &b.mode) {
        Some(Mode::Team) => "team",
        _ => "normal",
    };
    let seed = state.seed.wrapping_sub(1);
    if !run::run_to_result(&mut state, MAX_SIM_FRAMES, true) {
        eprintln!("DEMO FAILED mode={mode} seed={seed} no result in {MAX_SIM_FRAMES} frames");
        return false;
    }
    let (red, blue) = state
        .battle
        .as_ref()
        .map(|b| b.result_metric())
        .unwrap_or((0, 0));
    let ticks = state.ticks;
    let winner = match state.outcome.as_ref().and_then(|o| o.winner) {
        Some(TeamId::Red) => "RED",
        Some(TeamId::Blue) => "BLUE",
        None => "DRAW",
    };
    let points = state.outcome.as_ref().map(|o| o.series.len()).unwrap_or(0);
    let laid_out = layout_result(state);
    println!(
        "DEMO mode={mode} seed={seed} winner={winner} red={red} blue={blue} ticks={ticks} \
         series_points={points} frames={RESULT_FRAMES} result_frame={laid_out}"
    );
    laid_out
}

/// Lays the result screen out headless for [`RESULT_FRAMES`] frames; true when it drew.
fn layout_result(state: AppState) -> bool {
    let mut rt = rune::Runtime::new(state, app::view, (W, H), rune::Env::default());
    for i in 0..RESULT_FRAMES {
        rt.frame(1.0 / 60.0 * f64::from(i + 1));
    }
    let rows = rt.elements();
    let has = |key: &str| rows.iter().any(|e| e.key.as_deref() == Some(key));
    let winner = rows
        .iter()
        .find(|e| e.key.as_deref() == Some("winner"))
        .and_then(|e| e.text.clone().or_else(|| e.label.clone()))
        .unwrap_or_default();
    has("result") && has("chart") && !winner.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_layout_gate_really_fails_an_unfinished_battle() {
        // An editor/empty state has no result screen, so the gate must refuse it.
        assert!(!layout_result(AppState::new()));
    }

    #[test]
    fn a_finished_normal_battle_passes_the_gate() {
        let mut state = AppState::headless();
        state
            .editor
            .drawing
            .strokes
            .push(app::stroke(0, 200.0, 420.0, 320.0));
        state
            .editor
            .drawing
            .strokes
            .push(app::stroke(0, 860.0, 1080.0, 320.0));
        state.start_battle();
        assert!(run::run_to_result(&mut state, MAX_SIM_FRAMES, true));
        assert!(layout_result(state));
    }

    #[test]
    fn both_modes_complete() {
        assert!(one_battle(false));
        assert!(one_battle(true));
    }
}
