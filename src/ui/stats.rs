//! The `#stats` debug block, toggled by `Backquote`.
//!
//! `onKey` calls `toggleStats()` on `Backquote` (`1ba73cf.js`): the first press fills
//! `<pre id="stats">` from `game.stats()` and refreshes it every 250 ms, the next clears the
//! interval and the block. The block sits at 14/56, mono 11 px in `#8a8a8a`
//! (`1ba73cf.js` `#stats{...}`), and `stats()` prints five lines (`c3e6031.pretty.js:10481-10497`):
//! the loop's frame and tick cost, the units with their per-brush tally, the bullets in flight,
//! then two lines of `sim.stats` counters.
//!
//! This port prints all five lines: the fps/tick, unit and bullet/draw rows here, plus the shots/
//! hits/charges and infected/turned/set-alight rows from the sim's own counters
//! (`c3e6031.pretty.js:10481-10497`). The old "three lines" comment was stale (2026-12-16);
//! `stats_tests.rs` pins the five lines and both trailing prefixes.

use crate::data::BRUSHES;
use crate::sim::battle::Battle;
use rune::{El, Family, col, text};
use std::cell::Cell;

/// `#stats{color:#8a8a8a;font:11px/1.5 ui-monospace,"SF Mono",Menlo,monospace}` (`1ba73cf.js`).
const SIZE: f32 = 11.0;
const X: f32 = 14.0;
const Y: f32 = 56.0;
/// The reference's `1.5` line height at 11 px.
const LINE_H: f32 = SIZE * 1.5;
const FACE: Family = Family::Named("ui-monospace, SF Mono, Menlo");
const INK: &str = "#8a8a8a";

/// The loop metres the block prints, smoothed the way the reference's loop smooths them.
///
/// Extracted `frameMs += 0.05 * (1e3 * dt - frameMs)` (`c3e6031.pretty.js:8723`) and the tick
/// metre beside it (`:8729-8731`), both exponential averages with the same 0.05 weight.
pub struct Stats {
    open: bool,
    frame_ms: f32,
    tick_ms: f32,
    /// Drawn instance count for the most recent frame, recorded by the
    /// `on_frame_drawn` observer in `main.rs` from `Runtime::instances.len()`
    /// (`crates/rune/src/app/observability.rs:76`). This is the reference's
    /// `this.instances` (`c3e6031.pretty.js:10235`). Interior mutability so
    /// the observer, which only sees `&Runtime`, can write it.
    instances: Cell<usize>,
}

impl Default for Stats {
    fn default() -> Self {
        Self::new()
    }
}

impl Stats {
    pub fn new() -> Self {
        Self {
            open: false,
            frame_ms: 16.7,
            tick_ms: 0.0,
            instances: Cell::new(0),
        }
    }

    /// Whether the block is drawn.
    pub fn open(&self) -> bool {
        self.open
    }

    /// Flips the block, as `toggleStats` does.
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// Folds in one frame's delta, in seconds.
    pub fn sample_frame(&mut self, dt: f32) {
        self.frame_ms += 0.05 * (dt * 1e3 - self.frame_ms);
    }

    /// Folds in one tick batch's cost, in milliseconds.
    pub fn sample_tick(&mut self, ms: f32) {
        self.tick_ms += 0.05 * (ms - self.tick_ms);
    }

    pub fn fps(&self) -> f32 {
        1e3 / self.frame_ms.max(0.001)
    }

    /// The smoothed frame cost, for a test that reads the metre directly.
    #[cfg(test)]
    pub fn frame_ms(&self) -> f32 {
        self.frame_ms
    }

    pub fn tick_ms(&self) -> f32 {
        self.tick_ms
    }

    /// Records the number of quads Rune drew for a frame, as reported by the
    /// `on_frame_drawn` observer (`main.rs`), which reaches the app's own
    /// `Stats` through `Runtime::state`.
    pub fn record_drawn(&self, n: usize) {
        self.instances.set(n);
    }

    /// The most recently recorded drawn-instance count.
    pub fn drawn(&self) -> usize {
        self.instances.get()
    }
}

/// Live units per brush id, in catalogue order; empty brushes are dropped.
fn tallies(battle: &Battle) -> Vec<(usize, u32)> {
    let mut out: Vec<(usize, u32)> = Vec::new();
    for b in BRUSHES.iter() {
        let id = b.id.0 as usize;
        let n = battle
            .world
            .units
            .iter()
            .filter(|u| u.alive && u.def == id)
            .count() as u32;
        if n > 0 {
            out.push((id, n));
        }
    }
    out
}

/// The block's lines, in the reference's order. `units 0 ()` still prints, as it does there.
pub fn lines(battle: &Battle, stats: &Stats) -> Vec<String> {
    let alive = battle.world.units.iter().filter(|u| u.alive).count();
    let bullets = battle.world.projectiles.iter().filter(|p| p.alive).count();
    // `draw` is Rune's drawn-instance count for the frame
    // (`this.instances`, `c3e6031.pretty.js:10235`), recorded by the
    // `on_frame_drawn` observer in `main.rs` from `Runtime::instances.len()`.
    let drawn = stats.drawn();
    let sc = &battle.world.stats;
    let names: Vec<String> = tallies(battle)
        .into_iter()
        .map(|(id, n)| format!("{}s {n}", BRUSHES[id].name.to_lowercase()))
        .collect();
    vec![
        format!(
            "{} fps  tick {:.2} ms",
            stats.fps().round(),
            stats.tick_ms()
        ),
        format!("units {alive}  ({})", names.join("  ")),
        format!("bullets {bullets}  draw {drawn}"),
        format!(
            "shots {}  hits {}  charges landed {}",
            sc.shots, sc.hits, sc.impacts
        ),
        format!(
            "infected {}  turned {}  set alight {}",
            sc.infections, sc.turned, sc.ignitions
        ),
    ]
}

/// The block itself: one monospace line per row, at the reference's 14/56.
pub fn block(stats: &Stats, battle: &Battle, viewport: (f32, f32)) -> El {
    let mut root = col()
        .key("stats")
        .role("status")
        .label("Debug stats")
        .absolute(X, Y)
        .w((viewport.0 - 2.0 * X).max(1.0));
    for (i, line) in lines(battle, stats).into_iter().enumerate() {
        root = root.child(
            text(line.clone())
                .key(format!("stats-line-{i}"))
                .w((viewport.0 - 2.0 * X).max(1.0))
                .h(LINE_H)
                .font(rune::TextStyle::new(SIZE, 400.0).family(FACE))
                .color(rune::color::hex(INK).unwrap_or(rune::Color::BLACK)),
        );
    }
    root
}

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
