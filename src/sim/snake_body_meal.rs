//! The trail's path-copy and meal writes (`c3e6031.pretty.js:21240-21254`),
//! split from [`super`] to keep each file under the repo cap.

use super::{MEALS, SnakeBody};

impl SnakeBody {
    /// Extracted `copyFrom(b)` (`:21240-21248`): the path ring and meals only.
    /// `gen`, `travelled`, `weave` and `sidle` are not copied.
    pub fn copy_from(&mut self, b: &SnakeBody) {
        self.xs = b.xs;
        self.ys = b.ys;
        self.head = b.head;
        self.count = b.count;
        self.length = b.length;
        self.meal_at = b.meal_at;
        self.meal_size = b.meal_size;
    }

    /// Extracted `swallowed(time, t)` (`:21249-21254`): write the oldest meal
    /// slot (strict `<`, so ties keep the lower slot).
    pub fn swallowed(&mut self, time: f32, size: f32) {
        let mut e = 0;
        for t in 1..MEALS {
            if self.meal_at[t] < self.meal_at[e] {
                e = t;
            }
        }
        self.meal_at[e] = time;
        self.meal_size[e] = size;
    }
}
