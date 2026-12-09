//! Counters behind the `#stats` block's last two lines.
//!
//! The reference keeps these on `sim.stats` (`c3e6031.pretty.js:6810-6820`):
//! shots, hits, impacts (charges landed), infections, turned, ignitions,
//! plus plagued/blasts/deaths. This port keeps the six that the stats block
//! prints.

#[derive(Clone, Copy, Debug, Default)]
pub struct StatsCounters {
    pub shots: u32,
    pub hits: u32,
    pub impacts: u32,
    pub infections: u32,
    pub turned: u32,
    pub ignitions: u32,
}

impl StatsCounters {
    pub fn new() -> Self {
        Self::default()
    }
}
