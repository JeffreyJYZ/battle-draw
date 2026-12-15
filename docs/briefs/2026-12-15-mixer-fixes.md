# 2026-12-15 — the mixer's two audible arithmetic errors

## Why

The audio-mixer audit found that our mixer is arithmetic-wrong in two places, both audible:

1. **Size gain applied twice.** `audio/mixer/play.rs:103` multiplies a voice's gain by the event's `size` again. The
   bundle folds `size` into the arm's `t.gain` (`c3:7422-7438`) and `play` uses only
   `volume * t.gain * attenuation * jitter` (`c3:8533-8536`). Raw factor: **−9.1 dB at size 0.35, +9.5 dB at
   size 3**; a peel splash ends up 4.0 dB quiet, a stomp distorts.
2. **An invented pre-master waveshaper.** `audio/mixer/mix.rs:40-42` adds `s/(1+|s|)` before the master; the bundle
   has no such stage. **−3.5 dB and 6.7% THD at amplitude 0.5; −7.96 dB at 1.5.**

Lower impact but also wrong: a stolen voice cuts instantly where the bundle fades 0.015 s with an 0.08 s tail
(`c3:8553-8561`), and mute is instant where the bundle ramps about 0.05 s. Everything else matches exactly (master
0.8, lowpass 8500 Hz Q 0.5, compressor −20 dB/20/3/0.01/0.25, 20 voices, rank `10p + min(9, 3sg)`, windows, frame
cap, attenuation, pan, all 11 gated name rows).

## What to change

1. **Apply `size` once.** Keep the bundle's content: `size` belongs to the arm's gain, so `play` must not multiply it
   again. Find where each is computed and make the product match `volume * gain * attenuation * jitter`.
2. **Remove the waveshaper** stage from the pre-master path. If a clipping guard is needed for extreme sums, it must
   be the bundle's own limiter/compressor, not a new curve; say what the code does after removal at amplitude 1.5.
3. **The two fades** (stolen-voice 0.015 s + 0.08 s tail; mute 0.05 s ramp) if they are small additions to the same
   envelope code — implement them and test; if they are a larger restructure, record them in row 79 instead and say
   why they were left.
4. Update `PARITY` row 79 (and row 80's cell if the report says so) to name the two arithmetic fixes rather than the
   limiter-key simplification.

## Proof

- A test that a voice's rendered level for size 0.35, 1 and 3 equals `volume * gain * attenuation` with size folded
  once — the double application fails it (−9.1 / 0 / +9.5 dB).
- A test that the pre-master path is linear below full scale: sum two voices and assert the output equals the sum of
  the individual outputs (the waveshaper fails it; the bundle's compressor should not at these levels), or measure THD
  at 0.5 amplitude and assert it is zero/negligible.
- If fades are added: an envelope test for the 0.015/0.08 and 0.05 ramps.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-mixer-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/audio/mixer/play.rs`, `mix.rs`, the gate/gain code they read, their test modules, and
  `PARITY.md` rows 79/80. Do **not** touch `src/ui/**`, `src/editor/**`, `src/visuals/**` or the water modules.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-15-mixer-fixes.md`: the two fixes with before/after levels, the fades' status, the tests, and
the corrected rows.
