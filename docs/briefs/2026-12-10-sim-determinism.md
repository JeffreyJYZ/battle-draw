# Brief: the same drawing must play the same battle on every machine

## The evidence

`sim::robustness_tests::battles_terminate` runs three fixed seeds and prints its own counts. Same seeds, same drawings, same unit counts on both platforms:

```
seed 0: 3204 units   macOS 2405 ticks   Linux 2397 ticks
seed 1:  929 units   macOS 3361 ticks   Linux 3986 ticks
seed 2: 2004 units   macOS 2164 ticks   Linux never finishes, 12000 ticks
```

Unit counts match exactly, so the drawings, the spawn walk and the unit table agree. The trajectories then diverge, because `src/sim/` calls `sin`, `cos`, `atan2` and `tan` 84 times and `sqrt`, `exp`, `powf` 49 more, all on `f32` through the platform's libm. macOS and glibc do not return the same last bits, and a chaotic battle amplifies a one-ulp difference into a different fight: seeds 0 and 1 land in the same place tens of ticks apart, seed 2 lands in a different fight entirely.

The reference is not like this. `Math.sin` in V8 is the fdlibm port, identical on every platform, so a drawing made on one machine plays out the same on another. Our port does not, which means a result can differ by machine for the same input, and a bug like the stall above can only be seen on one of them.

## Goal

Make the simulation's arithmetic identical on every platform, then prove it.

1. Replace every libm-dependent float op in `src/sim/` with a cross-platform implementation. The `libm` crate is a pure-Rust port of musl's libm with `f32` entry points (`libm::sinf`, `cosf`, `atan2f`, `tanf`, `sqrtf`, `expf`, `powf`), so the same bits are produced everywhere with no SIMD or libm involved. `rg -o '\.(sin|cos|atan2|tan|sqrt|exp|powf|ln|log2|abs)\(' src/sim/` is the sweep list.
2. Keep the change inside `src/sim/`. `src/visuals/`, `src/audio/` and `src/ui/` may drift visually between platforms without a gameplay consequence, and touching them widens the diff for nothing. If a helper is shared, add the shim rather than rewriting the caller.
3. Stop the drift at the source, not at the test: no tolerance bands, no platform-specific expected values, no `#[cfg(target_os)]` in assertions.

## Proof

- A unit test on the shims against known worst cases, so a wrong port is caught locally rather than on CI.
- A golden trajectory test: a fixed drawing and seed, stepped for a fixed number of ticks, hashed into one digest (unit count, per-unit `x`/`y`/`hp` in a stable order, round state). Print the digest, record it, and assert it. That digest is what fails when any platform drifts, which is the check that does not exist today: every current determinism test compares two runs on one machine and cannot see this class at all.
- `battles_terminate` printed numbers after the change, on this machine, plus the CI run's numbers from the same commit. The two must agree tick for tick.
- `bash scripts/gate.sh` exit code and both suite counts.

## Ordering

This is queued behind `docs/briefs/2026-12-10-stalled-battle.md`, which is the current lane. If the stall fix lands and the same seeds then agree on both platforms, say so and this brief narrows to the golden test plus the shims; do not skip the golden test, because agreement on three seeds is not proof.

## Files

`src/sim/**` and its test files, `Cargo.toml`. Nothing in `src/editor/`, `src/ui/`, `src/audio/`, `src/demo.rs`, `src/main.rs`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI. Never sleep or poll for a build: end the turn and let the notification arrive. Report the gate's exit code and both suite counts, and quote the digest line with the platform it was recorded on.