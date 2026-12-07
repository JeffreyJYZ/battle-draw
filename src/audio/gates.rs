//! The two start-rate gates: at most 8 starts per frame, and each preset's own budget.
//!
//! Both come straight from the reference: `started.length >= 8` (`:8221`), the per-sound
//! `max` inside a 0.1 s window (`:7704-7722`), and the same 0.1 s frame window (`:8244`).
//! The per-sound budget is also where demand thinning reads its recent-start count
//! (`:7723-7729`), which scales both the window and the voice gain (`:8238-8242`).

use super::presets::COUNT;
use super::{FRAME_STARTS, WINDOW};

pub(super) struct Gates {
    frame: [f32; FRAME_STARTS],
    frame_len: usize,
    per_sound: [[f32; FRAME_STARTS]; COUNT],
    per_sound_len: [u8; COUNT],
}

impl Gates {
    pub(super) fn new() -> Self {
        Self {
            frame: [0.0; FRAME_STARTS],
            frame_len: 0,
            per_sound: [[0.0; FRAME_STARTS]; COUNT],
            per_sound_len: [0; COUNT],
        }
    }

    /// May `preset` start now? `max_window` is the extracted `max` already scaled by the
    /// reference's demand factor (`max * (2 - r)`, `:8240`), so it is fractional.
    /// Records the start when the answer is yes, so callers must not ask twice.
    pub(super) fn allow(&mut self, preset: usize, max_window: f32, now: f32) -> bool {
        self.expire(now);
        if self.frame_len >= FRAME_STARTS {
            return false;
        }
        // The frame budget caps starts at 8 anyway, so a huge `max` (footsteps, 99)
        // can never overflow the fixed per-sound list.
        let cap = (max_window.ceil() as usize).min(FRAME_STARTS);
        if self.per_sound_len[preset] as usize >= cap {
            return false;
        }
        self.frame[self.frame_len] = now;
        self.frame_len += 1;
        let i = self.per_sound_len[preset] as usize;
        self.per_sound[preset][i] = now;
        self.per_sound_len[preset] += 1;
        true
    }

    /// Starts of `preset` inside the last 0.1 s: the reference's `limiter.recent`
    /// (`:7723-7729`). No expiry is needed; stale stamps simply do not count.
    pub(super) fn recent(&self, preset: usize, now: f32) -> u8 {
        let mut n = 0;
        for i in 0..self.per_sound_len[preset] as usize {
            if now - self.per_sound[preset][i] < WINDOW {
                n += 1;
            }
        }
        n
    }

    /// Drop stamps older than the window, as `:8244` and `:7718` do.
    fn expire(&mut self, now: f32) {
        let cut = now - WINDOW;
        let mut keep = 0;
        for i in 0..self.frame_len {
            if self.frame[i] > cut {
                self.frame[keep] = self.frame[i];
                keep += 1;
            }
        }
        self.frame_len = keep;
        for c in 0..COUNT {
            let mut keep = 0;
            for i in 0..self.per_sound_len[c] as usize {
                if self.per_sound[c][i] > cut {
                    self.per_sound[c][keep] = self.per_sound[c][i];
                    keep += 1;
                }
            }
            self.per_sound_len[c] = keep as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_budget_and_window() {
        let mut g = Gates::new();
        for i in 0..FRAME_STARTS {
            assert!(g.allow(0, 99.0, i as f32 * 0.001), "start {i} refused");
        }
        assert!(!g.allow(0, 99.0, 0.05), "frame budget should be full");
        assert!(
            g.allow(0, 99.0, WINDOW + 0.01),
            "frame budget should reopen"
        );
    }

    #[test]
    fn per_sound_budget() {
        let mut g = Gates::new();
        assert!(g.allow(0, 2.0, 0.0));
        assert!(g.allow(0, 2.0, 0.01));
        assert!(
            !g.allow(0, 2.0, 0.02),
            "third start inside the window must be refused"
        );
        assert!(g.allow(0, 2.0, WINDOW + 0.02), "window should reopen");
        assert!(
            g.allow(1, 2.0, 0.03),
            "a different preset has its own budget"
        );
    }

    #[test]
    fn recent_counts_only_inside_the_window() {
        let mut g = Gates::new();
        assert_eq!(g.recent(0, 0.0), 0);
        assert!(g.allow(0, 99.0, 0.0));
        assert!(g.allow(0, 99.0, 0.05));
        assert_eq!(g.recent(0, 0.09), 2);
        assert_eq!(g.recent(0, WINDOW + 0.01), 1);
        assert_eq!(g.recent(0, WINDOW + 0.06), 0);
    }
}
