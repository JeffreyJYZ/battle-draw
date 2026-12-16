//! Fixed-timestep clock.
#[derive(Clone, Debug)]
pub struct Clock {
    pub dt: f32,
    pub accumulator: f32,
    pub cap: f32,
    pub max_ticks: u32,
    pub ticks: u64,
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock {
    pub fn new() -> Self {
        Self {
            dt: 1.0 / 60.0,
            accumulator: 0.0,
            cap: 0.25,
            max_ticks: 4,
            ticks: 0,
        }
    }
    /// Bundle order (`c3e6031.pretty.js:8721-8732`): clamp the per-frame dt
    /// before adding it, run at most four fixed ticks, then cap the leftover
    /// accumulator. Capping `acc + frame_dt` before the loop instead loses the
    /// remainder a long frame carries into the next one.
    pub fn advance(&mut self, frame_dt: f32) -> u32 {
        self.accumulator += frame_dt.min(self.cap);
        let mut n = 0u32;
        while n < self.max_ticks && self.accumulator >= self.dt {
            self.accumulator -= self.dt;
            self.ticks += 1;
            n += 1;
        }
        if self.accumulator > self.cap {
            self.accumulator = self.cap;
        }
        n
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caps() {
        let mut c = Clock::new();
        assert_eq!(c.advance(1.0), 4);
        assert_eq!(c.ticks, 4);
    }
    #[test]
    fn exact() {
        let mut c = Clock::new();
        assert_eq!(c.advance(1.0 / 60.0), 1);
    }

    /// Fail-on-old: capping `acc + frame_dt` before the loop gave three ticks
    /// and banked 0.05 s. The bundle clamps the frame first, so a 1 s frame
    /// adds 0.25 to the 0.25 banked; four ticks then leave 0.4333, which the
    /// post-loop cap returns to 0.25.
    #[test]
    fn a_long_frame_carries_the_bundle_remainder() {
        let mut c = Clock::new();
        c.accumulator = 0.25;
        let ticks = c.advance(1.0);
        assert_eq!(ticks, 4, "bundle runs four catch-up ticks");
        assert_eq!(
            c.accumulator, c.cap,
            "the post-loop cap keeps the banked remainder"
        );
    }

    /// The post-loop cap binds when the loop cannot run at all.
    #[test]
    fn the_accumulator_is_capped_after_the_loop() {
        let mut c = Clock::new();
        c.max_ticks = 0;
        c.accumulator = 0.3;
        assert_eq!(c.advance(0.0), 0);
        assert_eq!(c.accumulator, c.cap);
    }
}
