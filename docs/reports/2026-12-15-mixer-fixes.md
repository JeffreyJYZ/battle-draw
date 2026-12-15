# 2026-12-15 mixer fixes: size applied once, no pre-master shaper

Changed `src/audio/mixer/play.rs`, `src/audio/mixer/mix.rs`, their test modules, the
audio-level test helpers that encoded the old arithmetic, and `PARITY.md` rows 79 and 80
plus row 79's bucket. No commits, no pushes, no GUI launch. Tree at `8153972` plus the
three untracked audit/brief/report documents; the only other edits are the ones below.

## Fix 1: event size applied once

The bundle folds `size` into the arm's `t.gain` at `c3:7422-7438` and `play` multiplies
only `volume * t.gain * attenuation * jitter` (`c3:8533-8536`). `play.rs:103` also
multiplied the raw event `size`, so every emitted event outside size 1 was off by
`20 log10(size)`:

| size | old extra factor | level error, pre-cap |
|---|---|---|
| 0.35 | 0.35 | -9.12 dB |
| 1 | 1 | 0 dB |
| 3 | 3 | +9.54 dB |

Named arms already carry their size-dependent gain in `Layer::gain`, for example
`Trample` `min(1.4, 0.5 + 0.5n)` at `c3:7625`, so a peel splash and a stomp were both
doubled. The extra factor is removed; the product is now
`(spec.volume * layer.gain * jitter * near).min(VOICE_PEAK)` (`play.rs:108`). For the
`Trample` arm the rendered gain ratio at sizes 0.35 / 1 / 3 is now 0.675 / 1 / 1.4
instead of 0.236 / 1 / 4.2 (the last hit the 1.5 cap before). The `size` argument is
kept in `start_voice`'s signature for the frame caller and named `_size`.

Direct event routes (`Shot`, `BulletHit`, `Ricochet`, and the other `plays` arms of
`route.rs`) still carry gain 1 where the bundle's `l(...)` second argument is
size-dependent; that is the accepted row-80 bank simplification, not part of this fix.
The named arms, which the sim emits, are exact.

## Fix 2: pre-master waveshaper removed

`mix.rs:40-42` applied `s / (1 + |s|)` to every pre-master sample. The bundle sums
voices plainly (`c3:8538`, `:7921`) and has no such stage. Measured effect of the old
curve, from the audit's Fourier decomposition:

| amplitude | old output | level change | THD (3/5/7 harmonics) |
|---|---|---|---|
| 0.1 | 0.0909 | -0.83 dB | 1.62% |
| 0.3 | 0.2308 | -2.28 dB | 4.40% |
| 0.5 | 0.3333 | -3.52 dB | 6.70% |
| 1.0 | 0.5000 | -6.02 dB | 11.12% |
| 1.5 | 0.6000 | -7.96 dB | about 14% |

After removal the pre-master sum is linear at every amplitude: 0.5 stays 0.5 and 1.5
stays 1.5, with no added harmonics. **Extreme sums are handled only by the bundle's own
master compressor and final clamp**: threshold -20 dB, knee 20 dB, ratio 3, attack
0.01 s, release 0.25 s (`audio.rs:253-259`, `master.rs:104-133`), then `clamp(-1, 1)`
at `master.rs:110`. For a steady 1.5 pre-master amplitude at master 0.8 that is about
0.229 at the device output, with no waveform distortion; the device buffer cannot pass
full scale. There is no new clipping curve in `mix.rs`.

## Fades: recorded, not implemented

Both are outside the gain arithmetic and need new state, so row 79 records them with
the reason instead of adding them in this wave:

- **Stolen voice** (`c3:8553-8561`, 0.015 s `setTargetAtTime` and a stop at +0.08 s):
  `start_voice` overwrites `self.voices[slot]` in one assignment, so a stolen voice has
  no envelope left to fade. A tail needs a separate release pool of voice records plus
  a render path that sums them while the new voice uses the slot. That is a restructure
  of the pool, not an addition to the gain code.
- **Mute ramp** (`c3:7990-7993`, 0.05 s master gain ramp): `render` currently fills the
  buffer with zeros and resets the bus (`mix.rs:50-54`). A ramp needs a master-gain
  state carried across render calls and changes the exact-silence contract asserted by
  `mute_silences_output`; it is not in the same envelope code as the voice gain.

## Tests

New, all in the two mixer test modules:

- `audio::mixer::play::play_tests::size_is_folded_once_into_voice_gain`: for sizes
  0.35, 1 and 3 a fresh `Shot` voice's gain equals
  `min(1.5, volume * layer.gain * jitter * attenuation(0))`, with `jitter` reproduced
  from the four seeded LCG draws. The old extra factor fails at 0.35 and 3.
- `audio::mixer::play::play_tests::arm_size_gain_is_applied_once`: a `Trample` voice's
  gain ratio follows the arm's 0.675 / 1 / 1.4 gain and not a second raw size.
- `audio::mixer::mix::mix_tests::premaster_sum_is_linear_below_full_scale`: two voices
  at 0.25 equal one at 0.5 sample for sample. The waveshaper gave 0.4 against 0.333 at
  a 0.5 peak, about 10% off.
- `audio::mixer::mix::mix_tests::extreme_sum_is_left_to_the_master_compressor`: the
  pre-master peak of a single 1.5 voice stays 1.5, and the rendered output stays finite
  and within full scale.

Existing tests updated to the corrected contract, not relaxed to hide the change:

- `envelope_inside_bounds` now requires the pre-master sum to be finite, not inside
  -1..1; the rendered output bound is unchanged.
- `check_block` accepts exactly 1.0 (the compressor's final clamp), and the two
  pre-master calls in `burst.rs` use a new `check_finite` helper.
- `in_level` drops its `size` argument at all seven call sites; the Ricochet and
  water-shock comments name where the bundle puts size instead.
- `every_gate_row_fires_from_its_route_at_its_own_level` compares to
  `volume * layer_gain`, so the Roman charge no longer expects an invented size 3.
- `a_slime_split_sounds_and_scales_by_generation` now asserts the two generations have
  the same level, because `c3:7684` puts size in `R(n)` only with gain 1.

## PARITY

Row 79 stays `differs`. Its delta now names the two fixed arithmetic errors and their
cures, then the two deferred fades; the `Key::Voice`/`Event`/`Preset` simplification and
the 64-start / 128-name caps are recorded as non-binding for emitted events. Row 80
gains the audit's detail about exact gated rows and representative rows for non-gated
names. Row 79's bucket entry was rewritten to match: the remaining accepted divergence
is the peak detector, key identity and caps, plus the absent fades.

## Gate

Run once with `scripts/gate.sh > /tmp/bd-mixer-gate.log 2>&1`, unpiped, after
`cargo fmt` and `cargo fmt --check`. `GATE_EXIT=0`. Every `test result:` line:

- `test result: ok. 1399 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 93.96s`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 114.71s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

`cargo fmt --check`, `cargo clippy` and `cargo build --release` all completed inside the
same gate run. The warnings in the log are the eight pre-existing unused import/mut
warnings in battle, dev, ui and visuals test files; none are in the audio files changed
here.
