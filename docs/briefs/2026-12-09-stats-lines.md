# Brief: the debug block is three lines of five, and `draw` prints the wrong number

## The reference

`stats()` returns five lines (`docs/research/assets/c3e6031.pretty.js:10481-10497`):

```
<fps> fps  tick <tickMs> ms
units <count>  (<name>s <n>  <name>s <n>)
bullets <count>  draw <instances>
shots <n>  hits <n>  charges landed <n>
infected <n>  turned <n>  set alight <n>
```

## What we print

`src/ui/stats.rs:106-122` prints three. The header comment at `:10` admits the omission: the last two lines need counters the port never records, so they are dropped rather than printed as zeroes.

Worse than missing: the third line is

```rust
format!("bullets {bullets}  draw {alive}", ...)
```

so `draw` shows the **alive unit count**, while the reference shows `this.instances`, the instances actually drawn that frame. Same label, different quantity, so the number is wrong whenever anyone reads it.

## Goal

1. Record the counters the last two lines need, at the places the reference increments them: shots fired, projectile hits, charges landed, infections, turned, ignitions. Name the bundle line for each so the semantics are the reference's and not a guess.
2. Print all five lines in the reference's order and wording.
3. Make `draw` the real drawn-instance count. Rune's frame path exposes one, since a headless frame readback already reported 168,994 instances for a full field, so read it from there rather than counting units.
4. A battle with no shots, no plague and no fire must print `0`s on those lines rather than omitting them, exactly as the reference does.

## Proof

- A scenario where each counter is non-zero, with the value asserted against the event that caused it: fire n shots and see `shots n`, let a plague spread once and see `infected` move, light one unit and see `set alight 1`.
- `draw` compared against the instance count of the same frame from the frame path, not against the unit count.
- The five line strings compared against the reference's own format, including the double spaces, since this block is read as text.

## Files

`src/ui/stats.rs`, a new `src/sim/stats_counters.rs`, the minimal hooks in `src/sim/battle.rs`, `src/sim/projectile_step.rs`, `src/sim/spawn.rs`, `src/sim/plague*.rs` and `src/sim/damage.rs`, and a new test file wired from `src/sim/mod.rs`. Do not touch `src/sim/projectile_hit.rs` or `src/sim/blasts.rs`, which another lane owns right now, and not `src/run.rs`, `src/run_keys*`, `src/editor/`, `src/audio/`, `src/dev/`, `src/main.rs`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI. Both `cargo test --lib` and `cargo test --bin battle-draw` must compile and pass. Report the five lines from a real battle, the five counters with the event that caused each, and what `draw` reads.