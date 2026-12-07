//! The colony's hatch cycle: food becomes eggs, and an egg becomes a worker or a
//! soldier on the extracted cadence (`c3e6031.pretty.js:4579-4589`).
//!
//! Split from `colony.rs` so the reserve's arithmetic and the hill's per-tick
//! decision stay separate responsibilities.

use super::colony::Colony;
use super::colony_consts::{EGG_CAP, FOOD_PER_EGG, HATCH_INTERVAL, SOLDIER_FROM, SOLDIER_SHARE};

impl Colony {
    /// Extracted hatch step (`c3e6031.pretty.js:4579-4589`): spend food on eggs,
    /// and once [`HATCH_INTERVAL`] has passed since the last hatch, turn one egg
    /// into a soldier (at `n >= 16`, up to the 20% share) or a worker.
    ///
    /// Returns `Some(true)` when a soldier hatched, `Some(false)` for a worker,
    /// `None` when nothing hatched this tick.
    pub fn hatch(&mut self, time: f32, indoors: u32) -> Option<bool> {
        while self.food >= FOOD_PER_EGG && indoors + self.eggs < EGG_CAP {
            self.food -= FOOD_PER_EGG;
            self.eggs += 1;
        }
        if self.eggs == 0 {
            self.next_hatch = time + HATCH_INTERVAL;
            return None;
        }
        // A colony that has just laid its first egg has never armed the timer;
        // the reference only ever arms it from the empty branch above or from a
        // hatch, so a fresh `next_hatch` of 0 would fire instantly at time 0.
        if self.next_hatch <= 0.0 {
            self.next_hatch = time + HATCH_INTERVAL;
            return None;
        }
        if time < self.next_hatch {
            return None;
        }
        self.eggs -= 1;
        self.next_hatch = time + HATCH_INTERVAL;
        if indoors >= SOLDIER_FROM
            && (self.soldiers as f32) < SOLDIER_SHARE * (indoors as f32 + 1.0)
        {
            self.soldiers += 1;
            Some(true)
        } else {
            self.workers += 1;
            Some(false)
        }
    }
}
