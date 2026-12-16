//! The round watch: sampling, the win condition and the result classification.
//!
//! Split from `battle.rs` so the tick loop and the round's outcome stay separate
//! responsibilities.

use super::battle::{Battle, Mode};
use super::result::{Band, WIN_GRACE};

impl Battle {
    /// Result sampling every 0.25 s (`c3e6031.pretty.js:9840-9871`,
    /// `t.time - lastSample < 0.25`).
    pub(super) fn sample(&mut self, dt: f32) {
        let w = &mut self.world;
        w.sample_timer += dt;
        if w.sample_timer >= 0.25 {
            w.sample_timer = 0.0;
            let left = w.alive_of(0);
            let right = w.alive_of(1);
            let t = self.duration;
            w.samples.push((t, left, right));
        }
    }

    /// Extracted win watch (`c3e6031.pretty.js:10446-10457`): both sides must
    /// have fielded a unit before an empty side counts, and a side at zero must
    /// stay there for [`WIN_GRACE`] seconds. Both sides at zero is `"draw"`
    /// (`:10454`).
    ///
    /// No clock ends a round. A round that neither side can finish is a
    /// simulation defect to fix in the mechanism that traps it, never a
    /// result to declare early.
    pub(super) fn check_win(&mut self) {
        // Bundle `watchRound` resolves a winner only inside
        // `if (t.teams && !t.holding)` (`c3e6031.pretty.js:10446`). A normal
        // round has no holding state and never ends with a result.
        if !matches!(self.mode, Mode::Team) || !self.started {
            return;
        }
        let left = self.world.alive_of(0) as usize;
        let right = self.world.alive_of(1) as usize;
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

    /// While held, the bundle clamps each live body to its team half
    /// (`c3e6031.pretty.js:17044-17049`): left `x <= width/2 - radius`,
    /// right `x >= width/2 + radius`, and the clamped velocity component is
    /// zeroed. Only team mode can hold, so a normal round is untouched.
    pub(super) fn clamp_held_to_team_half(&mut self) {
        if !matches!(self.mode, Mode::Team) {
            return;
        }
        let half = self.world.w * 0.5;
        for u in &mut self.world.units {
            if !u.alive {
                continue;
            }
            if u.team == 0 && u.pos.x > half - u.radius {
                u.pos.x = half - u.radius;
                if u.vel.x > 0.0 {
                    u.vel.x = 0.0;
                }
            } else if u.team != 0 && u.pos.x < half + u.radius {
                u.pos.x = half + u.radius;
                if u.vel.x < 0.0 {
                    u.vel.x = 0.0;
                }
            }
        }
    }

    /// The winner's surviving-strength ratio (`c3e6031.pretty.js:9942`):
    /// `(total - lost) / total`. The bundle's `total[side]` counts every unit
    /// ever fielded, including late splits, raises and births (`c3:9888-9909`),
    /// so the denominator is the live field, not the setup snapshot.
    pub fn survivor_ratio(&self) -> f32 {
        let Some(side) = self.winner else { return 0.0 };
        let total = self.world.fielded_of(side);
        if total == 0 {
            return 0.0;
        }
        let alive = self.world.alive_of(side);
        alive as f32 / total as f32
    }

    /// The extracted outcome band for the current result
    /// (`c3e6031.pretty.js:9938-9943`).
    ///
    /// `MutualDestruction` is the extracted both-at-zero ending (`:10454`,
    /// `"draw"`), the only way a finished round has no winner.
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
        (self.world.alive_of(0), self.world.alive_of(1))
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
