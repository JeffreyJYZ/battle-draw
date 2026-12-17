# 2026-12-17: Hit and ricochet preset gain folds

Implementation of `docs/briefs/2026-12-17-hit-presets-gain-fold.md`, the rank-1 slice from
`docs/reports/2026-12-17-next-slice-feasibility-17.md`. One tree, no worktree. No commit, push,
tag, PR, capture, GUI launch or full gate. Full gate is left to the coordinator; this lane ran
foreground targeted tests and fail-on-old only.

## 0. Factual errors found in the brief or feasibility report

1. **Pinned HEAD is stale.** Brief lines 3, 14 and 30 and feasibility line 4 name PR #173 head
   `6cca0aa` on `fix/bounce-gain-fold`. Actual `HEAD` is `13220f3a` on the already-created
   `fix/hit-presets-gain-fold`; `6cca0aa1669ffcd030a9d95d5d0900dc0c97a162` exists as an object
   but is not an ancestor of HEAD (`git merge-base --is-ancestor 6cca0aa HEAD` answers 1). It is
   the pre-squash PR head; the landed #173 is `1259c7c` and `origin/main` has moved to it, so the
   feasibility report's `d290ee7` / "PR #173 is open" state is also stale. The three source files
   are byte-identical between `6cca0aa` and HEAD, so the fail-on-old result below is the same
   result the brief's pinned SHA would give. Proof was run against the real HEAD tree.
2. **Wrong wiring path.** Feasibility line 69 says `src/audio/tests/route.rs` is "already wired in
   `src/audio/tests.rs`". It is wired in `src/audio.rs:418-420` as
   `#[path = "audio/tests/route.rs"] mod route_tests;`. Test names are `audio::route_tests::*`,
   not `audio::tests::route::*`; a filter using the report's implied path runs **0 tests**. The
   correct filter was used after checking `cargo test --lib audio::tests::route::` returned 0.
3. **`Bounce` is not a gain-1 control.** Feasibility line 72 lists `Bounce` with `Shot`, `Bow`,
   `ArrowHit` and `HatOff` as controls that "keep their gains and presets". Since #173 `Bounce`
   folds `0.25 + 0.75 * min(1, n)` (`route.rs:167`, `c3:7497-7498`), so at n = 0.5 its gain is
   0.625, not 1. Including it as a gain-1 control makes the new test fail for a landed slice
   unrelated to this one. It was dropped from the control list; the other four stay.
4. **Line estimates were low.** Feasibility lines 112-113 predict `route.rs` 227 → 228 and
   `tests/route.rs` 145 → "about 170". Actual: 227 → 229 (one comment plus the extra arm) and
   145 → 190. `emit_ranged.rs` stays 72, not 73; the corrected doc comment kept three lines.
   No file newly crosses 200 lines except the pre-existing `route.rs` overage.
5. Feasibility item 2 is **correct**: `emit_ranged.rs:56-58` did claim size rode on rate in a
   gain-only arm. The comment is corrected here. Bundle lines `c3:7455-7462` and `c3:6411`
   quoted by the brief and report check out verbatim; so do the three `Who::NONE` emitters
   (`projectile_step.rs:74/77`, `:157/161/164`, `projectile_flame.rs:147/150`) and their sizes.

## 1. Production change

`src/audio/route.rs:162` was `BulletHit | Ricochet => self.plays(Preset::Hit),` at gain 1.
Split into two arms through the existing `plays_with` helper (`route.rs:150-152`):

```rust
// `c3:7455-7462`: the two Hit arms fold size into gain; `Who::NONE` takes `e < 0`.
BulletHit => self.plays_with(Preset::Hit, (0.6 + 0.4 * size).min(1.3), 1.0),
Ricochet => self.plays_with(Preset::Hit, (size + 0.2).min(1.0), 1.0),
```

Bundle authority: `c3:7455-7458` gives both `BulletHit` names `min(1.3, 0.6 + 0.4 * n)`;
`c3:7459-7462` gives `Ricochet` `min(1, n + 0.2)` when `e < 0` and `min(1, n)` otherwise. All
three reachable emitters pass `Who::NONE`, the bundle's `e < 0` branch, so no per-brush arm was
added. `Layer::of_event` (`route/layer.rs:46-56`) keeps `Key::Event` and `Preset::Hit`, so limiter
identity, preset, audibility, emitter sizes, sim RNG and the golden digest are untouched.
`Bounce`, `Steam`, `HatOff`, Spark and deflect are unchanged.

`src/audio/tests/emit_ranged.rs:56-58`: the false claim that size rides on rate is replaced with
the gain-only reading and its `c3:7459-7462` citation; the wall bound at `:71` moves from
`in_level(gain(&m), 0.25, 1.0)` to `... 0.8`. The damage-30 body-hit bound at `:37` stays 1.0.

## 2. Tests and foreground results

`src/audio/tests/route.rs` gains `hit_presets_fold_the_bundle_size_gain`, writing `Layer::gain`
directly (never the mixer's jittered last voice). It pins `BulletHit` at n = 0 → 0.6, 0.5 → 0.8,
1 → 1.0, 1.5 → 1.2 and the 1.3 cap; `Ricochet` (Who::NONE) at 0.5 → 0.7, 0.6 → 0.8, 1 → 1.0
and the 1.0 cap; one audible Hit layer; and gain-1 preset controls `Shot`, `Bow`, `ArrowHit`,
`HatOff`.

Foreground commands run on the fixed tree (all clean; the 7 pre-existing compiler warnings are
unchanged and none is in a changed file):

- `cargo fmt` then `cargo fmt --check`: exit 0, no diff from fmt.
- `cargo test --lib audio::route_tests::` → 8 passed, 0 failed.
- `cargo test --lib audio::tests::emit_ranged::` → 2 passed, 0 failed.
- `cargo test --lib audio::` → 137 passed, 0 failed (coverage, names, params, caps and all audio
  suites stay green with no assertion relaxed).
- `cargo test --lib sim::` → 667 passed, 0 failed, 9 ignored (82.81 s); includes the golden
  trajectory digest test and every projectile/step emitter.

## 3. Fail-on-old proof

`src/audio/route.rs` was temporarily restored to the single gain-1 arm `BulletHit | Ricochet =>
self.plays(Preset::Hit),` with the new tests left in place. Exact output:

```
test audio::route_tests::hit_presets_fold_the_bundle_size_gain ... FAILED
thread '...' panicked at src/audio/tests/route.rs:154:9:
BulletHit n=0: 1
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1655 filtered out; finished in 0.00s

test audio::tests::emit_ranged::a_wall_stop_ricochets ... FAILED
thread '...' panicked at src/audio/tests/emit_ranged.rs:71:5:
ricochet 0.23457861
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1655 filtered out; finished in 0.01s
```

Both targeted tests compile against the old arm; only the new gain assertions and the corrected
wall bound go red. Then `route.rs` was restored. `shasum -a 256 src/audio/route.rs` was
`aad81c0b7256ab0227d25c54e3ca42c14583f80094dd91803d2b5fe99af9d347` immediately before the
temporary revert and the identical value after restore. The post-restore `cargo fmt --check` and
137-audio-test run above were performed on the restored tree. No reverted production was left.

## 4. PARITY wording and scripted counts

`PARITY.md` records the landed folds in a new summary paragraph before section 2, in the row-80
folded-arm list at section 2 (`:119`), and in the row-80 bucket note at section 3 (`:175`). Status,
count and bucket are unchanged. Row 80 and row 4 stay `differs` (accepted divergence).

Scripted count over `PARITY.md` (awk over section 2 status column and section 3 bucket column;
bucket labels include longer explanatory suffixes, matched by prefix):

```
section2 rows=124 match=81 differs=36 missing=1 invented=6
section3 differs+missing=37 buckets: accepted_divergence=23 accepted_by_the_rule=10 deliberate_addition=4 other=0
```

The "other" line is zero after prefix normalisation; raw bucket values are `accepted divergence`
(22), `accepted divergence: feature-complete` (1), `accepted by the rule` (9),
`accepted by the rule: feature-complete ...` (1) and `deliberate addition` (4). Buckets are
23/10/4 = 37, as required.

## 5. Performance and line caps

No new state, RNG draw, allocation, effect channel, asset or per-frame work. Each affected event
does two f32 operations at route construction through the same builder `Bounce` already uses;
`cargo test --lib audio::tests::no_allocation_after_startup` stays green.

`wc -l`: `src/audio/route.rs` 229 (227 at HEAD, +2; pre-existing over 200, not a new class of
overage, not refactored), `src/audio/tests/route.rs` 190 (was 145), `src/audio/tests/emit_ranged.rs`
72 (unchanged). All changed or new source/test files are <= 200 lines except that pre-existing
`route.rs` overage.

## 6. Scope

Changed files: `src/audio/route.rs`, `src/audio/tests/route.rs`,
`src/audio/tests/emit_ranged.rs`, `PARITY.md`, and this report. `docs/reports/2026-12-14-hud-pass.md`,
`crops/` and the brief were left untouched. No full gate or `scripts/gate.sh` was run; the
coordinator runs it.

Report path: `docs/reports/2026-12-17-hit-presets-gain-fold.md`.
Summary: both `Who::NONE` `Preset::Hit` gain folds landed through `plays_with`, with fail-on-old
and foreground audio/sim tests green. Four factual errors in the brief or feasibility report are
recorded in section 0, the load-bearing one being the wrong test-module wiring path.
