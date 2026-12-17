# 2026-12-17 - Roman shield block 0.65 data fix

Implementation of `docs/briefs/2026-12-17-roman-shield-block.md`, the rank-1 slice from
`docs/reports/2026-12-17-next-slice-feasibility-9.md`. One tree, no worktree. No commit, push, tag,
PR, capture, GUI launch or full gate was run. No existing report or brief was touched.

## Production change

`assets/data/unit-stats.json:5`, Roman row only: `"block":0.5` became `"block":0.65`. `arc: 0.5`,
`brace: 40` and every other stat in all 24 JSON lines are unchanged. No production Rust source
changed. `damage::apply_cause_with` already computes `m = 1 - shield_block` (`src/sim/damage.rs:101-106`),
and `shield_block` already returns `r.block` for a shield-facing hit (`src/sim/damage.rs:36-52`), so
the data value was the only wrong link.

Verified bundle lines in `docs/research/assets/c3e6031.pretty.js`:

- `:5549`: `shield: { arc: 0.5, block: 0.65, brace: 40 }` in the Roman def.
- `:10996-10998`: `m = 1 - R(...)` in the `T` damage applier.
- `:11028-11039`: `R` returns `r.block` when the facing dot product clears `r.arc`.
- `:3898-3904`: a shielded arrow emits `X.d.Block` when `x < 0.5`, otherwise `X.d.ArrowHit`.
- `:6401`: a shielded bullet emits `X.d.Ricochet` when `l < 0.5`.

Live consequence: a shield-facing Roman now takes `0.35 * base` from a blow or blast instead of
`0.5 * base`. The `blocked < 0.5` sound arms in `src/sim/projectile_step.rs:142` and
`src/sim/projectile_arrow.rs` are now reachable. The arrow/bullet sound follow-on stays deferred as
the brief requires; this slice does not change either sound branch.

## Tests

New `src/sim/roman_shield_block_tests.rs` (88 lines), registered with one `#[cfg(test)] #[path]`
block in `src/sim/mod.rs`:

- `shield_facing_roman_takes_bundle_block_multiplier` drives production `damage::apply` on a Roman
  facing a Soldier 50 px ahead. It asserts the returned multiplier is `1 - 0.65 = 0.35`, the HP
  loss is `10 * 0.35`, and a hit from behind returns multiplier 1 and full 10 damage. The oracle is
  a local constant `BUNDLE_BLOCK = 0.65`, not a value written into the sim.
- `shield_fix_leaves_other_defences_and_fields_unchanged` pins `arc 0.5`, `brace 40`, no shield on
  Soldier, the Alligator's unrelated `waterArmor 0.5`, and full damage on an unshielded body.

`src/sim/blast_shared_arms_tests.rs:48-73` already covered the owner `-1` blast shield multiplier
but asserted the old `0.5 * full`. Its expectation was corrected to a named `SHIELDED_MULT = 0.35`
with the same `0.01 * full` tolerance. No assertion was removed or loosened. This correction was
necessary: the old expectation is exactly the bug this slice fixes.

Targeted results with the fixed data (`test result:` lines quoted exactly):

- `cargo test --lib roman_shield_block_tests -- --nocapture`: `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1608 filtered out; finished in 0.00s`.
- `cargo test --lib blast_shared_arms_tests -- --nocapture`: `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1607 filtered out; finished in 0.00s`.
- `cargo test --lib shield_brace -- --nocapture`: `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1609 filtered out; finished in 0.00s`.
- Subsystem sweep `cargo test --lib sim::`: `test result: ok. 623 passed; 0 failed; 9 ignored; 0 measured; 978 filtered out; finished in 75.14s`. This is the sim subsystem only, not the full gate.

The existing damage tests run under `sim::battle::tests::damage_tests::*`; the literal filter
`battle_tests_damage` matches no test name and returned `0 passed`, so those seven tests were
verified in the subsystem sweep instead (`shield_blocks_from_front_only`,
`strength_does_not_scale_damage`, and the water-armour cases all `ok`).

## Fail-on-old proof

Checksums use `shasum -a 256 assets/data/unit-stats.json`.

- Original 0.5 data, before the fix: `3f8b518184f6b7d23fb10e0bb901ccad51098c5e46ddf57bbd7ff527441548bc`.
- Fixed 0.65 data: `499a124468fd65673627f1a9a72045960152a106d48d0757f4b1aa6a0985154f`.
- The 0.5 value was temporarily restored for the red run; the checksum returned to
  `3f8b518184f6b7d23fb10e0bb901ccad51098c5e46ddf57bbd7ff527441548bc`. The 0.65 value was then
  restored and the checksum returned byte-identically to
  `499a124468fd65673627f1a9a72045960152a106d48d0757f4b1aa6a0985154f`. No reverted data was left.

Red output with the old 0.5 data, quoted exactly:

```text
thread 'sim::roman_shield_block_tests::shield_fix_leaves_other_defences_and_fields_unchanged' (57321115) panicked at src/sim/roman_shield_block_tests.rs:53:5:
block 0.5
thread 'sim::roman_shield_block_tests::shield_facing_roman_takes_bundle_block_multiplier' (57321114) panicked at src/sim/roman_shield_block_tests.rs:30:5:
multiplier 0.5, want 0.35000002
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1608 filtered out; finished in 0.00s
```

The corrected blast expectation also fails red on old data:

```text
thread 'sim::blast_shared_arms_tests::owner_minus_one_blast_reads_the_shield_at_the_centre' (57321815) panicked at src/sim/blast_shared_arms_tests.rs:71:5:
shielded 20 vs open 40.0625
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1609 filtered out; finished in 0.00s
```

After restore, both targeted green runs above repeated with the fixed checksum. No source or test
file changed between the red and green runs; only the JSON data value did.

## PARITY wording and scripted counts

`PARITY.md` row 5 now cites `c3:5549` and `c3:10995-10998` instead of the wrong `:5525-5530`, names
`assets/data/unit-stats.json` in the Ours column, and states that the Roman's `block` is 0.65 so a
shield-facing body takes `1 - block = 0.35` damage. The row stays `match`. A short line before
section 2 records the correction and says counts and buckets are unchanged.

Count scripts from `docs/reports/2026-12-16-record-consistency.md:69-70`, run before and after the
edit with identical output:

```text
  36 differs
   6 invented
  81 match
   1 missing
  10 accepted by the rule
  23 accepted divergence
   4 deliberate addition
```

So 124 rows with 81 match / 36 differs / 1 missing / 6 invented, and buckets 23 / 10 / 4 = 37,
open 0. No count or status moved.

## Performance notes

The first targeted compile after the data edit took 18.29 s wall (87.65 s user across cores);
subsequent link-and-run cycles after each data flip took 9.99-11.49 s wall. The data JSON is pulled
in with `include_str!` at `src/sim/defs_table.rs:23`, so each value flip forces a recompile of the
test binary; the tests themselves finish in 0.00 s. The 632-test sim sweep ran in 75.14 s (two
robustness tests each reported over 60 s before finishing). `cargo fmt --check` was clean after every
source edit. Seven pre-existing unused-import/unused-variable warnings in unrelated test files were
present on every run and were not introduced or changed here.

## Facts flagged in the brief and feasibility report

1. Brief line 14 says the branch is at `9a62ab2`. Actual HEAD is `4b247dd`, a docs-only commit
   (`docs: ninth residual slice feasibility`) on top of `9a62ab2`. `git diff --stat 9a62ab2 HEAD`
   lists only the feasibility brief and report, so the data and source trees are identical to
   `9a62ab2` and the fail-on-old proof still compiles against that base.
2. Feasibility report section 2 rank 1 recommends extending `src/sim/battle_tests_damage.rs` and
   adding a case to `src/sim/blast_shared_arms_tests.rs`, but does not flag that the existing blast
   case at `blast_shared_arms_tests.rs:70` already hardcodes the old `0.5` and must be corrected or
   the tree goes red. It also misses that `battle_tests_damage.rs` is 183 lines, so about 25 added
   lines would breach the 200-line cap; this slice uses a new 88-line module instead.
3. Feasibility report section 0 item 4 checks out: `docs/reports/2026-12-16-core-stats-audit.md:226`
   really does state `block: 0.5` at `:5525-5530`, and `PARITY.md` row 5 really did repeat that bad
   citation. Both are now corrected in this slice's PARITY wording; the older report is untouched
   as the brief requires.
4. A stale comment remains at `src/sim/battle_tests_trample.rs:195`, which still says the Roman
   "blocks 0.5" while citing `c3:5549`. The test body itself stays correct and green because brace
   recoil depends on `brace` and `m < 1`, not on the block magnitude. That file is 220 lines at HEAD,
   above the 200-line cap, so this slice does not touch it; the correct value is recorded here and in
   PARITY row 5.
5. The brief's claim that the `blocked < 0.5` branches are dead at 0.5 is correct: `m` is exactly
   0.5 there, so `< 0.5` is false. With 0.65 the branches are live. No sound branch was changed.

## Line caps and changed files

`wc -l`: `assets/data/unit-stats.json` 24, `src/sim/roman_shield_block_tests.rs` 88,
`src/sim/blast_shared_arms_tests.rs` 124, `src/sim/mod.rs` 171. All changed or new source and test
files are at or under 200 lines. Documents are exempt from the source cap.

Changed or new files:

- `assets/data/unit-stats.json` (one value)
- `src/sim/roman_shield_block_tests.rs` (new tests)
- `src/sim/mod.rs` (test module registration)
- `src/sim/blast_shared_arms_tests.rs` (corrected multiplier expectation)
- `PARITY.md` (row 5 and count-narrative wording)
- `docs/reports/2026-12-17-roman-shield-block.md` (this report)

This lane did not run the full gate. The coordinator ran `scripts/gate.sh` in the main session
after the lane stopped: `ROMAN_BLOCK_GATE_EXIT=0`, `FMT_OK`. All three `test result:` lines from
`/tmp/bd-roman-shield-block-gate.log`:

- `test result: ok. 1593 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 83.66s`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.63s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
