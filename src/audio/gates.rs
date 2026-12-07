//! The start gates in the reference's order: the 8-per-frame cap, the per-second budget,
//! then each preset's own window.
//!
//! All three come straight from the bundle: `started.length >= 8` (`:8221`), `asked` and
//! the `perSecond` ratio (`:8201-8237`), and the per-sound `max` inside a 0.1 s window
//! (`:7704-7722`, `:8240`). The per-sound window is also where demand thinning reads its
//! recent-start count (`:7723-7729`), which scales both the window and the voice gain
//! (`:8238-8242`). Demand and `asked` are one smoothed quantity each, stepped once per
//! drained frame (`:8198-8200`).

use super::names::{self, Id};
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
    /// The reference's `demand` (`:8199`): voices requested with a real buffer,
    /// smoothed with a 1 s time constant. `r` (`:8150`) is read from it.
    demand: f32,
    /// The reference's `demandAt` (`:8198`): the clock of the last smoothing step,
    /// shared by `demand` and every `asked` entry (`:8200`).
    at: f32,
    /// The reference's `asked` (`:8201-8213`): requests per budgeted NAME, decaying
    /// with the same 1 s time constant.
    asked: [f32; names::COUNT],
}

impl Gates {
    pub(super) fn new() -> Self {
        Self {
            frame: [0.0; GATE_STARTS],
            frame_len: 0,
            per_sound: [[0.0; GATE_STARTS]; COUNT],
            per_sound_len: [0; COUNT],
            demand: 0.0,
            at: 0.0,
            asked: [0.0; names::COUNT],
        }
    }

    /// The reference's `r` (`:8150`): `clamp((demand - 8) / 22)`. Read before the
    /// frame's own demand is counted, exactly as the bundle reads it at `:8150` and
    /// updates it at `:8198-8199`.
    pub(super) fn demand_r(&self) -> f32 {
        ((self.demand - 8.0) / 22.0).clamp(0.0, 1.0)
    }

    /// Step demand and `asked` once per drained frame, after the whole frame's
    /// voices are known: `x = exp(-dt)`, `demand = demand·x + audible`, and every
    /// `asked` entry decays by the same `x` (`:8198-8200`). The increments come
    /// after, one per requested budgeted voice (`:8201-8213`).
    pub(super) fn settle(&mut self, now: f32, audible: usize) {
        let dt = now - self.at;
        let x = if dt > 0.0 { (-dt).exp() } else { 1.0 };
        self.demand = self.demand * x + audible as f32;
        for a in &mut self.asked {
            *a *= x;
        }
        self.at = now;
    }

    /// Count one request against a budgeted name (`:8207-8212`).
    pub(super) fn note_asked(&mut self, gate: Id) {
        self.asked[gate as usize] += 1.0;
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

    /// The `perSecond` test (`:8228-8237`): a sound at or under its budget always
    /// passes; over it, the odds fall as `perSecond / asked`.
    pub(super) fn per_second_allows(&self, gate: Id, per_second: f32, random: f32) -> bool {
        random < per_second / per_second.max(self.asked[gate as usize])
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

    /// The smoothed demand, for tests of the decay-then-count order.
    #[cfg(test)]
    pub(super) fn demand(&self) -> f32 {
        self.demand
    }

    /// One name's `asked` count, for tests.
    #[cfg(test)]
    pub(super) fn asked(&self, gate: Id) -> f32 {
        self.asked[gate as usize]
    }
}

/// Entries newer than the window. Every list is appended in clock order, so a count is
/// all a gate needs; stale entries simply stop counting.
fn in_window(list: &[f32], now: f32) -> usize {
    list.iter().filter(|t| now - **t < WINDOW).count()
}
