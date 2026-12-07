//! Deterministic PRNG (SplitMix64).
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111b9);
        z ^ (z >> 31)
    }
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16777216.0
    }
    pub fn next_i32_range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.next_u64() % (hi - lo + 1) as u64) as i32
    }
    /// Extracted `rng.range(t, e)` (`c3e6031.pretty.js:3250`, `t + (e-t) * next()`):
    /// a uniform draw in `[lo, hi)`.
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }
    /// Extracted `rng.signed()` (`c3e6031.pretty.js:3253`, `2 * next() - 1`):
    /// a uniform draw in `[-1, 1)`.
    pub fn signed(&mut self) -> f32 {
        2.0 * self.next_f32() - 1.0
    }
    /// Extracted `rng.tri()` (`c3e6031.pretty.js:3256`, `next() - next()`): the
    /// triangular draw the shot spread uses (`:12954`).
    pub fn tri(&mut self) -> f32 {
        self.next_f32() - self.next_f32()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reproducible() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }
    #[test]
    fn range_and_signed_match_the_extracted_shapes() {
        let mut r = Rng::new(7);
        for _ in 0..200 {
            let v = r.range(0.85, 1.15);
            assert!((0.85..1.15).contains(&v), "{v}");
            let s = r.signed();
            assert!((-1.0..1.0).contains(&s), "{s}");
        }
    }
}
