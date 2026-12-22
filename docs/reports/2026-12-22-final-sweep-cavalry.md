# Final sweep: Cavalry wet Engage melee/walk and trample hold

Date 2026-12-22. Branch `fix/final-sweep-cavalry`, cut from `origin/main` `eac5270`
(PRs #199-#206 merged). One tree, no worktree. Findings 2 and 4 of
`docs/reports/2026-12-22-final-defect-sweep-main.md`.

## Bundle facts (read directly)

`docs/research/assets/c3e6031.pretty.js`, Cavalry def `H` at `:15605`, brain `:15664-15769`.

- **Wet Engage** (`:15729-15743`): `water.cells > 0 && wetAt && d <= 380` sets `Engage`, writes
  `face = atan2(c, o)`, then `d > radius[i] + radius[n] + 8` walks toward the target with
  `h.c(..., H.walkSpeed, ...)`, else `cooldown <= 0 && X(t, i, n, o/d, c/d)`.
  `H.walkSpeed = 75`, `H.runSpeed = 150` (`:15621-15622`). No trample anywhere in this branch.
- **`X`** (`:15888-15900`) is the ordinary targeted blow: shield/damage resolve, `Strike` sound,
  `attack = 1`, a cooldown, and a 50% `subState = 2` recoil. It is not the radial sweep.
- **Trample** is `v()` (`:307-364`), called from the Charge branch (`:15763-15769`).
- **Hold branch** (`:15701-15720`): while `time < timer` it sets the hold goal, then
  `return void (e >= minSpeed && !wet && v(...))`. It re-runs the trample gate but **never writes
  `subState` or `timer`**. The re-arm `v(...) > 0 && (subState = 1, timer = ...)` is `:15763-15766`,
  the base Charge branch, reached only after `subState = 0` at `:15719`.
  `v()` itself (`:307-364`) touches neither field.

## Finding 2: confirmed and fixed

The port sent wet Cavalry in `Engage` to `attack::attack`, whose `Special::Toss` dispatch ran
`trample::run` with no wetness check. It was stronger than the reference: area damage, toss, stun
and slowdown instead of one targeted blow. The port also walked at `step_speed` (`runSpeed` 150)
where the bundle uses `walkSpeed` 75.

Production changes:

- `src/sim/cavalry.rs`: `ENGAGE_PAD = 8.0` (`:15733`); the Charge's melee fallback and the wet
  Engage now share one `melee(..., pad)` helper, the Charge keeping `CONTACT_PAD = 10` (`:15768`)
  and Engage using 8. New `engage()` honours a live hold (`:15701-15720`), clears an expired one,
  and never runs the trample.
- `src/sim/step.rs`: the `Engage` dispatch routes Cavalry to `cavalry::engage`, every other brush
  (Boar included) still to `attack::attack`.
- `src/sim/step_move.rs`: Cavalry in `Engage` walks at the def's `walkSpeed` (75) instead of the
  generic run speed (150).

New tests:

- `wet_engage_lands_one_melee_blow_and_never_tramples`: two foes in the sweep's front half-plane,
  water under the Cavalry. The target loses HP, the second victim is untouched and `stats.impacts`
  does not move.
- `wet_engage_walks_at_walk_speed_not_run_speed`: 60 ticks at 300 px, settled speed inside
  `50..100` (measured 75; the old code gave 150).
- `dry_charge_and_the_boar_still_trample`: a dry Charge still hits both victims (`impacts + 2`),
  and a Boar in `Engage` still tramples through `attack::attack`.

## Finding 4: factual error in the sweep report and the brief

The report and brief say the bundle's hold branch re-arms `subState` and the timer on every later
hit. It does not: `:15713-15717` returns right after re-running the gate, and the only re-arm is
`:15763-15766`, after the hold has expired. The port's `sub_state == 0` guard therefore already
reproduces the bundle exactly: a hit during a live hold does not refresh it, and the expiry-tick
hit re-arms it. Dropping the guard, as the brief asks, would make the hold extend on every hit for
ever and would draw extra `rng.range(0.8, 1.25)` values the bundle never draws, moving the golden.

No production change made. Added `a_live_trample_hold_is_not_refreshed_by_later_hits`: a hit at
`timer = 5.0` leaves the timer at exactly 5.0, and a hit at `timer = time` re-arms it.

## Fail-on-old (production reverted to `eac5270`, tests kept)

SHA-256 of the fixed tree before the revert, and of the restored tree after it:

| file | fixed sha256 | old sha256 (`eac5270`) |
|---|---|---|
| `src/sim/cavalry.rs` | `e8780e5baa37b27613921d178b8e70d49dc4da406e89ce483532ae0dd0612a28` | `5f3b9a5a965f2e74a949b9c1066c8ebfce10f54031b1ff118d2f9771316c9400` |
| `src/sim/step.rs` | `af3ea06f96d393087cd44c41a6ad0e5129343907639324385fa882066b52e0b8` | `80b328351e8ef557ee462587d8be3d50c6e1408dc5a5b76c7108270aa346a245` |
| `src/sim/step_move.rs` | `d065e59fe69314f8c2f7e86d97386cd76b2d3e1fc79e72d1550b4d913c9e2f6a` | `36219d4881f22a5c8980e96b1621ce00365e296dd2ef5ce9d2a1521993b9655b` |

After restoring the fixed files, `shasum -a 256` printed the three fixed digests above again,
byte-identical. `cargo test --lib wet_engage` on the fixed tree: 2 passed.

Red output on the old tree (`cargo test --lib wet_engage`):

```
running 2 tests
test sim::cavalry::strike_tests::wet_engage_walks_at_walk_speed_not_run_speed ... FAILED
test sim::cavalry::strike_tests::wet_engage_lands_one_melee_blow_and_never_tramples ... FAILED

---- sim::cavalry::strike_tests::wet_engage_walks_at_walk_speed_not_run_speed stdout ----
thread 'sim::cavalry::strike_tests::wet_engage_walks_at_walk_speed_not_run_speed' panicked at src/sim/cavalry_strike_tests.rs:71:5:
wet Engage speed 150

---- sim::cavalry::strike_tests::wet_engage_lands_one_melee_blow_and_never_tramples stdout ----
thread 'sim::cavalry::strike_tests::wet_engage_lands_one_melee_blow_and_never_tramples' panicked at src/sim/cavalry_strike_tests.rs:52:5:
assertion `left == right` failed: wet Engage hit a second victim
  left: 999961.2
 right: 1000000.0

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1843 filtered out
```

## Targeted runs on the fixed tree

Raw `cargo test --lib` per filter, foreground, no pipe:

- `cavalry`: 24 passed, 0 failed.
- `trample`: 18 passed, 0 failed.
- `attack`: 45 passed, 0 failed.
- `state`: 44 passed, 0 failed.
- `step_move`: 9 passed, 0 failed.
- `determinism`: 2 passed, 0 failed, including `golden_trajectory_is_the_same_on_every_platform`.

**Golden digest did not move**, so it was not re-recorded. `cargo fmt --check` is clean.

## Line counts (`wc -l`)

```
173 src/sim/cavalry.rs
194 src/sim/cavalry_tests.rs
199 src/sim/cavalry_strike_tests.rs
288 src/sim/step.rs
484 src/sim/step_move.rs
```

`step.rs` and `step_move.rs` are pre-existing over-cap files with minimal edits; every new or
fully changed file is at or under 200.

## Changed files

- `src/sim/cavalry.rs`
- `src/sim/cavalry_tests.rs`
- `src/sim/cavalry_strike_tests.rs`
- `src/sim/step.rs`
- `src/sim/step_move.rs`
- `docs/reports/2026-12-22-final-sweep-cavalry.md` (this report)

No existing report or brief was edited, and Cargo, vendor, HUD report, crops and formation,
animation and editor files are untouched.

## Left for the coordinator

The full gate (`scripts/gate.sh`) was not run, per the brief. Remaining approximations in the wet
Engage path, unchanged here and outside this brief: at contact the port keeps steering into the
target where the bundle stops at `d <= r+r+8`, and `X`'s `rng.range(0.8, 1.25)` cooldown is the
port's fixed def cooldown, the same approximation the Charge's melee already carries.
