//! The fixed voice pool and the master stage.

use super::VOICES;
use super::beds::MAX_FLAME_BEDS;
use super::gates::Gates;
use super::master::Bus;
use super::names::{GATES, Row};
use super::presets::{COUNT, FLAME_LOOP, MARCH_CROWD_LOOP, MARCH_LOOP, PRESETS as SPECS};
use super::route::Layer;
use super::synth::{VARIANTS, synth, synth_loop, variant};
use ambience::Ambience;
use bed::Bed;
use fades::{RELEASE_CAP, Ramp, Release};
use frame::{MAX_STAGED, Staged};

/// One clip per take of every preset, flattened: `preset * VARIANTS + take`.
const CLIPS: usize = COUNT * VARIANTS;

#[derive(Clone, Copy, Default)]
struct Voice {
    clip: u16,
    /// Fractional read position: `jitter` resamples, as `playbackRate` does (`:8530`).
    pos: f32,
    /// Read increment: `1 + (2r - 1) * jitter`.
    step: f32,
    gain: f32,
    /// Equal-power stereo gains from the pan (`:8537-8538`).
    left: f32,
    right: f32,
    priority: u8,
    started: f32,
    /// Frames left before this layer's own delay ends (`:8550`): the source is silent
    /// until then, but the voice already holds its pool slot as `playing` does.
    wait: f32,
    /// When the clip runs out, so the voice frees exactly as `onended` does (`:8546`).
    ends: f32,
    live: bool,
}

/// Stereo mixer with every buffer allocated up front: `play` only writes the fixed
/// voice array, `mix_into` only reads it. The pre-master mix is soft-limited, so a burst
/// cannot clip however many events arrive, and `render` adds the reference's lowpass,
/// master gain and compressor on top.
pub struct Mixer {
    clips: [Box<[f32]>; CLIPS],
    voices: [Voice; VOICES],
    /// The looping flame bed clip, synthesised once beside the one-shots.
    flame: Box<[f32]>,
    /// The two global ambience loops (`amb-march`, `amb-march-crowd`) and their
    /// always-running sources, separate from both the voice pool and the beds.
    amb_clips: [Box<[f32]>; 2],
    amb: [Ambience; 2],
    /// Held beds, separate from the one-shot pool as the reference's `roars` is.
    beds: [Bed; MAX_FLAME_BEDS],
    /// Beds ever started, for the no-retrigger test.
    bed_starts: u64,
    gates: Gates,
    /// Voices the drained frame requested, waiting for its gates in rank order.
    /// Allocated once at startup; a frame never grows it past its capacity.
    stage: Vec<Staged>,
    /// Stolen voices still playing out their 0.08 s tail (`:8553-8561`). Fixed
    /// size: `RELEASE_CAP` entries, one pool playing and one releasing.
    releases: [Release; RELEASE_CAP],
    /// Active prefix of `releases`; never exceeds `RELEASE_CAP`.
    release_len: usize,
    /// The reference's `r` for this frame, read before demand was counted (`:8150`).
    frame_r: f32,
    /// Insertion counter: the stable tie-break for equal ranks, as JS's sort keeps
    /// insertion order.
    seq: u32,
    muted: bool,
    master: f32,
    /// Master gain after the mute/unmute ramp; the bus reads this, not `master`.
    ramp: Ramp,
    /// The bus was reset on reaching exact zero, so silence needs no processing.
    silent_reset: bool,
    clock: f32,
    state: u32,
    bus: Bus,
    played: u64,
    #[cfg(test)]
    pub(crate) started_log: Vec<crate::audio::mixer::test_impl::StartedVoice>,
    #[cfg(test)]
    pub(crate) recording: bool,
}

impl Default for Mixer {
    fn default() -> Self {
        Self::new()
    }
}

impl Mixer {
    /// Synthesise every take. This and the fixed arrays are the only allocation the
    /// module ever performs.
    pub fn new() -> Self {
        Self {
            clips: std::array::from_fn(|i| {
                synth(&SPECS[i / VARIANTS], variant(i / VARIANTS, i % VARIANTS))
            }),
            voices: [Voice::default(); VOICES],
            flame: synth_loop(&FLAME_LOOP),
            amb_clips: [synth_loop(&MARCH_LOOP), synth_loop(&MARCH_CROWD_LOOP)],
            amb: [
                Ambience::new(MARCH_LOOP.rate),
                Ambience::new(MARCH_CROWD_LOOP.rate),
            ],
            beds: [Bed::default(); MAX_FLAME_BEDS],
            bed_starts: 0,
            gates: Gates::new(),
            stage: Vec::with_capacity(MAX_STAGED),
            releases: std::array::from_fn(|_| Release::default()),
            release_len: 0,
            frame_r: 0.0,
            seq: 0,
            muted: false,
            master: super::MASTER_GAIN,
            ramp: Ramp::at(super::MASTER_GAIN),
            silent_reset: false,
            clock: 0.0,
            state: 0x1234_5678,
            bus: Bus::new(),
            played: 0,
            #[cfg(test)]
            started_log: Vec::new(),
            #[cfg(test)]
            recording: false,
        }
    }

    /// Sounds handed to a voice since startup: the reference's `played` (`:8551`).
    pub fn played(&self) -> u64 {
        self.played
    }

    /// The row a layer is voiced and gated by: the name's own when the reference
    /// gives it a gate, else its preset's representative (`:7205-7356`).
    pub(super) fn row(&self, layer: Layer) -> Row {
        if let Some(gate) = layer.voice.and_then(super::voice::Voice::gate) {
            return GATES[gate as usize].row;
        }
        let spec = &SPECS[layer.preset as usize];
        Row {
            volume: spec.volume,
            priority: spec.priority,
            max_window: spec.max_window,
            jitter: spec.jitter,
        }
    }

    /// Move the clock forward without rendering: what `--no-audio` needs to reopen the
    /// 0.1 s window and free finished voices. With a device, `mix_into` does both.
    pub fn advance(&mut self, dt: f32) {
        self.clock += dt.max(0.0);
        for v in self.voices.iter_mut().filter(|v| v.live) {
            if self.clock >= v.ends {
                v.live = false;
            }
        }
        self.drain_releases(dt.max(0.0));
        self.advance_beds();
        self.advance_ambience(dt.max(0.0));
    }
}

/// Extracted recent-start attenuation (`c3e6031.pretty.js:8242`): `1 / sqrt(1 + 0.35 l)`,
/// with `l` the starts of that sound inside the last 0.1 s (`:7723-7729`).
pub(super) fn attenuation(recent: u8) -> f32 {
    1.0 / (1.0 + 0.35 * recent as f32).sqrt()
}

/// Extracted thinning (`:8238-8239`): a sound that already started recently is dropped
/// on a draw whose odds rise with `recent` and demand. `burst` is exempt (`:8219`,
/// `:8239`); `always` is not, it only skips the frame cap (`:8221-8224`).
pub(super) fn thins(recent: u8, demand: f32, random: f32, burst: bool) -> bool {
    !burst && recent > 0 && random * (1.0 + 0.6 * recent as f32 * demand) >= 1.0
}

mod ambience;
mod bed;
mod fades;
mod frame;
mod mix;
mod pan;
mod play;
pub(crate) use pan::pan_at;

#[cfg(test)]
#[path = "mixer/fades_tests.rs"]
mod fades_tests;

#[cfg(test)]
#[path = "mixer/test_impl.rs"]
mod test_impl;
