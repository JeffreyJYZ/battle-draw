//! The two start-rate gates: at most 8 starts per frame, and each sound's own budget.
//!
//! Both come straight from the reference: `started.length >= 8` (`:8221`), the
//! per-sound `max` inside a 0.1 s window (`:7704-7722`), and the same 0.1 s frame window
//! (`:8244`).

use super::{FRAME_STARTS, WINDOW};

pub(super) struct Gates {
    frame: [f32; FRAME_STARTS],
    frame_len: usize,
    per_sound: [[f32; FRAME_STARTS]; super::synth::CLIPS],
    per_sound_len: [u8; super::synth::CLIPS],
}

impl Gates {
    pub(super) fn new() -> Self {
        Self {
            frame: [0.0; FRAME_STARTS],
            frame_len: 0,
            per_sound: [[0.0; FRAME_STARTS]; super::synth::CLIPS],
            per_sound_len: [0; super::synth::CLIPS],
        }
    }

    /// May `clip` start now? Records the start when the answer is yes, so callers must
    /// not ask twice for the same event.
    pub(super) fn allow(&mut self, clip: usize, max_window: u8, now: f32) -> bool {
        self.expire(now);
        if self.frame_len >= FRAME_STARTS {
            return false;
        }
        if self.per_sound_len[clip] as usize >= max_window as usize {
            return false;
        }
        self.frame[self.frame_len] = now;
        self.frame_len += 1;
        let i = self.per_sound_len[clip] as usize;
        self.per_sound[clip][i] = now;
        self.per_sound_len[clip] += 1;
        true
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
        for c in 0..super::synth::CLIPS {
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
            assert!(g.allow(0, 99, i as f32 * 0.001), "start {i} refused");
        }
        assert!(!g.allow(0, 99, 0.05), "frame budget should be full");
        assert!(g.allow(0, 99, WINDOW + 0.01), "frame budget should reopen");
    }

    #[test]
    fn per_sound_budget() {
        let mut g = Gates::new();
        assert!(g.allow(0, 2, 0.0));
        assert!(g.allow(0, 2, 0.01));
        assert!(
            !g.allow(0, 2, 0.02),
            "third start inside the window must be refused"
        );
        assert!(g.allow(0, 2, WINDOW + 0.02), "window should reopen");
        assert!(g.allow(1, 2, 0.03), "a different sound has its own budget");
    }
}
