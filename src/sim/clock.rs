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
    pub fn advance(&mut self, frame_dt: f32) -> u32 {
        self.accumulator = (self.accumulator + frame_dt).min(self.cap);
        let mut n = 0u32;
        while n < self.max_ticks && self.accumulator >= self.dt {
            self.accumulator -= self.dt;
            self.ticks += 1;
            n += 1;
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
}
