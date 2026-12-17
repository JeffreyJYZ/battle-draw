# 2026-12-17: Splash small-arm brush silence

Implementation of `docs/briefs/2026-12-17-splash-small-arm-silence.md`, rank 2 of
`docs/reports/2026-12-17-next-slice-feasibility-18.md`. One tree, no worktree. Branch
`fix/arrow-hit-gain` at `005ed91234a9316b27dcfbd502c07c7fb7ed6c64`, merge base `fde8993`
with the ArrowHit slice already committed at `005ed91`. No commit, push, tag, PR, capture,
GUI launch or full gate. Full gate is left to the coordinator; this lane ran foreground
targeted tests and fail-on-old only.

## 0. Factual checks and errors found

1. Bundle lines quoted by the brief and feasibility-18 check out verbatim: `c3:7663-7670`
   returns `[]` for `n <= 1.2 && e >= 0 && (E(e) || k(e) > 0 || A(e) || S(e))`; `w` is
   Soldier, Sniper, Flamethrower, Grenadier, Archer, Roman, Knight, Cavalry, Mage, Ninja
   (`:7357-7368`), `E` removes Cavalry and Ninja (`:7392-7394`), `k` names Giant/Dragon
   at 1.25 and Boar at 0.48 (`:7370-7375`), `A` names Cavalry/ApeCavalry/Horse and risen
   variants (`:7377-7385`), `S` names Ape and ZombieApe (`:7386-7388`). No bundle error.
2. **Feasibility-18 §2 rank 2 gives an incomplete live-change brush list.** It names only
   Soldier, Giant, Ape, Boar, Cavalry and Dragon. The bundle's `E` also silences Sniper,
   Flamethrower, Grenadier, Archer, Roman, Knight and Mage, and `A` also silences Horse
   and ApeCavalry; risen Giant/Boar/Ape/Cavalry variants arrive as `undead` on the same
   brush. All 15 live brushes are silenced here and pinned in the new test. The cited
   bundle lines are correct, so this is an incomplete summary, not a wrong citation.
3. **Feasibility-18 §2's test target conflicts with brief line 19.** It says to add the
   cases to `src/audio/tests/route.rs`, which is 188 lines; the roughly 25 added case
   lines would breach the 200-line cap. A new `src/audio/tests/splash_silence.rs` module
   was wired in `src/audio/tests.rs` instead. No source file was refactored to save lines.
4. The feasibility's fail-on-old note is confirmed: `Who::new`, `Brush` and `Route::silent`
   exist on the ArrowHit-slice head, and the new test names no new symbol.
5. Brief line 13 checks out exactly (branch, merged #175 base, ArrowHit gain committed
   first). Verified emitter facts: `sim/toss.rs:137-138`, `sim/water_life.rs:128-135` and
   `sim/attack.rs:104-106` emit with `voices::who`; `sim/projectile_arrow.rs:113-115` and
   `sim/terrain_peel.rs:28` emit without a `who` and stay audible. No other error found.

## 1. Production change

`src/audio/source.rs` gains one method, `Who::splash_silent()`, encoding the bundle's
`E || k > 0 || A || S` set over this port's brushes. It requires `known()` for the
bundle's `e >= 0`; Unknown keeps the `e < 0` branch. Risen variants are covered by the
base brush because the port carries `undead` separately.

`src/audio/route.rs` `Splash` arm adds one branch and one comment line:

```rust
if size > 1.2 {
    self.plays_with(Preset::Splash, (size / 2.0).min(1.3), 1.0)
} else if who.splash_silent() {
    Route::silent(Preset::Splash)
} else {
    // unchanged named splash layer
}
```

The silent route keeps `Preset::Splash` as its first named preset for tests, starts no
voice, and leaves the audible layer's `Voice::Splash` limiter key, gain
`min(1, 0.4 + 0.6 * n)` and `R(n)` rate untouched. No emitter, `Sfx`, bank, asset, RNG
draw or sim path was edited. `ArrowHit`, `Ui`, `Spark`, deflect, `wild` and every other
deferred or landed arm stay unchanged.

## 2. Tests and foreground results

New `src/audio/tests/splash_silence.rs` (wired in `src/audio/tests.rs`) pins all 15 silent
brushes at `n` = 0.0, 0.6 and 1.2 (`audible == false`, zero voices, `Preset::Splash`
identity); audible controls for Ninja, Piranha, Slime, Rat, Zombie and scenery at 0.6;
`Who::NONE` at 0.6 with gain 0.76; the `n = 1.3` big arm at gain 0.65 for Soldier and
Ape; and nearby `IceCrack`, `IceBreak`, `Steam` and `Tongue` arms keeping their presets.

Two pre-existing `src/audio/tests/names.rs` fixtures used `Who::new(Brush::Soldier)` for a
small `Splash` and failed by design after the rule landed. Both were changed to
`Who::new(Brush::Piranha)`, an audible control source; every assertion in both tests is
byte-identical. The first `cargo test --lib audio::` run recorded 146 passed and exactly
these 2 failures; after the fixture-source change it recorded 148 passed, 0 failed.

Foreground commands, all exit 0 on the fixed tree unless noted (seven pre-existing
warnings in unrelated files: `chrome_controls_tests.rs`, `e2e_hover_tests.rs`,
`arm_layer.rs`, `terrain_ice_stroke_tests.rs`):

- `cargo fmt` then `cargo fmt --check`: no diff, import order clean.
- `cargo test --lib audio::tests::splash_silence::`: 4 passed, 0 failed.
- `cargo test --lib audio::route_tests::`: 8 passed, 0 failed.
- `cargo test --lib audio::tests::arrowhit_gain::`: 3 passed, 0 failed.
- `cargo test --lib audio::`: 148 passed, 0 failed, including
  `audio::tests::no_allocation_after_startup`.
- `cargo test --lib sim::battle::tests::landing_tests::`: 5 passed, 0 failed.
- `cargo test --lib sim::battle::tests::splash_tests::`: 5 passed, 0 failed.
- `cargo test --lib sim::water_life::tests::`: 6 passed, 0 failed.
- `cargo test --lib sim::projectile_arrow::landing_tests::`: 2 passed, 0 failed.
- `cargo test --lib sim::projectile_arrow::mine_tests::`: 5 passed, 0 failed.

Two initial sim filters used wrong module paths and matched zero tests; the corrected
paths above are the ones that ran the suites. No gate or `scripts/gate.sh` was run.

## 3. Fail-on-old proof

`src/audio/route.rs` alone was restored to the pre-slice `Splash` arm; its SHA-256 was
`5bf30a4e1ec913d550761de4be0e85700270b47bd8247792d3614080f5dca4b8` while reverted, the
same value recorded for the fixed ArrowHit tree in the rank-1 report. The fixed file was
`024bf6359e5d7339899473330987349e20f1b7c95cbbaf19808f51d728c16663` immediately before
and byte-identically again after restore. Exact failing output from the reverted tree:

```
running 4 tests
test audio::tests::splash_silence::brushes_outside_the_set_keep_the_small_splash ... ok
test audio::tests::splash_silence::nearby_preset_voices_are_unchanged ... ok
test audio::tests::splash_silence::unknown_source_and_big_splash_stay_audible ... ok
test audio::tests::splash_silence::small_splash_is_silent_for_the_bundle_brush_set ... FAILED

failures:

---- audio::tests::splash_silence::small_splash_is_silent_for_the_bundle_brush_set stdout ----

thread 'audio::tests::splash_silence::small_splash_is_silent_for_the_bundle_brush_set' (59819282) panicked at src/audio/tests/splash_silence.rs:32:13:
Soldier n=0 started a small splash
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    audio::tests::splash_silence::small_splash_is_silent_for_the_bundle_brush_set

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 1663 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
```

After restore, `cargo fmt --check` exited 0, `audio::tests::splash_silence::` was 4 passed
and `audio::route_tests::` was 8 passed. No reverted production was left on disk.

## 4. PARITY wording and scripted counts

`PARITY.md` records the landed rule in a new section-1 paragraph after the ArrowHit
paragraph, in the row-80 `Audio sound set` folded-arm text at section 2, and in the row-80
bucket note at section 3. Row 4 and row 80 stay `differs` (accepted divergence); no
status, count or bucket moves.

Scripted count over `PARITY.md` (awk over the section 2 status column and section 3 bucket
column; status ids and bucket ids include the `80a/80b/80c` sub-rows, longer bucket labels
matched by prefix):

```
section2 rows=124 match=81 differs=36 missing=1 invented=6
section3 differs+missing=37 buckets: accepted_divergence=23 accepted_by_the_rule=10 deliberate_addition=4 other=0
```

Buckets are 23/10/4 = 37, as required.

## 5. Performance and line caps

No new state, RNG draw, allocation, effect channel, asset or per-frame work. One boolean
over the source brush runs at route construction; the silent route fills a fixed array and
starts zero voices. The big and small arm gains, rate, limiter key, sim RNG and golden
trajectory mechanics are untouched (no sim source changed). `no_allocation_after_startup`
stays green in the 148-test audio run.

`wc -l`: `src/audio/route.rs` 240 (237 before this slice, +3; pre-existing over 200, not
refactored), `src/audio/source.rs` 171 (150, +21), `src/audio/tests.rs` 191 (189, +2),
`src/audio/tests/names.rs` 289 (unchanged), `src/audio/tests/splash_silence.rs` 97 (new),
`PARITY.md` 273 (271, +2). Every changed or new source/test file is at or under 200 lines
except the pre-existing `route.rs` overage.

## 6. Scope

Changed files: `src/audio/route.rs`, `src/audio/source.rs`, `src/audio/tests.rs`,
`src/audio/tests/names.rs`, `src/audio/tests/splash_silence.rs` (new), `PARITY.md` and this
report. The modified HUD report, `crops/`, both brief files including this one's brief, and
the ArrowHit committed base were left untouched. No commit, push or full gate was run;
the coordinator runs the gate.

Report path: `docs/reports/2026-12-17-splash-small-arm-silence.md`.
Summary: the bundle's brush-conditioned small-`Splash` silence landed with four new
foreground-green tests, byte-identical fail-on-old restoration, script-checked PARITY
counts, and two factual/guidance corrections recorded in section 0.
