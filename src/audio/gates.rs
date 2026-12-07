//! The start gates in the reference's order: the 8-per-frame cap, the per-second budget,
//! then each preset's own window.
//!
//! All three come straight from the bundle: `started.length >= 8` (`:8221`), `asked` and
//! the `perSecond` ratio (`:8201-8237`), and the per-sound `max` inside a 0.1 s window
//! (`:7704-7722`, `:8240`). The per-sound window is also where demand thinning reads its
//! recent-start count (`:7723-7729`), which scales both the window and the voice gain
//! (`:8238-8242`).

use super::presets::COUNT;
use super::{FRAME_STARTS, WINDOW};

/// Most starts one gate keeps. A list past this keeps its newest entries, which is exact
/// for a `count >= cap` test: the dropped entries are older, so they can only expire
/// first. The frame gate keeps real start counts far below this.
const GATE_STARTS: usize = 64;

pub(super) struct Gates {
    frame: [f32; GATE_STARTS],
    frame_len: usize,
    per_sound: [[f32; GATE_STARTS]; COUNT],
    per_sound_len: [u8; COUNT],
    /// The reference's `asked` (`:8201-8213`): requests per budgeted sound, decaying
    /// with a 1 s time constant (`:8198-8200`).
    asked: [f32; COUNT],
    asked_at: f32,
}

impl Gates {
    pub(super) fn new() -> Self {
        Self {
            frame: [0.0; GATE_STARTS],
            frame_len: 0,
            per_sound: [[0.0; GATE_STARTS]; COUNT],
            per_sound_len: [0; COUNT],
            asked: [0.0; COUNT],
            asked_at: 0.0,
        }
    }

    /// May another start happen now? `exempt` is the reference's `always || burst`
    /// (`:8221-8224`); starts older than the 0.1 s window do not count (`:8244`).
    pub(super) fn frame_open(&self, now: f32, exempt: bool) -> bool {
        exempt || in_window(&self.frame[..self.frame_len], now) < FRAME_STARTS
    }

    /// Record a start against the frame cap: the reference pushes to `started` once
    /// `limiter.allow` accepted the voice (`:8241`).
    pub(super) fn note_frame(&mut self, now: f32) {
        if self.frame_len == GATE_STARTS {
            self.frame.copy_within(1.., 0);
            self.frame_len -= 1;
        }
        self.frame[self.frame_len] = now;
        self.frame_len += 1;
    }

    /// Add one request to a budgeted sound's `asked` count, decaying first
    /// (`:8198-8213`).
    pub(super) fn asked_add(&mut self, preset: usize, now: f32) {
        self.decay(now);
        self.asked[preset] += 1.0;
    }

    /// The `perSecond` test (`:8228-8237`): a sound at or under its budget always
    /// passes; over it, the odds fall as `perSecond / asked`.
    pub(super) fn per_second_allows(&self, preset: usize, per_second: f32, random: f32) -> bool {
        random < per_second / per_second.max(self.asked[preset])
    }

    /// Starts of `preset` inside the last 0.1 s (`:7723-7729`).
    pub(super) fn recent(&self, preset: usize, now: f32) -> u8 {
        in_window(
            &self.per_sound[preset][..self.per_sound_len[preset] as usize],
            now,
        ) as u8
    }

    /// May `preset` start under its own window? `max_window` is `max` already scaled by
    /// the demand factor (`max * (2 - r)`, `:8240`), so it is fractional. Records the
    /// start when the answer is yes, as `:7721` does.
    pub(super) fn allow(&mut self, preset: usize, max_window: f32, now: f32) -> bool {
        let cap = (max_window.ceil() as usize).min(GATE_STARTS);
        if self.recent(preset, now) as usize >= cap {
            return false;
        }
        let len = self.per_sound_len[preset] as usize;
        let list = &mut self.per_sound[preset];
        if len == GATE_STARTS {
            list.copy_within(1.., 0);
        }
        let i = len.min(GATE_STARTS - 1);
        list[i] = now;
        self.per_sound_len[preset] = (len + 1).min(GATE_STARTS) as u8;
        true
    }

    /// `x = exp(-dt)`, applied lazily: an exponential decays the same whether it is
    /// stepped every frame or once after a long gap.
    fn decay(&mut self, now: f32) {
        let dt = now - self.asked_at;
        if dt > 0.0 {
            let x = (-dt).exp();
            for a in &mut self.asked {
                *a *= x;
            }
            self.asked_at = now;
        }
    }
}

/// Entries newer than the window. Every list is appended in clock order, so a count is
/// all a gate needs; stale entries simply stop counting.
fn in_window(list: &[f32], now: f32) -> usize {
    list.iter().filter(|t| now - **t < WINDOW).count()
}
