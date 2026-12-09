# Brief: simulation stress and invariants

## Goal

Break `src/sim/` from raw simulation input, with no window and no runtime: build drawings and battles programmatically and step them.

## Cases

- Random seeds against random drawings: random unit types, counts from 0 to 4000 strokes, degenerate strokes (zero length, a single point, off canvas, duplicated types).
- Extreme populations: 0 against 5000, and 5000 against 5000.
- Terrain: strokes covering the whole field, an empty field, a field entirely water, entirely ice, or entirely mines.
- Determinism: the same seed and input produce byte-identical state after N ticks, twice.
- Termination: every battle reaches a result inside a bounded tick count, never runs forever.
- Per-tick invariants: no NaN or infinity in positions or velocities, positions stay finite, no panic in the panic report, unit counts never go negative, and the colony, necromancer and giant paths never index out of range.

## Scope

Fix real breaks: a panic, a hang, a NaN, non-determinism. Do not change balance, tuning or visuals; report a tuning question instead of changing it.

New tests in `src/sim/robustness_tests.rs`, wired from `src/sim/mod.rs`, both owned by this lane. Deterministic and fast: the file runs in under 20 seconds, with no sleeps, no network and no unseeded randomness.

## Report

Every break with the input that triggered it, the fix, and final `cargo test --lib` counts.