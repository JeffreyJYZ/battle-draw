//! The round watch: sampling, the win condition and the result classification.
//!
//! Split from `battle.rs` so the tick loop and the round's outcome stay separate
//! responsibilities.

use super::battle::Battle;
use super::result::{Band, WIN_GRACE};

impl Battle {
    /// Result sampling every 0.25 s (`c3e6031.pretty.js:9840-9871`,
    /// `t.time - lastSample < 0.25`).
    pub(super) fn sample(&mut self, dt: f32) {
        let w = &mut self.world;
        w.sample_timer += dt;
        if w.sample_timer >= 0.25 {
            w.sample_timer = 0.0;
            let left = w.units.iter().filter(|u| u.alive && u.team == 0).count() as u32;
            let right = w.units.iter().filter(|u| u.alive && u.team == 1).count() as u32;
            let t = self.duration;
            w.samples.push((t, left, right));
        }
    }

    /// Extracted win watch (`c3e6031.pretty.js:10446-10457`): both sides must
    /// have fielded a unit before an empty side counts, and a side at zero must
    /// stay there for [`WIN_GRACE`] seconds.
    pub(super) fn check_win(&mut self) {
        if !self.started {
            return;
        }
        let left = self
            .world
            .units
            .iter()
            .filter(|u| u.alive && u.team == 0)
            .count();
        let right = self
            .world
            .units
            .iter()
            .filter(|u| u.alive && u.team == 1)
            .count();
        if left > 0 {
            self.fielded[0] = true;
        }
        if right > 0 {
            self.fielded[1] = true;
        }
        if self.fielded[0] && self.fielded[1] && (left == 0 || right == 0) {
            let since = *self.over_since.get_or_insert(self.world.time);
            if self.world.time - since >= WIN_GRACE {
                self.done = true;
                self.winner = if left > 0 {
                    Some(0)
                } else if right > 0 {
                    Some(1)
                } else {
                    None
                };
            }
        } else {
            self.over_since = None;
        }
    }

    /// The winner's surviving-strength ratio (`c3e6031.pretty.js:9938`):
    /// `(fielded - lost) / fielded`, i.e. survivors over what that side started
    /// with. 0 when the side fielded nothing.
    pub fn survivor_ratio(&self) -> f32 {
        let Some(side) = self.winner else { return 0.0 };
        let start = self.start_counts[side as usize];
        if start == 0 {
            return 0.0;
        }
        let alive = self
            .world
            .units
            .iter()
            .filter(|u| u.alive && u.team == side)
            .count() as u32;
        alive as f32 / start as f32
    }

    /// The extracted outcome band for the current result
    /// (`c3e6031.pretty.js:9938-9943`).
    pub fn band(&self) -> Band {
        if !self.done {
            return Band::Ongoing;
        }
        if self.winner.is_none() {
            return Band::MutualDestruction;
        }
        Band::of(self.winner, self.survivor_ratio())
    }

    /// The live count per side, for the result screen and the tests.
    pub fn result_metric(&self) -> (u32, u32) {
        let l = self
            .world
            .units
            .iter()
            .filter(|u| u.alive && u.team == 0)
            .count() as u32;
        let r = self
            .world
            .units
            .iter()
            .filter(|u| u.alive && u.team == 1)
            .count() as u32;
        (l, r)
    }

    /// Force one tick past the holding gate and the win latch, for tests and the
    /// bench that must advance a battle without pressing Start.
    pub fn tick_force(&mut self, dt: f32) {
        self.started = true;
        self.done = false;
        self.tick(dt);
        self.done = false;
    }
}
