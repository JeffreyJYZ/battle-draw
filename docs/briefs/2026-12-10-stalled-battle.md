# Brief: a battle can stall forever

## The evidence

The Linux CI run of `sim::robustness_tests::battles_terminate` prints its own counts now:

```
termination seed 0: 3204 units, 2397 ticks     (macOS: 2405)
termination seed 1:  929 units, 3986 ticks     (macOS: 3361)
termination seed 2: 2004 units, 12000 ticks    (macOS: 2164)  ← never finished
```

Same seeds, same drawings, same unit counts; seeds 0 and 1 drift by tens of ticks, seed 2 does not end at all on Linux while it finishes in 36 seconds here. That is the simulation following a different trajectory through f32 transcendentals — expected — and landing in a state the round can never leave.

A battle that never ends is a player-visible defect regardless of platform: the result card never appears, the clock runs forever, and the only way out is Escape.

## Goal

Find the state seed 2 reaches on Linux, and make a round always resolve.

1. Reproduce a stall deterministically on this machine. If the Linux trajectory cannot be reproduced here, search for the state directly: a configuration of two teams that survives ticks without any unit dying, for example both sides broken and fleeing to opposite edges, units pushed apart without ever entering attack range, or a unit stuck against a boundary.
2. Decide what the reference does in that state — a flee that leaves the field, a stalemate rule, a result declared on survivors — and cite the bundle line. If the reference has no rule, say so and choose one that a player would accept, then record it as a divergence with its reason.
3. Implement it so every round resolves, and keep the existing behaviour where a side simply never fielded (that case is already tested and must not change).

## Proof

- A test that constructs the stalling state directly and asserts the round resolves, with the tick count printed.
- A test that runs a sweep of seeds and unit counts and asserts every round ends, printing the worst case.
- The printed numbers from `battles_terminate` after the fix, on this machine.

Do not raise the tick bound as the fix. If the state cannot be left, a larger number only moves the failure.

## Files

`src/sim/battle*.rs`, `src/sim/morale*.rs`, `src/sim/state*.rs` and new tests. Nothing in `src/editor/`, `src/ui/`, `src/audio/`, `src/demo.rs`, `src/main.rs`; `src/sim/robustness_tests.rs` only if a fixture needs the new helper.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI. Gate with `bash scripts/gate.sh` and report its exit code plus both suite counts. Never sleep or poll for a build; end the turn and let the notification arrive.