# 2026-12-15 — the mixer's two recorded fades: stolen voices and mute

## Why

The audio-mixer audit confirmed everything else matches, and recorded two unfixed deltas with reasons: a stolen voice
cuts instantly where the bundle fades **0.015 s with an 0.08 s tail** (`c3:8553-8561`), and mute is instant where the
bundle ramps about **0.05 s**. Both are audible clicks — a cut mid-sample is the classic pop — and both were deferred
because they need state, not because they are unwanted. This lane implements them.

## What to change

1. **Stolen-voice release.** When the 20-voice cap steals a voice, the stolen voice must keep rendering for its 0.08 s
   tail while its gain ramps down over 0.015 s and the tail decays to silence by the end. The simplest honest shape is
   a small release list (voice + remaining time + envelope) drained each block; keep it bounded (its size cannot
   exceed the cap times a constant) and say how many entries it can hold.
2. **Mute ramp.** Muting ramps the master gain to zero over 0.05 s instead of cutting; unmuting ramps back. Preserve
   the existing contract that a muted mixer eventually renders exact zeros (the tests assert exact silence) — after
   the ramp completes, output must be exactly 0.0, not denormal noise.
3. Keep everything the audit matched: master 0.8, lowpass, compressor, 20 voices, rank, windows, attenuation, pan,
   gates. Do not change the pre-master sum or the size fold.

## Proof

- A test that a stolen voice continues for 0.08 s and is silent after: drive the cap, capture the stolen clip's
  remaining samples, assert nonzero decay then exact zero at the end.
- A test that a mute ramps over ~0.05 s (no step) and reaches exact 0.0 by 0.06 s, and unmute ramps back and reaches
  the un-muted level; existing exact-silence tests keep passing.
- A test that the release list is bounded and does not grow across repeated steals.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-fade-gate.log`;
  report `GATE_EXIT` and every `test result:` line. If a fade turns out to require changing the exact-silence
  contract, stop and report rather than weakening it.

## Rules

- Files you own: `src/audio/mixer/*` (mix, play, voice, master), their tests, and `PARITY.md` row 79. Do **not** touch
  `src/ui/**`, `src/editor/**`, `src/visuals/**` or the water modules.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-15-mixer-fades.md`: the release-pool shape and bound, the mute ramp, the tests, the exact-silence
check, and the updated row.
