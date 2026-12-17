# 2026-12-17: ArrowHit preset gain fold

Implementation of `docs/briefs/2026-12-17-arrow-hit-gain-fold.md`, the rank-1 slice from
`docs/reports/2026-12-17-next-slice-feasibility-18.md`. One tree, no worktree. No commit, push,
tag, PR, capture, GUI launch or full gate. Full gate is left to the coordinator; this lane ran
foreground targeted tests and fail-on-old only.

## 0. Factual errors found in the brief or feasibility report

1. **Pinned branch and HEAD are stale.** Brief lines 3 and 13 name branch `post-175` at `fde8993`
   and say the implementation branch will be created after the merged-main gate. Actual state at
   the first tool call: `HEAD` `b094188d70baff1e93e4fd8aa9168557d41b3ef7` on the already-created
   `fix/arrow-hit-gain`; `git merge-base HEAD fde8993` is `fde8993` and `git diff --stat fde8993 HEAD`
   lists only the feasibility brief and report, so production source is byte-identical to the
   pinned SHA. Fail-on-old below is the result the pinned tree would give.
2. **Line estimates in feasibility §3 are low.** It predicts `tests/route.rs` 192 → 190,
   `hatoff_gain_delay.rs` 77 → 76, `steam_gain.rs` 49 → 48 and a new test of about 45 lines.
   Actual after `cargo fmt`: 192 → 188, 77 → 71, 49 → 43 and 50 lines. `route.rs` 236 → 237
   matches exactly. Every changed or new file stays at or under 200 lines except the pre-existing
   `route.rs` overage; no cap was breached and no unrelated code was refactored to save lines.
3. **The `emit_ranged.rs:53` guidance is conditional, not a required edit.** Feasibility §2 says a
   body hit at size 1.0 keeps `in_level(gain, 0.20, 1.0)` while a dry landing at 0.5 needs 0.8.
   That test aims an arrow at the rat's own x with a life ending on the tick (`emit_ranged.rs:44-54`),
   so `at_point` (`projectile_hit.rs:147-159`) finds a body and the emitter takes the size-1.0 arm
   (`projectile_arrow.rs:80-90`). The 1.0 bound was verified and left unchanged; the compact
   arrow gain test in `audio/tests/arrowhit_gain.rs` pins the size-0.5 fold directly.
4. Bundle lines quoted by the brief and report check out verbatim: `c3:7525-7528` gives
   `arrow-hit` at `min(1, n + 0.3)` and `hit-solid` at `0.8` only under `T(e)`; `c3:7463-7466`
   keeps `Bow`/`BowDraw` at gain 1; `c3:3898-3904` and `:3908` give the 1.0 and 0.5 emitter sizes.
   All four live `ArrowHit` emitters pass `Who::NONE` (`projectile_arrow.rs:89,105,126`,
   `projectile_expire.rs:90`). No other factual error was found.

## 1. Production change

`src/audio/route.rs:166` was `Bow | BowDraw | ArrowHit | Throw => self.plays(Preset::Arrow),`
at gain 1. `ArrowHit` is split out through the existing `plays_with` helper (`route.rs:151-152`):

```rust
Bow | BowDraw | Throw => self.plays(Preset::Arrow),
ArrowHit => self.plays_with(Preset::Arrow, (size + 0.3).min(1.0), 1.0), // c3:7525-7528
```

The bundle's `T(e)`/`hit-solid` arm (`c3:7526-7527`) is deliberately not added: no sim emitter
sets `who.prop` for `ArrowHit`, so that branch would be unreachable. `Layer::of_event`
(`route/layer.rs:46-56`) keeps `Key::Event(ArrowHit)`, `Preset::Arrow`, rate 1, delay 0 and
audibility. Emitter sizes, sim RNG, the golden digest, `Splash`, `Ui`, `Spark`, deflect, `wild`
and every other audio/sim path are untouched.

Live effect: a dry landing (`DRY_LANDING_SIZE` 0.5) or an expired arrow starts at gain 0.8
instead of 1; a body or prop hit at size 1.0 is unchanged.

## 2. Tests and foreground results

New `src/audio/tests/arrowhit_gain.rs`, wired in `src/audio/tests.rs` as the
`hatoff_gain_delay.rs` and `steam_gain.rs` modules are. It pins `n` = 0, 0.5, 1.0, 1.5 to gains
0.3, 0.8, 1.0, 1.0 with `Preset::Arrow`, `Key::Event(ArrowHit)`, rate 1, delay 0 and one audible
layer; a known-brush control shows the fold is not brush-conditional; `Bow`, `BowDraw`, `Throw`
and `Shot` stay at gain 1 at size 0.5. `ArrowHit` was removed from the four gain-1 control lists
in `tests/route.rs:142`, `tests/route.rs:179-187`, `tests/hatoff_gain_delay.rs:59-73` and
`tests/steam_gain.rs:35-48`. No assertion was relaxed.

Foreground commands run on the fixed tree (seven pre-existing compiler warnings, none in a
changed file):

- `cargo fmt` then `cargo fmt --check`: exit 0, no diff from fmt.
- `cargo test --lib audio::tests::arrowhit_gain::`: 3 passed, 0 failed.
- `cargo test --lib audio::route_tests::`: 8 passed, 0 failed.
- `cargo test --lib audio::tests::emit_ranged::`: 2 passed, 0 failed.
- `cargo test --lib audio::tests::hatoff_gain_delay::`: 3 passed, 0 failed.
- `cargo test --lib audio::tests::steam_gain::`: 1 passed, 0 failed.
- `cargo test --lib audio::`: 144 passed, 0 failed (coverage, names, params, caps and all audio
  suites stay green).
- `cargo test --lib sim::`: 667 passed, 0 failed, 9 ignored, 0 measured, 987 filtered out
  (255.39 s), including `golden_trajectory_is_the_same_on_every_platform`. The harness moved this
  command to the background after the foreground timeout; it was started in the foreground and no
  second copy was launched.

## 3. Fail-on-old proof

`src/audio/route.rs` was temporarily restored to the single gain-1 arm
`Bow | BowDraw | ArrowHit | Throw => self.plays(Preset::Arrow),` with all new tests left in place.
`shasum -a 256 src/audio/route.rs` was `5bf30a4e1ec913d550761de4be0e85700270b47bd8247792d3614080f5dca4b8`
immediately before the revert, `e36fec0e6a7e6bc400d7e12c6e0e88c7c8cd4e407a205eb58bc12b98bf92f693`
while reverted, and the identical `5bf30a4e...` after restore. Exact failing output:

```
running 3 tests
test audio::tests::arrowhit_gain::neighbouring_arrow_arms_keep_gain_one ... ok
test audio::tests::arrowhit_gain::arrow_hit_folds_the_bundle_size_gain ... FAILED
test audio::tests::arrowhit_gain::arrow_hit_gain_is_not_brush_conditional ... FAILED

---- audio::tests::arrowhit_gain::arrow_hit_folds_the_bundle_size_gain stdout ----
thread 'audio::tests::arrowhit_gain::arrow_hit_folds_the_bundle_size_gain' (59783797) panicked at src/audio/tests/arrowhit_gain.rs:17:9:
ArrowHit n=0: gain 1

---- audio::tests::arrowhit_gain::arrow_hit_gain_is_not_brush_conditional stdout ----
thread 'audio::tests::arrowhit_gain::arrow_hit_gain_is_not_brush_conditional' (59783798) panicked at src/audio/tests/arrowhit_gain.rs:38:9:
gain moved for Who { brush: Unknown, prop: false, undead: false, wet: false }

test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 1660 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
```

On the old arm the unrelated controls stayed green: `audio::route_tests::` 8 passed,
`audio::tests::emit_ranged::` 2 passed, `audio::tests::hatoff_gain_delay::` 3 passed and
`audio::tests::steam_gain::` 1 passed. The new gain-1 control test passed even while reverted, so
only the two new gain assertions are load-bearing. After restore, `cargo fmt --check` exited 0 and
`audio::tests::arrowhit_gain::` was 3 passed, 0 failed. `git diff --stat fde8993 -- src/audio/route.rs`
shows 2 insertions and 1 deletion, the expected split. No reverted production was left.

## 4. PARITY wording and scripted counts

`PARITY.md` records the landed fold in a new summary paragraph before section 2, in the row-80
folded-arm list at section 2 (`:125`) and in the row-80 bucket note at section 3 (`:183`). Row 4
and row 80 stay `differs` (accepted divergence); no status, count or bucket moves.

Scripted count over `PARITY.md` (awk over the section 2 status column and section 3 bucket
column; bucket labels with longer explanatory suffixes matched by prefix):

```
section2 rows=124 match=81 differs=36 missing=1 invented=6
section3 differs+missing=37 buckets: accepted_divergence=23 accepted_by_the_rule=10 deliberate_addition=4 other=0
```

Buckets are 23/10/4 = 37, as required.

## 5. Performance and line caps

No new state, RNG draw, allocation, effect channel, asset or per-frame work. The affected event
does two f32 operations at route construction through the same builder `Bounce` already uses;
`cargo test --lib audio::tests::no_allocation_after_startup` stays green in the 144-test audio run.

`wc -l`: `src/audio/route.rs` 237 (236 at HEAD, +1; pre-existing over 200, not refactored),
`src/audio/tests.rs` 189 (187), `src/audio/tests/route.rs` 188 (192),
`src/audio/tests/hatoff_gain_delay.rs` 71 (77), `src/audio/tests/steam_gain.rs` 43 (49),
`src/audio/tests/arrowhit_gain.rs` 50 (new), `src/audio/tests/emit_ranged.rs` 72 (unchanged).
All changed or new files are <= 200 lines except the pre-existing `route.rs` overage.

## 6. Scope

Changed files: `src/audio/route.rs`, `src/audio/tests.rs`, `src/audio/tests/route.rs`,
`src/audio/tests/hatoff_gain_delay.rs`, `src/audio/tests/steam_gain.rs`,
`src/audio/tests/arrowhit_gain.rs`, `PARITY.md` and this report. The modified HUD report, both
`crops/` and `docs/briefs/` files, including the later splash brief, were left untouched.
No full gate or `scripts/gate.sh` was run; the coordinator runs it.

Report path: `docs/reports/2026-12-17-arrow-hit-gain-fold.md`.
Summary: the `Who::NONE` `ArrowHit` size gain fold landed through `plays_with`, with foreground
audio tests green and fail-on-old proof above. Two factual errors in the brief or feasibility
report are recorded in section 0, the load-bearing one being the stale branch/HEAD pin; items 3
and 4 are verified readings rather than errors.
