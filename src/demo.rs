//! The headless proof path: no window, no GPU surface, no focus.
//!
//! `--demo` seeds a drawing on both sides of the midline, runs the sim to a result, lays the
//! result screen out through Rune's headless runtime for a few settled frames, prints what it
//! found, and exits non-zero if no battle finished or the result frame did not draw.
//!
//! `--demo-window` builds the same seeded battle but keeps the real window open on it, so a
//! capture of the running app shows the battlefield; `--demo-window=result` runs it to the end
//! first and holds the result screen instead. Neither takes key or pointer input.

use crate::app::{self, AppState};
use crate::run;
use crate::sim::battle::Mode;
use crate::types::Screen;
use crate::ui::result::TeamId;
use crate::{H, W};

/// The title every Battle Draw window opens with.
pub const WINDOW_TITLE: &str = "Battle Draw";
/// The logical size every Battle Draw window opens at: the canvas the chrome is laid out for.
pub const WINDOW_SIZE: (f32, f32) = (W, H);

/// What the command line asks for: the normal app, the headless demo, or the demo kept
/// open in a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launch {
    /// No demo flag: the ordinary app.
    Normal,
    /// `--demo`: the seeded battles run headless, print their lines and exit.
    Demo,
    /// `--demo-play`: the UI journey driven by real pointer and key events, headless.
    Play,
    /// `--demo-window[=result]`: the same seeded battle, kept open in the real window.
    DemoWindow(DemoScreen),
}

/// The screen a `--demo-window` run holds on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DemoScreen {
    /// The battlefield, with the window's own poll running the sim.
    Battle,
    /// The result screen, reached by running the same battle to its end first.
    Result,
}

impl DemoScreen {
    /// The app screen this window demo holds, as `Launch::window_screen` selects it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn screen(self) -> Screen {
        match self {
            DemoScreen::Battle => Screen::Battle,
            DemoScreen::Result => Screen::Result,
        }
    }
}

impl Launch {
    /// The demo flags in an argument list (the program name already skipped). Exact
    /// matches only, so a near miss stays the normal app instead of opening another
    /// screen silently; when several are given, the last one wins.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Self {
        let mut launch = Launch::Normal;
        for arg in args {
            launch = match arg.as_str() {
                "--demo" => Launch::Demo,
                "--demo-play" => Launch::Play,
                "--demo-window" => Launch::DemoWindow(DemoScreen::Battle),
                "--demo-window=result" => Launch::DemoWindow(DemoScreen::Result),
                _ => launch,
            };
        }
        launch
    }

    /// The screen a window demo holds, or `None` when this launch opens no demo window.
    pub fn window_screen(self) -> Option<DemoScreen> {
        match self {
            Launch::DemoWindow(screen) => Some(screen),
            _ => None,
        }
    }
}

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

/// `--demo-play`: the full UI journey driven by real pointer and key events through
/// the actual app runtime, headless. Prints every stage's frame count and exits 0;
/// an assertion in the journey fails the process instead.
pub fn run_play() -> i32 {
    let mut rt = crate::dev::e2e_support::app(AppState::headless());
    let p = crate::dev::play::play(&mut rt);
    for s in &p.stages {
        println!("PLAY stage={} frames={}", s.name, s.frames);
    }
    let screens: Vec<String> = p.screens.iter().map(|s| format!("{s:?}")).collect();
    println!(
        "PLAY ok frames={} screens={} battle_frames={} rematch_frames={} battle_draw={} \
         result_draw={} chip_clicked={} selected={} team={} kept={} cleared={} closed={}",
        p.frames(),
        screens.join(","),
        p.battle_frames,
        p.rematch_frames,
        p.battle_drew,
        p.result_drew,
        p.chip_clicked,
        p.selected_after_chip,
        p.team_after_toggle,
        p.kept_by_team,
        p.cleared_by_clear,
        p.closed_to_editor,
    );
    0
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
    let mut state = demo_state(teams);
    let mode = match state.battle.as_ref().map(|b| &b.mode) {
        Some(Mode::Team) => "team",
        _ => "normal",
    };
    let seed = state.seed.wrapping_sub(1);
    // 2026-12-16: the bundle's `watchRound` is team-only (`c3e6031.pretty.js:10446`),
    // so a normal demo battle proves it keeps running instead of reaching a result.
    if !teams {
        let reached = run::run_to_result(&mut state, 60 * 10, true);
        let stays = !reached && state.screen == Screen::Battle;
        eprintln!(
            "DEMO mode=normal seed={seed} stays in battle (no result in 10 s, as in the bundle)"
        );
        return stays;
    }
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
    let rows = layout_rows(state);
    let laid_out = rows.as_deref().is_some_and(crate::demo_rows::has_result);
    if let Some(r) = rows.as_deref() {
        crate::demo_rows::print(r);
    }
    println!(
        "DEMO mode={mode} seed={seed} winner={winner} red={red} blue={blue} ticks={ticks} \
         series_points={points} frames={RESULT_FRAMES} result_frame={laid_out}"
    );
    laid_out
}

/// The battle `--demo` fights and `--demo-window` shows: two blocks a side, soldiers in
/// front, snipers behind, where a player would draw, seeded by the app's own seed. A wall
/// and a tree sit in the same field off the unit lanes (brushes 22 and 28), so a capture
/// checks their scale as well as the units'. The Sniper rows sit within sight range of
/// each other (2026-12-23): the bundle's targetless Idle fallthrough no longer advances
/// them on the enemy centroid, so the two ranks must see each other to finish the team round.
fn demo_state(teams: bool) -> AppState {
    let mut state = AppState::headless();
    state.editor.team_battle = teams;
    for (brush, x0, x1, y) in [
        (0u32, 200.0f32, 420.0f32, 320.0f32),
        (0, 860.0, 1080.0, 320.0),
        (2, 360.0, 500.0, 430.0),
        (2, 700.0, 840.0, 430.0),
        (22, 380.0, 560.0, 200.0),
        (28, 40.0, 160.0, 620.0),
    ] {
        state
            .editor
            .drawing
            .strokes
            .push(app::stroke(brush, x0, x1, y));
    }
    state.start_battle();
    state
}

/// The state a `--demo-window` run opens on: the same seeded battle as [`one_battle`],
/// left on the battle screen for the window's own poll to run, or run to its result
/// first and held there.
pub fn window_state(screen: DemoScreen) -> AppState {
    // 2026-12-16: the result screen needs a team round; a normal round no
    // longer declares a winner (`c3e6031.pretty.js:10446`).
    let mut state = demo_state(screen == DemoScreen::Result);
    if screen == DemoScreen::Result && !run::run_to_result(&mut state, MAX_SIM_FRAMES, true) {
        eprintln!("DEMO-WINDOW no result in {MAX_SIM_FRAMES} frames; holding the last frame");
    }
    // The window brings its own clock: the headless run's timestamps would otherwise
    // make the first frame's delta negative.
    state.last_time = None;
    state
}

/// Lays the result screen out headless for [`RESULT_FRAMES`] frames; true when it drew.
fn layout_result(state: AppState) -> bool {
    layout_rows(state)
        .as_deref()
        .is_some_and(crate::demo_rows::has_result)
}

/// The laid-out elements themselves, or `None` when the state draws no result screen.
fn layout_rows(state: AppState) -> Option<Vec<rune::ElementInfo>> {
    state.outcome.as_ref()?;
    let mut rt = rune::Runtime::new(state, app::view, (W, H), rune::Env::default());
    for i in 0..RESULT_FRAMES {
        rt.frame(1.0 / 60.0 * f64::from(i + 1));
    }
    Some(rt.elements())
}

/// Which frame of the Giant's real, ticked swing a capture holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GiantSwingPose {
    /// The strike's first tick: `stance.attack == 1`, club overhead.
    Overhead,
    /// Five ticks into the 0.6 s pose: the club is on its way down.
    Smash,
    /// The pose finished and cooldown long: the club is back at rest.
    Rest,
}

/// Which channel extreme of the Dragon's own pose a capture holds. The channels come from the
/// sim's `dragon::pose`, not from setting the draw pose by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragonPoseKind {
    /// Halfway through the 0.9 s kick: `tail = 0.5`, the tail's `tswing` peak.
    Kick,
    /// Airborne and biting a target below: `jaws = 0.8` and a full `head` turn.
    Bite,
}

/// The states a headless `--snap` run can render, selected by `--snap-state=...`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapState {
    Paused,
    Stats,
    Team,
    TeamPaused,
    Drawn,
    PausedEditor,
    TerrainEditor,
    TerrainField,
    MovedPalette,
    Cursor,
    CursorMax,
    CursorWall,
    Result,
    ResultHover,
    CountsEight,
    CountsEightExpanded,
    TeamMany,
    TeamManyExpanded,
    RunningBattle,
    Bestiary,
    KitField,
    AudioError,
    PaletteArmy,
    PaletteAnimals,
    PaletteMythical,
    PaletteTerrain,
    RisenBeasts,
    SkeletonBoar,
    GiantSwingOverhead,
    GiantSwingSmash,
    GiantSwingRest,
    DragonKick,
    DragonBite,
}

/// The single source of truth for `--snap-state`: name and state in one table, so
/// the parser, the valid-name list and the refusal message cannot drift apart.
pub const SNAP_STATE_TABLE: &[(&str, SnapState)] = &[
    ("paused", SnapState::Paused),
    ("stats", SnapState::Stats),
    ("team", SnapState::Team),
    ("team-paused", SnapState::TeamPaused),
    ("drawn", SnapState::Drawn),
    ("paused-editor", SnapState::PausedEditor),
    ("terrain-editor", SnapState::TerrainEditor),
    ("terrain-field", SnapState::TerrainField),
    ("moved-palette", SnapState::MovedPalette),
    ("cursor", SnapState::Cursor),
    ("cursor-max", SnapState::CursorMax),
    ("cursor-wall", SnapState::CursorWall),
    ("result", SnapState::Result),
    ("result-hover", SnapState::ResultHover),
    ("counts-eight", SnapState::CountsEight),
    ("counts-eight-expanded", SnapState::CountsEightExpanded),
    ("team-many", SnapState::TeamMany),
    ("team-many-expanded", SnapState::TeamManyExpanded),
    ("running-battle", SnapState::RunningBattle),
    ("bestiary", SnapState::Bestiary),
    ("kit-field", SnapState::KitField),
    ("audio-error", SnapState::AudioError),
    ("palette-army", SnapState::PaletteArmy),
    ("palette-animals", SnapState::PaletteAnimals),
    ("palette-mythical", SnapState::PaletteMythical),
    ("palette-terrain", SnapState::PaletteTerrain),
    ("risen-beasts", SnapState::RisenBeasts),
    ("skeleton-boar", SnapState::SkeletonBoar),
    ("giant-swing-overhead", SnapState::GiantSwingOverhead),
    ("giant-swing-smash", SnapState::GiantSwingSmash),
    ("giant-swing-rest", SnapState::GiantSwingRest),
    ("dragon-kick", SnapState::DragonKick),
    ("dragon-bite", SnapState::DragonBite),
];

impl SnapState {
    #[allow(clippy::should_implement_trait)] // Callers and tests depend on the Option; a FromStr would change every call site.
    pub fn from_str(s: &str) -> Option<Self> {
        SNAP_STATE_TABLE
            .iter()
            .find(|(name, _)| *name == s)
            .map(|(_, state)| *state)
    }

    /// The `--snap-state` table itself: name and state in one place. Tests read
    /// the names from here, so the list and the parser share one source.
    pub fn valid_names() -> &'static [(&'static str, SnapState)] {
        SNAP_STATE_TABLE
    }

    /// Parse a `--snap-state` value, returning a message naming the bad value and
    /// listing every valid name when it is not recognised. No fuzzy matching: an
    /// empty, differently-cased or differently-punctuated value is refused too.
    pub fn parse_result(s: &str) -> Result<Self, String> {
        Self::from_str(s).ok_or_else(|| {
            format!(
                "battle-draw: unknown --snap-state value {:?}; valid states: {}",
                s,
                SNAP_STATE_TABLE
                    .iter()
                    .map(|(name, _)| *name)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
    }
}

pub fn snap_state(state: SnapState) -> AppState {
    match state {
        SnapState::Paused => {
            let mut s = demo_state(false);
            s.paused = true;
            s
        }
        SnapState::Stats => {
            let mut s = demo_state(false);
            s.editor.debug_stats.toggle();
            s
        }
        SnapState::Team => demo_state(true),
        SnapState::TeamPaused => {
            let mut s = AppState::headless();
            scene_team_paused(&mut s);
            s
        }
        SnapState::Drawn => {
            let mut s = AppState::headless();
            for (brush, x0, x1, y) in [
                (0u32, 200.0f32, 420.0f32, 320.0f32),
                (0, 860.0, 1080.0, 320.0),
                (2, 240.0, 380.0, 430.0),
                (2, 900.0, 1040.0, 430.0),
            ] {
                // Record through history, as a real drag commit does, so the drawn
                // scene's undo button reads live instead of disabled.
                let e = &mut s.editor;
                e.history
                    .push(&mut e.drawing, app::stroke(brush, x0, x1, y));
            }
            s
        }
        SnapState::PausedEditor => {
            let mut s = AppState::headless();
            s.paused = true;
            s
        }
        SnapState::TerrainEditor => {
            let mut s = AppState::headless();
            for (i, brush) in (22u32..=28).enumerate() {
                let y = 120.0 + i as f32 * 80.0;
                s.editor
                    .drawing
                    .strokes
                    .push(app::stroke(brush, 200.0, 900.0, y));
            }
            s
        }
        SnapState::TerrainField => {
            let mut s = AppState::headless();
            for (i, brush) in (22u32..=28).enumerate() {
                let y = 120.0 + i as f32 * 80.0;
                s.editor
                    .drawing
                    .strokes
                    .push(app::stroke(brush, 200.0, 900.0, y));
            }
            s.start_battle();
            s.paused = true;
            s
        }
        SnapState::MovedPalette => {
            let mut s = AppState::headless();
            s.editor
                .drawing
                .strokes
                .push(app::stroke(0, 200.0, 420.0, 320.0));
            s.editor.palette_pos = Some((820.0, 90.0));
            s
        }
        SnapState::Cursor => {
            let mut s = AppState::headless();
            scene_cursor(&mut s);
            s
        }
        SnapState::CursorMax => {
            let mut s = AppState::headless();
            scene_cursor_max(&mut s);
            s
        }
        SnapState::CursorWall => {
            let mut s = AppState::headless();
            scene_cursor_wall(&mut s);
            s
        }
        SnapState::Result => {
            let mut s = AppState::headless();
            scene_result(&mut s);
            s
        }
        SnapState::ResultHover => {
            let mut s = AppState::headless();
            scene_result_hover(&mut s);
            s
        }
        SnapState::CountsEight => {
            let mut s = AppState::headless();
            scene_counts_eight(&mut s);
            s
        }
        SnapState::CountsEightExpanded => {
            let mut s = AppState::headless();
            scene_counts_eight_expanded(&mut s);
            s
        }
        SnapState::TeamMany => {
            let mut s = AppState::headless();
            scene_team_many(&mut s);
            s
        }
        SnapState::TeamManyExpanded => {
            let mut s = AppState::headless();
            scene_team_many_expanded(&mut s);
            s
        }
        SnapState::RunningBattle => {
            let mut s = AppState::headless();
            scene_running_battle(&mut s);
            s
        }
        SnapState::Bestiary => {
            let mut s = AppState::headless();
            scene_bestiary(&mut s);
            s
        }
        SnapState::KitField => {
            let mut s = AppState::headless();
            scene_kit_field(&mut s);
            s
        }
        SnapState::AudioError => {
            // A device no machine has: `open` runs the real failure path a player's
            // launch calls, rather than painting `audio_error` by hand. Capture-only.
            let mut s = AppState::headless();
            let audio = crate::audio::Engine::new_muted_device(true, s.muted, Some("__none__"));
            s.audio_error = audio.audio_error().map(str::to_string);
            s.audio = audio;
            s
        }
        SnapState::PaletteArmy => {
            let mut s = AppState::headless();
            scene_palette_army(&mut s);
            s
        }
        SnapState::PaletteAnimals => {
            let mut s = AppState::headless();
            scene_palette_animals(&mut s);
            s
        }
        SnapState::PaletteMythical => {
            let mut s = AppState::headless();
            scene_palette_mythical(&mut s);
            s
        }
        SnapState::PaletteTerrain => {
            let mut s = AppState::headless();
            scene_palette_terrain(&mut s);
            s
        }
        SnapState::RisenBeasts => {
            let mut s = AppState::headless();
            scene_risen_beasts(&mut s);
            s
        }
        SnapState::SkeletonBoar => {
            let mut s = AppState::headless();
            scene_skeleton_boar(&mut s);
            s
        }
        SnapState::GiantSwingOverhead => {
            let mut s = AppState::headless();
            scene_giant_swing(&mut s, GiantSwingPose::Overhead);
            s
        }
        SnapState::GiantSwingSmash => {
            let mut s = AppState::headless();
            scene_giant_swing(&mut s, GiantSwingPose::Smash);
            s
        }
        SnapState::GiantSwingRest => {
            let mut s = AppState::headless();
            scene_giant_swing(&mut s, GiantSwingPose::Rest);
            s
        }
        SnapState::DragonKick => {
            let mut s = AppState::headless();
            scene_dragon_pose(&mut s, DragonPoseKind::Kick);
            s
        }
        SnapState::DragonBite => {
            let mut s = AppState::headless();
            scene_dragon_pose(&mut s, DragonPoseKind::Bite);
            s
        }
    }
}

pub fn snap_state_from_str(s: &str) -> Option<AppState> {
    SnapState::from_str(s).map(snap_state)
}

pub fn capture_state(state: SnapState) -> AppState {
    snap_state(state)
}

pub fn state_for_snap(state: SnapState) -> AppState {
    snap_state(state)
}

/// An editor on one palette tab, empty canvas, so a capture reads that tab's chips alone.
fn scene_palette(s: &mut AppState, tab: usize) {
    s.editor.open_tab(tab);
}

pub fn scene_palette_army(s: &mut AppState) {
    scene_palette(s, 0);
}

pub fn scene_palette_animals(s: &mut AppState) {
    scene_palette(s, 1);
}

pub fn scene_palette_mythical(s: &mut AppState) {
    scene_palette(s, 2);
}

pub fn scene_palette_terrain(s: &mut AppState) {
    scene_palette(s, 3);
}

pub fn scene_audio_error(s: &mut AppState) {
    // Capture-only: ask for a device no machine has so `audio::device::open`
    // returns the real `Err` a player's launch would get. Never a user path.
    let audio = crate::audio::Engine::new_muted_device(true, s.muted, Some("__none__"));
    s.audio_error = audio.audio_error().map(str::to_string);
    s.audio = audio;
}

pub fn scene_paused(s: &mut AppState) {
    s.editor.team_battle = false;
    for (brush, x0, x1, y) in [
        (0u32, 200.0f32, 420.0f32, 320.0f32),
        (0, 860.0, 1080.0, 320.0),
        (2, 240.0, 380.0, 430.0),
        (2, 900.0, 1040.0, 430.0),
        (22, 380.0, 560.0, 200.0),
        (28, 40.0, 160.0, 620.0),
    ] {
        s.editor.drawing.strokes.push(app::stroke(brush, x0, x1, y));
    }
    s.start_battle();
    s.paused = true;
}

/// Backing scale Rune's `--snap` capture renders at: the PNG is 2560x1440 for the
/// 1280x720 canvas, and shape tessellation (hence the instance count) follows device
/// pixels, so a scale-1 pre-render counts a different frame from the capture's.
const SNAP_CAPTURE_SCALE: f32 = 2.0;

pub fn scene_stats(s: &mut AppState) {
    scene_paused(s);
    s.paused = false;
    if !s.editor.debug_stats.open() {
        s.editor.debug_stats.toggle();
    }
    // Rune's `--snap` path renders a single frame, so `on_frame_drawn` (which
    // fires after that frame) never gets a chance to populate `Stats.drawn`
    // before the `#stats` block is laid out. Pre-render this same state first,
    // with the block already open, at the capture's scale and viewport.
    // A frame prints the count recorded before it, so a single pre-render is stale by
    // the block's own glyphs and by any digit-count step. Render until a frame prints
    // exactly the instances it drew: that converged frame is the frame the capture
    // draws from the returned state, so its figure is the capture frame's own. Each
    // round is a fresh runtime: re-framing one runtime does not re-run its view for a
    // `Cell` change, so its cached instances would fake an early convergence.
    let mut state = std::mem::take(s);
    for _ in 0..8 {
        let mut rt = rune::Runtime::new(
            std::mem::take(&mut state),
            app::view,
            (crate::W, crate::H),
            rune::Env::new(true, SNAP_CAPTURE_SCALE),
        );
        rt.frame(1.0 / 60.0);
        let n = rt.instances.len();
        state = rt.state;
        if state.editor.debug_stats.drawn() == n {
            break;
        }
        state.editor.debug_stats.record_drawn(n);
    }
    *s = state;
}

pub fn scene_drawn(s: &mut AppState) {
    for (brush, x0, x1, y) in [
        (0u32, 200.0f32, 420.0f32, 320.0f32),
        (0, 860.0, 1080.0, 320.0),
        (2, 240.0, 380.0, 430.0),
        (2, 900.0, 1040.0, 430.0),
    ] {
        // Through the history, not straight into the drawing: the capture path relaunches as
        // `--scene drawn`, and a scene that pushes strokes directly leaves `can_undo()` false,
        // so the editor's undo button paints disabled over a drawing that has four strokes.
        let stroke = app::stroke(brush, x0, x1, y);
        s.editor.history.push(&mut s.editor.drawing, stroke);
    }
}

pub fn scene_terrain_editor(s: &mut AppState) {
    for (i, brush) in (22u32..=28).enumerate() {
        let y = 120.0 + i as f32 * 80.0;
        s.editor
            .drawing
            .strokes
            .push(app::stroke(brush, 200.0, 900.0, y));
    }
}

pub fn scene_terrain_field(s: &mut AppState) {
    scene_terrain_editor(s);
    s.start_battle();
    s.paused = true;
}

pub fn scene_paused_editor(s: &mut AppState) {
    s.paused = true;
}

pub fn scene_moved_palette(s: &mut AppState) {
    s.editor
        .drawing
        .strokes
        .push(app::stroke(0, 200.0, 420.0, 320.0));
    s.editor.palette_pos = Some((820.0, 90.0));
}

pub fn scene_team(s: &mut AppState) {
    s.editor.team_battle = true;
    push_demo_drawing(s);
    s.start_battle();
}

/// A team round underway, then paused: the seeded team scene released with
/// `start_round`, ticked three seconds so both blocks advance and face each
/// other, then held. The busiest battle chrome there is — pill at its team
/// offset, midline, both labels, counts — in one capture.
pub fn scene_team_paused(s: &mut AppState) {
    scene_team(s);
    s.start_round();
    if let Some(b) = s.battle.as_mut() {
        for _ in 0..3 * 60 {
            if b.done {
                break;
            }
            b.tick(1.0 / 60.0);
            s.ticks += 1;
        }
    }
    s.paused = true;
}

/// The seeded two-block drawing the demo fights: soldiers in front, snipers behind (within
/// sight range so targetless Idle Snipers still meet, 2026-12-23), a wall and a tree off the lanes.
fn push_demo_drawing(s: &mut AppState) {
    for (brush, x0, x1, y) in [
        (0u32, 200.0f32, 420.0f32, 320.0f32),
        (0, 860.0, 1080.0, 320.0),
        (2, 360.0, 500.0, 430.0),
        (2, 700.0, 840.0, 430.0),
        (22, 380.0, 560.0, 200.0),
        (28, 40.0, 160.0, 620.0),
    ] {
        s.editor.drawing.strokes.push(app::stroke(brush, x0, x1, y));
    }
}

/// A round played to its end, held on the result screen. The same battle `--demo` runs
/// headless, so the capture is the card a player sees after that fight.
pub fn scene_result(s: &mut AppState) {
    push_demo_drawing(s);
    // 2026-12-16: a normal round can no longer produce a result
    // (`c3e6031.pretty.js:10446`), so the scene selects teams before Start.
    s.editor.team_battle = true;
    s.start_battle();
    if !run::run_to_result(s, MAX_SIM_FRAMES, true) {
        eprintln!("SCENE result: no outcome in {MAX_SIM_FRAMES} frames");
    }
}

/// The result screen with the pointer over the middle of the chart. `scene_hover` puts the
/// pointer at the plot's shown centre, which the plot's own pointer handler turns into the
/// nearest sample, exactly as a real hover does.
pub fn scene_result_hover(s: &mut AppState) {
    scene_result(s);
    rune::scene_hover("report-hover-zone");
}

/// Eight unit types on the Army tab, so the counts panel has a surplus row and its
/// `+N more` control is drawn folded.
pub fn scene_counts_eight(s: &mut AppState) {
    crate::battle::hud::set_expanded(false);
    push_eight_brushes(s);
}

/// The same eight types with the counts panel unfolded, so `Show less` and the full list
/// can be photographed.
pub fn scene_counts_eight_expanded(s: &mut AppState) {
    crate::battle::hud::set_expanded(true);
    push_eight_brushes(s);
}

fn push_eight_brushes(s: &mut AppState) {
    for brush in 0..8u32 {
        let y = 260.0 + brush as f32 * 24.0;
        let mut st = app::stroke(brush, 120.0, 520.0, y);
        st.width = 20.0;
        s.editor.drawing.strokes.push(st);
    }
}

/// A team round with more distinct brushes per side than MAX_ROWS, so the team counts
/// panel folds and can be captured in both states. Reuses the team setup.
pub fn scene_team_many(s: &mut AppState) {
    crate::battle::hud::set_expanded(false);
    s.editor.team_battle = true;
    push_team_many_brushes(s);
    s.start_battle();
    s.start_round();
    if let Some(b) = s.battle.as_mut() {
        for _ in 0..3 * 60 {
            if b.done {
                break;
            }
            b.tick(1.0 / 60.0);
            s.ticks += 1;
        }
    }
    s.paused = true;
}

pub fn scene_team_many_expanded(s: &mut AppState) {
    crate::battle::hud::set_expanded(true);
    s.editor.team_battle = true;
    push_team_many_brushes(s);
    s.start_battle();
    s.start_round();
    if let Some(b) = s.battle.as_mut() {
        for _ in 0..3 * 60 {
            if b.done {
                break;
            }
            b.tick(1.0 / 60.0);
            s.ticks += 1;
        }
    }
    s.paused = true;
}

fn push_team_many_brushes(s: &mut AppState) {
    for brush in 0..8u32 {
        let y = 260.0 + brush as f32 * 24.0;
        let mut st = app::stroke(brush, 120.0, 520.0, y);
        st.width = 20.0;
        s.editor.drawing.strokes.push(st);
        let mut st = app::stroke(brush, 760.0, 1160.0, y);
        st.width = 20.0;
        s.editor.drawing.strokes.push(st);
    }
}

/// A normal round underway: the seeded battle ticked for a few seconds without a renderer,
/// then left running. Seven seconds is mid-round: both blocks are advancing and trading
/// shots, with the first deaths behind them.
pub fn scene_running_battle(s: &mut AppState) {
    push_demo_drawing(s);
    s.start_battle();
    let ticks = 7 * 60;
    if let Some(b) = s.battle.as_mut() {
        for _ in 0..ticks {
            if b.done {
                break;
            }
            b.tick(1.0 / 60.0);
            s.ticks += 1;
        }
    }
}

/// One brush of every category on each side of the midline, so a capture checks
/// every family's field scale at once: per side Dragon (20, Mythical, wide),
/// Cavalry (6, Army, wide), Alligator (12, Animals, wide), Zombie (16, Mythical)
/// and Soldier (0, Army), plus a Wall (22) and a Tree (28) off the unit lanes.
/// The pair is mirrored, so the merged counts panel carries one row per unit
/// brush (five, inside its fold limit). Ticked three seconds so the units have
/// moved and posed, then held paused; nothing is in contact yet, so every brush
/// fielded is still alive and readable, the Dragon at rest with its wing folded.
pub fn scene_bestiary(s: &mut AppState) {
    crate::battle::hud::set_expanded(false);
    for (brush, len, y) in [
        (20u32, 105.0f32, 165.0f32),
        (6, 80.0, 260.0),
        (12, 75.0, 355.0),
        (16, 85.0, 450.0),
        (0, 85.0, 545.0),
    ] {
        // The right side is drawn right-to-left, toward the midline, so its
        // stamps face the enemy and both forces advance inside three seconds;
        // drawn left-to-right they spend that time turning around.
        for (x0, x1) in [(70.0f32, 70.0 + len), (1210.0, 1210.0 - len)] {
            s.editor.drawing.strokes.push(app::stroke(brush, x0, x1, y));
        }
    }
    for (brush, x0, x1, y) in [
        (22u32, 70.0f32, 190.0f32, 85.0f32),
        (22, 1090.0, 1210.0, 85.0),
        (28, 250.0, 370.0, 640.0),
        (28, 910.0, 1030.0, 640.0),
    ] {
        s.editor.drawing.strokes.push(app::stroke(brush, x0, x1, y));
    }
    s.start_battle();
    if let Some(b) = s.battle.as_mut() {
        for _ in 0..3 * 60 {
            if b.done {
                break;
            }
            b.tick(1.0 / 60.0);
            s.ticks += 1;
        }
    }
    s.paused = true;
}

/// The four transcribed kit brushes on the field, a sibling of [`scene_bestiary`]:
/// Grenadier (4), Ninja (7), Mage (18) and Necromancer (21), three a side in mirrored
/// lanes so each weapon is judged on its own cluster, facing the enemy. A sibling rather
/// than four more bestiary lanes because the merged counts panel folds past seven rows
/// (`MAX_ROWS`), which would hide brushes instead of showing them; four rows stay legible.
/// Ticked two seconds so the movers have advanced and posed, then held paused; the
/// starting gap keeps every brush alive and out of contact, and the Necromancer, which
/// idles with no corpse to raise, stays at its stamp facing the enemy.
pub fn scene_kit_field(s: &mut AppState) {
    crate::battle::hud::set_expanded(false);
    for (brush, y) in [(4u32, 170.0f32), (7, 275.0), (18, 380.0), (21, 485.0)] {
        // Forty points at brush width 12 stamps three units a side at these brushes'
        // spacing, and the right side is drawn right-to-left so it faces the midline.
        for (x0, x1) in [(70.0f32, 110.0f32), (1210.0, 1170.0)] {
            s.editor.drawing.strokes.push(app::stroke(brush, x0, x1, y));
        }
    }
    s.start_battle();
    // Two seconds, not the bestiary's three: a Ninja at run speed covers the starting
    // gap in three and is brawling at the midline by then, weapons buried in the pile.
    if let Some(b) = s.battle.as_mut() {
        for _ in 0..2 * 60 {
            if b.done {
                break;
            }
            b.tick(1.0 / 60.0);
            s.ticks += 1;
        }
    }
    s.paused = true;
}

/// Necromancers on both sides, a Rat, a Boar and a Giant on the right, Giants on the left, a
/// Mage on the left, and a live Boar lane along the bottom edge for comparison. A held team
/// round is released with [`AppState::start_round`], then ticked up to sixty seconds: the left
/// Giants kill the right bodies, and a Necromancer raises those corpses as undead skeletal
/// bodies, clustered round the middle. Nothing sets `undead` by hand; the raise comes from the
/// sim's own brain. Boars keep their own brushes on the raise (`He(..., !0)`) and the Giant takes
/// the Zombie brush, both at the corpse's radius, so the scene shows the sim's real mapping, not
/// a painted stand-in. Since the 2026-12-16 colony/flock/wetAt/alarm-foe fix the Rat stays
/// alive, so no Rat corpse is raised here; the keep-body proof is the Boar. Added 2026-12-23: a
/// left Mage, because the exact Necromancer lurk conceal (`lurk: 60`, `c3:18344`) kept both
/// teams' Necromancers unseen forever and no side could finish the other; the Mage declares
/// `seesLurkers` (`:19169`), so it finds and kills the hidden Necromancers and the real round
/// reaches its result with the raises intact.
pub fn scene_risen_beasts(s: &mut AppState) {
    crate::battle::hud::set_expanded(false);
    s.editor.team_battle = true;
    for (brush, x0, x1, y) in [
        (21u32, 280.0f32, 320.0f32, 300.0f32),
        (19, 430.0, 470.0, 280.0),
        (19, 430.0, 470.0, 300.0),
        (19, 430.0, 470.0, 320.0),
        (8, 100.0, 140.0, 660.0),
        (18, 200.0, 240.0, 500.0),
        (9, 610.0, 630.0, 300.0),
        (8, 660.0, 690.0, 310.0),
        (19, 640.0, 660.0, 300.0),
        (21, 890.0, 910.0, 300.0),
    ] {
        s.editor.drawing.strokes.push(app::stroke(brush, x0, x1, y));
    }
    s.start_battle();
    s.start_round();
    if let Some(b) = s.battle.as_mut() {
        // Re-timed 2026-12-16 for the AI sight/reach fix: the shorter weapon
        // reach and the `F()` stop gate changed the exchange, so no Boar corpse
        // was raised by the old 30 s cut. 60 s keeps the same real team round
        // and the documented keep-its-body raise on screen. The later
        // colony/flock/wetAt/alarm-foe fix changed the exchange again, so the
        // cut is not what decides the raise; no number was fudged. 2026-12-23:
        // with the Mage in the field the round now finishes on its own at 2725
        // ticks, after both the Boar and the Giant raise.
        for _ in 0..60 * 60 {
            if b.done {
                break;
            }
            b.tick(1.0 / 60.0);
            s.ticks += 1;
        }
    }
    s.paused = true;
}

/// The risen-beasts field played to its end instead of held mid-fight: the same real
/// team round the sim raises a Boar on, run with [`run::run_to_result`] until a winner is
/// declared, so the result card is the one a player sees and the report carries a live
/// `Skeleton Boar` row beside any surviving `Boar`. Nothing is painted by hand; the raise
/// comes from the sim's own Necromancer brain.
pub fn scene_skeleton_boar(s: &mut AppState) {
    scene_risen_beasts(s);
    s.paused = false;
    if !run::run_to_result(s, MAX_SIM_FRAMES, false) {
        eprintln!("SCENE skeleton-boar: no outcome in {MAX_SIM_FRAMES} frames");
    }
}

/// A Giant that has really uprooted a tree and swung at a heavy victim, held at one of
/// three ticks of that swing. Nothing sets the pose channels by hand for the strike: the
/// brain picks the tree, starts the blow and the sim's own `stance.attack` ramp moves the
/// club. Only the rest frame clears the pose after the blow, so the comparison is stable.
pub fn scene_giant_swing(s: &mut AppState, pose: GiantSwingPose) {
    use crate::sim::defs;
    use crate::sim::state;
    use crate::types::{Drawing, Screen, Vec2};
    const DT: f32 = 1.0 / 60.0;

    crate::battle::hud::set_expanded(false);
    let empty = Drawing { strokes: vec![] };
    let mut b = crate::sim::battle::Battle::new_normal(&empty, &empty, s.seed);
    b.started = true;
    let mut giant =
        crate::sim::world::mk_unit(0, 0, defs::index_of("Giant"), Vec2 { x: 420.0, y: 380.0 });
    // Freeze the brain's perception: the scene wants the tree scan and the strike, not
    // a later re-aim. Same fixture the behaviour tests use for the uproot.
    giant.next_think = u64::MAX;
    b.world.units.push(giant);
    // The tree scan fires on a 30-tick cadence under a fixed per-unit hash. Start the
    // clock on the tick whose hash is under the 0.175 gate, so the still is repeatable.
    b.world.tick = 449;
    // Spawn the tree through the production path, from its brush stamp.
    let trees = Drawing {
        strokes: vec![app::stroke(28, 460.0, 520.0, 380.0)],
    };
    b.world.terrains = crate::sim::spawn::spawn_terrain(&trees);
    for _ in 0..1200 {
        b.tick(DT);
        if b.world.units[0].giant.role == 1 {
            break;
        }
    }
    debug_assert_eq!(
        b.world.units[0].giant.role, 1,
        "the Giant never took the tree"
    );

    // A heavy victim just inside the club's reach, engaged as the sim's own test does.
    let reach = b.world.units[0].radius
        + defs::UNIT_DEFS[defs::index_of("Giant")].radius
        + crate::sim::giant_swing::SWING_REACH
        + 3.0;
    let at = Vec2 {
        x: b.world.units[0].pos.x + reach,
        y: b.world.units[0].pos.y,
    };
    let mut victim = crate::sim::world::mk_unit(1, 1, defs::index_of("Giant"), at);
    victim.hp = 1e6;
    victim.max_hp = 1e6;
    victim.stun = 1e9;
    victim.next_think = u64::MAX;
    b.world.units.push(victim);
    {
        let g = &mut b.world.units[0];
        g.state = state::ENGAGE;
        g.state_time = 1.0;
        g.target = Some(1);
        g.react_target = Some(1);
        g.react = 0.0;
        g.facing = 0.0;
        g.cooldown = 0.0;
    }
    for _ in 0..120 {
        b.tick(DT);
        if b.world.units[0].stance.attack > 0.0 {
            break;
        }
    }
    debug_assert!(
        b.world.units[0].stance.attack > 0.0,
        "the Giant never struck"
    );
    match pose {
        GiantSwingPose::Overhead => {}
        GiantSwingPose::Smash => {
            for _ in 0..5 {
                b.tick(DT);
            }
        }
        GiantSwingPose::Rest => {
            for _ in 0..40 {
                b.tick(DT);
            }
            b.world.units[0].cooldown = 2.0;
            b.world.units[0].anim.windup = 0.0;
        }
    }
    s.battle = Some(b);
    s.screen = Screen::Battle;
    s.paused = true;
    s.last_time = None;
}

/// A Dragon held at one of the two pose extremes the shader reaches: the kick's mid-swing tail
/// or the leap bite's full head turn. Nothing sets the draw channels by hand: the sub-state,
/// timer and strike ramp are set on a real unit, and `dragon::pose` publishes what it reads.
pub fn scene_dragon_pose(s: &mut AppState, pose: DragonPoseKind) {
    use crate::sim::defs;
    use crate::sim::dragon;
    use crate::sim::world::mk_unit;
    use crate::types::{Drawing, Screen, Vec2};

    crate::battle::hud::set_expanded(false);
    let empty = Drawing { strokes: vec![] };
    let mut b = crate::sim::battle::Battle::new_normal(&empty, &empty, s.seed);
    b.started = true;
    let mut unit = mk_unit(0, 0, defs::index_of("Dragon"), Vec2 { x: 420.0, y: 380.0 });
    unit.next_think = u64::MAX;
    unit.facing = 0.0;
    unit.wander = 1.0;
    match pose {
        DragonPoseKind::Kick => {
            unit.dragon.phase = dragon::PHASE_KICK;
            // `tail = 1 - (timer - time) / KICK_TIME`: half the kick is the `tswing` peak.
            unit.dragon.timer = b.world.time + 0.5 * dragon::KICK_TIME;
        }
        DragonPoseKind::Bite => {
            unit.target = Some(1);
            unit.stance.attack = 1.0;
            unit.dragon.phase = dragon::PHASE_AIR;
        }
    }
    b.world.units.push(unit);
    if pose == DragonPoseKind::Bite {
        let mut target = mk_unit(1, 1, defs::index_of("Soldier"), Vec2 { x: 420.0, y: 540.0 });
        target.next_think = u64::MAX;
        target.stun = 1e9;
        b.world.units.push(target);
    }
    s.battle = Some(b);
    s.screen = Screen::Battle;
    s.paused = true;
    s.last_time = None;
}

/// A cursor over the empty canvas, so the brush ring renders at the current size
/// and tool without a real pointer. The size and tool come from the state's own
/// `brush_size` / `selected_brush`, which the scene leaves at their defaults.
pub fn scene_cursor(s: &mut AppState) {
    s.editor.cursor = crate::editor::BrushCursor::at(true, 640.0, 360.0);
}

/// The largest brush size, default (non-wall) tool.
pub fn scene_cursor_max(s: &mut AppState) {
    s.editor.brush_size = crate::ui::theme::MAX_BRUSH_SIZE;
    s.editor.cursor = crate::editor::BrushCursor::at(true, 640.0, 360.0);
}

/// The wall tool at the largest brush size, so the ring shows the 0.75 factor. The wall
/// lives on the Terrain tab, so the scene opens that tab and records the pick as a chip
/// press does: with the Army row up, nothing on screen explains the smaller ring.
pub fn scene_cursor_wall(s: &mut AppState) {
    s.editor.brush_size = crate::ui::theme::MAX_BRUSH_SIZE;
    s.editor.selected_brush = 22;
    let tab = s.editor.tab_for_selected();
    s.editor.open_tab(tab);
    // `open_tab` restores that tab's remembered pick; the scene wants the wall itself.
    s.editor.selected_brush = 22;
    s.editor.remember_pick(22);
    s.editor.cursor = crate::editor::BrushCursor::at(true, 640.0, 360.0);
}

#[cfg(test)]
#[path = "demo_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "ring_capture_tests.rs"]
mod ring_capture_tests;

#[cfg(test)]
#[path = "demo_stats_tests.rs"]
mod demo_stats_tests;

#[cfg(test)]
#[path = "team_fold_tests.rs"]
mod team_fold_tests;

#[cfg(test)]
#[path = "snap_state_tests.rs"]
mod snap_state_tests;
