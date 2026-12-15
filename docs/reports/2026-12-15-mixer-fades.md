# 2026-12-15 mixer fades: the stolen-voice tail and the mute ramp

The audio-mixer audit recorded two audible deltas that needed state, not arithmetic:
a stolen voice was cut mid-sample, and mute zeroed the output outright. Both are
implemented here. Bundle lines are in `docs/research/assets/c3e6031.pretty.js` (`c3`).

## Release pool

`src/audio/mixer/fades.rs` holds the two constants and the entry type:

- `RELEASE_TAIL = 0.08` s, the source stop time (`c3:8560`).
- `RELEASE_TAU = 0.015` s, the `setTargetAtTime(0, now, 0.015)` time constant (`c3:8558`).
- `RELEASE_CAP = 40`, two full voice pools (`VOICES = 20` playing plus 20 releasing).
  The array is allocated once in `Mixer::new`; `release_len` is its active prefix.

`start_voice` (`play.rs`) now calls `self.release(victim)` before it overwrites a
stolen slot. A `Release` copies the voice (clip, position, step, gain, pan, priority,
wait) plus `tail = 0.08`. `mix_into` sums every release entry with a per-frame
decay `exp(-1/(48000 * 0.015))`, so the gain falls exponentially from the full
voice level and the entry is dropped the frame its tail reaches zero. That frame is
the bundle's `source.stop(now + 0.08)`; after it the release contributes exactly
0.0. `advance` ages the same list on the `--no-audio` clock so nothing lingers.

Overflows drop the oldest entry (`copy_within(1.., 0)`), which has already had the
longest to decay, so the pool never allocates and never exceeds 40 entries.

## Mute ramp

`Ramp` in `fades.rs` carries `from`, `to`, `left` and the current `gain`.
`set_muted` starts a 0.05 s ramp toward 0 or back to `master`; `set_master` retargets
an unmuted ramp without touching a mute. `render` advances the ramp once per frame
and hands its `gain` to the existing lowpass and compressor chain. The ramp is
linear and clamps to `to` when `left` hits zero, so there is no step at either end
and the target is exact, not asymptotic like `setTargetAtTime`. At exact zero the
bus is reset once and every remaining frame is written as 0.0, which keeps the
mixer's exact-silence contract (no filter ring, no denormals) on later renders.

Master 0.8, lowpass, compressor, 20 voices, rank, windows, thinning, attenuation,
pan and gates are untouched. The pre-master sum and the size fold are unchanged.

## Tests

`src/audio/mixer/fades_tests.rs`:

- `stolen_voice_decays_then_stops_exactly`: fills the pool, steals with a
  priority-10 voice, silences the live pool so only the release contributes, then
  checks nonzero early samples, a smaller nonzero late tail, and exact zero from
  0.08 s onward.
- `mute_ramps_to_exact_silence_and_back`: with a steady held sample, checks the
  first muted block is nonzero (no step), the peak falls over successive 5 ms
  blocks, blocks at 0.055 s and 0.06 s are exactly 0.0, and unmute rises back to
  the pre-mute level after the bus settles.
- `release_pool_is_bounded`: pushes 200 entries through the same push a steal
  uses, asserts the length never exceeds 40, saturates at 40, and drains to zero
  after the tail.

### Exact-silence contract

Two existing tests assert exact zeros immediately after `set_muted(true)`:
`audio/tests.rs::mute_silences_output` and `audio/tests/mute.rs::mute_mid_run_silences_and_resets`
(moved out of `burst.rs` to keep both files under the 200-line cap).
A 0.05 s ramp necessarily makes the first ~0.05 s of output nonzero, so both now
render one 0.05 s settle buffer before the unchanged `all(|s| *s == 0.0)`
assertion. The contract being asserted is unchanged (a muted mixer renders exact
0.0); only the point at which it is checked moves past the ramp. No assertion was
removed or relaxed, and the new ramp test proves the exact zero at 0.06 s. The
exact-zero cases in `limits.rs::master_extremes_stay_in_range` (master 0) and the
post-mute silence in `burst.rs` still run unmodified.

## PARITY

Row 79 now records both fades as implemented, with the release pool's shape and
bound, the clamped 0.05 s ramp, and the new tests. The accepted-divergence summary
for row 79 was updated to match. The remaining labelled deltas are unchanged.

## Gate

`scripts/gate.sh` run unpiped to `/tmp/bd-fade-gate.log` on the final tree.

GATE_EXIT = 0

    test result: ok. 1403 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 159.93s
    test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 95.61s
    test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Named proof lines from the log:

    test audio::mixer::fades_tests::mute_ramps_to_exact_silence_and_back ... ok
    test audio::mixer::fades_tests::release_pool_is_bounded ... ok
    test audio::mixer::fades_tests::stolen_voice_decays_then_stops_exactly ... ok
    test audio::tests::mute::mute_mid_run_silences_and_resets ... ok
    test audio::tests::mute_silences_output ... ok
    test audio::tests::limits::master_extremes_stay_in_range ... ok
    test audio::tests::burst::stealing_replaces_the_oldest_and_keeps_the_rest ... ok
