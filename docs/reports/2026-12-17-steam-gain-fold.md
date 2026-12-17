# 2026-12-17: Steam preset gain fold

Implementation of `docs/briefs/2026-12-17-steam-gain-fold.md`, the rank-2 slice from
`docs/reports/2026-12-17-next-slice-feasibility-17.md`. One tree, no worktree. Base is `be84ce3`
on `fix/audio-gain-batch`, the squashed landing of PR #174. No commit, push, tag, PR, capture,
GUI launch or full gate. Full gate is left to the coordinator; this lane ran foreground targeted
tests and fail-on-old only.

## 0. Factual findings in the brief or feasibility report

1. **Wrong helper in the brief (load bearing).** Brief lines 27 and 7 say to apply the fold "via
   existing `plays_with` helper". `Steam` is not a `plays_with` arm. It is a named voice arm,
   `Named::new(Layer::new(Voice::Steam)).route(who)` at `route.rs:185`, whose `Layer::new`
   (`route/layer.rs:32-42`) sets `key: Key::Voice(Voice::Steam)`, `voice: Some(Voice::Steam)` and
   the bank's `empty` flag. `plays_with` builds `Layer::of_event` (`route/layer.rs:46-56`), which
   sets `key: Key::Event(event)` and `voice: None`. Re-routing through it would move the 0.1 s
   limiter key off `Voice::Steam` and break the gated-name, caps and coverage tests
   (`names.rs:102`, `tests/gates.rs:62`, `tests/caps.rs:80`). The feasibility report rank 2 is
   correct: chain `.gain(...)` on that layer. That is what landed.
2. **Stale line number in the feasibility report.** Its line 86 cites `src/audio/route.rs:183`
   for the `Steam` arm. At the merged #174 base that arm is at `route.rs:185`; the two-line
   drift comes from the Hit-fold comment and split arm added by #174. Bundle lines
   `c3:7483-7484` and the `18/26`, `0.8` and `1.0` emitter magnitudes check out verbatim.
3. **Stale PR state in the feasibility report.** Its lines 4-6 and 32 describe #173 as open on
   `6cca0aa` and #172 as `origin/main` `d290ee7`. At this base both #173 (`1259c7c`) and #174
   (`be84ce3`) have merged, and `PARITY.md:34` correctly records the Bounce fold. This is a
   snapshot fact, not a current error in `PARITY.md`.
4. **Brief line 19 line cap is accurate.** `route.rs` was 229 lines at `be84ce3`. The final file
   is 233; no unrelated routing was refactored.

## 1. Production change

`src/audio/route.rs:184-189`:

```rust
// `steam` (`:7225`) folds `min(1.3, 0.5 + 0.5 * n)` (`:7483-7484`);
// `ice-crack` (`:7304`) and `ice-break` (`:7305`) keep their own arms.
Steam => {
    let layer = Layer::new(Voice::Steam).gain((0.5 + 0.5 * size).min(1.3));
    Named::new(layer).route(who)
}
```

Bundle authority: `c3:7483-7484` is `return [l("steam", Math.min(1.3, 0.5 + 0.5 * n))];`.
The fold is applied at route construction through `Layer::gain` (`route/layer.rs:72-75`), the
same builder the Splash, Bounce and Hit folds use. Preset, voice, limiter key, rate, delay,
`Who` gating, emitter magnitudes, sim RNG, draw order and the golden digest are untouched.

Reachable magnitudes: `projectile_flame.rs:34` passes `18/26` for deep water (gain 0.8461538),
`:39` passes `0.8` for live ice (gain 0.9), and `water_life.rs:91` passes `(26 + radius)/26`
(gain 1 for every shipped radius). `names.rs:102` at n = 1 stays gain 1 on both trees.

## 2. Tests and foreground results

New file `src/audio/tests/steam_gain.rs` (49 lines), wired at `src/audio/tests.rs:184-185` as
`#[path = "tests/steam_gain.rs"] mod steam_gain;`. The test filter is
`audio::tests::steam_gain::`. It reads `Layer::gain`, never the mixer's jittered last voice, and
pins n = 0 -> 0.5, 0.5 -> 0.75, 18/26 -> 0.8461538, 0.8 -> 0.9, 1 -> 1.0, and the 1.3 cap at
n = 1.6 and 2.0. It also pins one audible layer with `Preset::Splash`, `Some(Voice::Steam)`,
rate 1, delay 0, and gain-1 controls for `Shot`, `Bow`, `ArrowHit`, `HatOff`, `MineArm` and
`Split`. `BulletHit` and `Bounce` are deliberately excluded from gain-1 controls because their
own landed folds make them non-1 at n = 0.5.

Foreground commands on the fixed tree, all clean. The seven compiler warnings are pre-existing
and none is in a changed file:

- `cargo fmt` then `cargo fmt --check`: exit 0, no diff from fmt.
- `cargo test --lib audio::tests::steam_gain::` -> 1 passed, 0 failed.
- `cargo test --lib audio::route_tests::` -> 8 passed, 0 failed.
- `cargo test --lib audio::` -> 138 passed, 0 failed, including `no_allocation_after_startup`,
  every gate/caps/name test and the two earlier gain-fold tests.
- `cargo test --lib sim::` -> 667 passed, 0 failed, 9 ignored (82.17 s), including
  `determinism_tests::golden_trajectory_is_the_same_on_every_platform`.

## 3. Fail-on-old proof

Only `src/audio/route.rs` was temporarily restored to the old gain-1 arm; the new test and all
other files stayed in place. Exact output of `cargo test --lib audio::tests::steam_gain::`:

```
test audio::tests::steam_gain::steam_folds_the_bundle_size_gain ... FAILED

thread 'audio::tests::steam_gain::steam_folds_the_bundle_size_gain' (59597645) panicked at src/audio/tests/steam_gain.rs:21:9:
Steam n=0: 1
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1656 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
```

The test compiles against the old arm and only the new gain assertions go red; `n = 1` is green
on both trees. `shasum -a 256 src/audio/route.rs` was
`23635177eea64ebd7283d3e6890fa7d3cfa65fbfe6479f30b6b658b2f015c7df` immediately before the
temporary revert, `aad81c0b7256ab0227d25c54e3ca42c14583f80094dd91803d2b5fe99af9d347` while
reverted, and the first value again after restore. The reverted value matches the pre-revert
value recorded in `docs/reports/2026-12-17-hit-presets-gain-fold.md`, which is the byte-identical
#174 arm set. Post-restore `cargo fmt --check`, the 1-test filter, the `names.rs:100` control and
the 138-audio-test run above were all green. No reverted production was left.

## 4. PARITY wording and scripted counts

`PARITY.md` records the fold in a new summary paragraph before section 2, in the row-80
folded-arm list at section 2, and in the row-80 bucket note at section 3. Status, count and
bucket are unchanged. Row 4 and row 80 stay `differs` (accepted divergence).

Scripted count over `PARITY.md` (awk over the section 2 status column and the section 3 bucket
column, with bucket labels normalised by prefix):

```
section2 rows=124 match=81 differs=36 missing=1 invented=6
section3 differs+missing=37 buckets: accepted_divergence=23 accepted_by_the_rule=10 deliberate_addition=4 other=0
```

Buckets are 23/10/4 = 37, as required.

## 5. Performance and line caps

No new state, RNG draw, allocation, effect channel, asset or per-frame work. Each affected event
does one `min` and one multiply-add at route construction through the existing builder;
`audio::tests::no_allocation_after_startup` stays green.

`wc -l`: `src/audio/route.rs` 233 (229 at the base, +4: two comment lines plus the block form
that keeps the expression under rustfmt's width), a pre-existing over-200 file whose overage
grows but is not a new class; not refactored. `src/audio/tests/route.rs` 190, unchanged.
`src/audio/tests.rs` 185 (was 183), `src/audio/tests/steam_gain.rs` 49 new, `PARITY.md` 267.
All changed or new source and test files are <= 200 lines except that pre-existing `route.rs`
overage. The steam test was first drafted into `tests/route.rs`, which pushed it to 236 lines;
it was moved to its own <= 200-line file before any verification run, so the final tree keeps
that file under the cap.

## 6. Scope

Changed files: `src/audio/route.rs`, `src/audio/tests.rs`, `src/audio/tests/steam_gain.rs`,
`PARITY.md`, and this report. `docs/reports/2026-12-14-hud-pass.md`, `crops/`, both untracked
briefs and every other existing report were left untouched. No full gate or `scripts/gate.sh`
was run; the coordinator runs it.

Report path: `docs/reports/2026-12-17-steam-gain-fold.md`.
Summary: the `Steam` size gain fold landed on its named voice at `c3:7483-7484` without moving
the limiter key, with a red-then-green fail-on-old log and foreground audio and sim tests green.
Section 0 records four factual findings on the brief and feasibility report, the load-bearing
one being that `Steam` cannot use `plays_with`.
