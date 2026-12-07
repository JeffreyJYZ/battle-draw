//! One drained frame of requested voices, gated only after the whole frame is known.
//!
//! The reference builds its list `l` from every ring entry first (`:8152-8180`),
//! counts demand and `asked` from that complete list (`:8198-8213`), sorts it by
//! rank (`:8214`) and only then runs the gates per voice (`:8221-8242`). Doing
//! the same here keeps one event's voices from consuming a budget another event
//! in the same frame has already asked for, and orders starts by rank rather
//! than by arm order.

use super::super::catalog::Event;
use super::super::events::CAPACITY;
use super::super::names::GATES;
use super::super::route::{Layer, MAX_LAYERS};
use super::super::source::Who;
use super::super::voice::Voice;
use super::Mixer;

/// Most voices one drained frame can request: the ring's capacity times the most
/// layers one arm names. The stage is allocated once at this size.
pub(super) const MAX_STAGED: usize = CAPACITY * MAX_LAYERS;

/// One requested voice waiting for the frame's gates.
#[derive(Clone, Copy)]
pub(super) struct Staged {
    pub(super) layer: Layer,
    pub(super) size: f32,
    pub(super) x: f32,
    pub(super) width: f32,
    /// `10 * priority + min(9, size * gain * 3)` (`:8167-8177`).
    pub(super) rank: f32,
    /// Insertion order, the stable tie-break for equal ranks (`:8214`).
    pub(super) at: u32,
}

impl Mixer {
    /// Open one drained frame: `r` is read now, from the demand the last frame
    /// left (`:8150`), and every event of this frame routes with it.
    pub(crate) fn begin_frame(&mut self) {
        self.stage.clear();
        self.frame_r = self.gates.demand_r();
    }

    /// Route one event into the frame, before any gate has run (`:8152-8180`).
    pub(crate) fn queue_event_from(
        &mut self,
        event: Event,
        who: Who,
        size: f32,
        x: f32,
        width: f32,
        random: f32,
    ) {
        let route = event.route(who, size, random, self.frame_r);
        for &layer in route.voices() {
            if self.stage.len() == MAX_STAGED {
                break;
            }
            let spec = self.row(layer);
            let at = self.seq;
            self.seq = self.seq.wrapping_add(1);
            self.stage.push(Staged {
                layer,
                size,
                x,
                width,
                // The reference's rank (`:8167-8177`): ten times the name's
                // priority plus its loudness term, capped at 9.
                rank: 10.0 * spec.priority as f32 + (size * layer.gain * 3.0).min(9.0),
                at,
            });
        }
    }

    /// Settle the frame: decay then count demand and every `asked` name
    /// (`:8198-8213`), sort by rank (`:8214`), then gate each voice in that order
    /// (`:8221-8242`).
    pub(crate) fn finish_frame(&mut self) {
        let now = self.clock;
        // `f` (`:8182-8197`): requested voices whose bank has samples.
        let audible = self.stage.iter().filter(|s| !s.layer.empty).count();
        self.gates.settle(now, audible);
        for i in 0..self.stage.len() {
            if let Some(gate) = self.stage[i].layer.voice.and_then(Voice::gate) {
                if GATES[gate as usize].per_second.is_some() {
                    self.gates.note_asked(gate);
                }
            }
        }
        // Descending rank, insertion order on ties: the bundle's sort is stable.
        self.stage
            .sort_unstable_by(|a, b| b.rank.total_cmp(&a.rank).then(a.at.cmp(&b.at)));
        for i in 0..self.stage.len() {
            let s = self.stage[i];
            self.start_voice(s.layer, s.size, s.x, s.width, self.frame_r);
        }
        self.stage.clear();
    }
}
