# 2026-12-17: Arrow 50 % mine arm

Implementation of `docs/briefs/2026-12-17-arrow-mine-arm.md`. One tree, no worktree,
branch `fix/arrow-mine-arm` at `59ca5be` (PR #159 deep-water landing). No commit, push,
tag, PR, GUI launch, capture or full gate in this lane.

## 1. Bundle facts and report corrections

Verified against `docs/research/assets/c3e6031.pretty.js`:

- `c3:3907`: deep-water gate is recomputed as `water.cells > 0 && depthAt(n,o) >= K.d`.
- `c3:3908`: sound is `Splash` at `0.6` when deep, else `ArrowHit` at `0.5`.
- `c3:3909-3912`: a ternary picks the puff on deep water; its **false (dry) branch** adds
  the stuck-arrow decal at `:3911` and calls `Object(U.a)(t, n, o)` at `:3912`.
- `c3:3478`: `U = n(615)`; `c3:20024-20025`: module 615 exports `a = j`.
- `c3:20098-20102`: `j` first requires `t.mines.nearest(e, n, c.b, !0) >= 0`, **then**
  rolls `t.rng.next() < A`, then calls `E(t, e, n, 0, -1)`.
- `c3:14330-14331`: module 526 exports `b = l = 9.45` (`c3:14370`); `h = l + 4 = 13.45`
  (`c3:14371`) is exported as `a` and is the body-contact pad, not the arrow arm reach.
- `c3:20037`: `m = 0.4` fuse; `c3:20054`: `A = 0.5`; `c3:20080-20086`: `E` arms with `m`
  and emits `MineArm` at magnitude `1`.

**Factual errors found in `docs/reports/2026-12-17-next-slice-feasibility-7.md`:**

1. §2 rank 2 places the arm "after the sound/puff arm" with no dry-only gate, but
   `c3:3912` is inside the dry branch of the `c3:3909` ternary. Implementing the
   report's snippet would arm mines on deep-water landings, which the bundle does not.
   This lane gates the arm on `!deep`; brief line 9 requires the bundle's arm/non-arm
   choice.
2. §2 rank 2 rolls RNG **before** checking for a mine (`if w.rng.next_f32() < 0.5 { if let
   Some(p) = nearest_unarmed(...) }`). Bundle `j` checks `nearest` first, so a landing
   with no nearby mine spends no draw. The report's order would shift unrelated RNG draws
   and contradict brief line 7. This lane checks `nearest_unarmed` first.
3. §2 rank 2 cites `A = 0.5` as `c3:20039`; that line is `y = 0.15`. `A = 0.5` is at
   `c3:20054`. `m = 0.4` at `c3:20037` and `c.b = 9.45` at `c3:14370` check out.
4. §2 rank 2 describes the result as "an arrow landing within 9.45 px" without the dry
   condition; the live rule is a **dry** landing. Its warning against `MINE_ARM_PAD`
   13.45 is correct and was kept.
5. §0 item 5 says rows 4 and 58 name the arrow's perch/decal/oil/blind arms. Only row 4
   does; row 58 records mine/barrel blast arming and the barrel shot's 9 s arrow fuse.
   Both rows were still updated, as the brief names them.

No factual error found in the brief itself; its branch, HEAD, file set, line-cap,
no-gate and fail-on-old requirements all check out.

## 2. Production change

`src/sim/projectile_arrow.rs` (155 lines, was 135):

- New `pub(super) const ARROW_MINE_ARM_CHANCE: f32 = 0.5` with the `c3:20054` citation.
- Imports `MINE_ARM_FUSE`, `mine_state` and `MINE_RADIUS`.
- The landing `else` now has an `else` on `if deep`. On dry ground it calls
  `mine_state::nearest_unarmed(w, at, MINE_RADIUS)`, rolls `w.rng.next_f32()` only when a
  mine is found, and on a pass calls `mine_state::arm(w, p, MINE_ARM_FUSE)` plus
  `w.sounds.emit_at(Sfx::MineArm, 1.0, p.x, w.w)`.
- Deep-water Splash sound, puff and ripple, dry `ArrowHit` at 0.5, body-hit, prop-hit,
  eye-shot and perch paths are byte-unchanged. No new state, field, asset or draw channel.

## 3. Tests

New `src/sim/projectile_arrow_mine_tests.rs` (149 lines) hooked from `projectile_arrow.rs`.
Seeds use the port's SplitMix64 `next_f32`: seed 2 draws 0.087965 (< 0.5), seed 1 draws
0.691297 (>= 0.5). Five tests, all through production `step`:

- `a_dry_landing_arms_a_nearby_mine_and_sounds_it_once`: fuse `Some(0.4)` and one MineArm.
- `a_failed_roll_leaves_the_mine_live_and_silent`: fuse `None`, no MineArm.
- `a_deep_water_landing_does_not_arm_a_nearby_mine`: Splash stays, mine stays unarmed.
- `a_landing_with_no_mine_consumes_no_rng_draw`: next draw equals a fresh seed's first draw.
- `a_mine_outside_the_9_45_reach_is_not_armed`: a mine 1 px beyond 9.45 stays unarmed.

Targeted results (unpiped, `--lib` filters only):

- `cargo test --lib projectile_arrow`: `test result: ok. 7 passed; 0 failed; 0 ignored;
  0 measured; 1595 filtered out` (both landing tests plus all five mine tests).
- `cargo test --lib mine_`: `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured;
  1580 filtered out`; no existing mine test was relaxed or edited.
- Compile warnings are the seven pre-existing unused-import/unused-mut warnings in
  `battle/chrome_controls_tests.rs`, `dev/e2e_hover_tests.rs` and `visuals/tests/arm_layer.rs`;
  none comes from the changed files.

## 4. Fail-on-old evidence

Production arm block was temporarily removed while keeping the `mine_tests` hook so the
new module compiled against old behavior. Command: `cargo test --lib
projectile_arrow::mine_tests`. Exact result:

```
running 5 tests
test sim::projectile_arrow::mine_tests::a_landing_with_no_mine_consumes_no_rng_draw ... ok
test sim::projectile_arrow::mine_tests::a_mine_outside_the_9_45_reach_is_not_armed ... ok
test sim::projectile_arrow::mine_tests::a_failed_roll_leaves_the_mine_live_and_silent ... ok
test sim::projectile_arrow::mine_tests::a_deep_water_landing_does_not_arm_a_nearby_mine ... ok
test sim::projectile_arrow::mine_tests::a_dry_landing_arms_a_nearby_mine_and_sounds_it_once ... FAILED

---- sim::projectile_arrow::mine_tests::a_dry_landing_arms_a_nearby_mine_and_sounds_it_once stdout ----
thread 'sim::projectile_arrow::mine_tests::a_dry_landing_arms_a_nearby_mine_and_sounds_it_once' panicked at src/sim/projectile_arrow_mine_tests.rs:74:5:
assertion `left == right` failed: the roll passed but the mine kept no 0.4 s fuse
  left: None
 right: Some(0.4)

test result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 1597 filtered out
error: test failed, to rerun pass `--lib`
Exit code: 101
```

The other four tests are intentional controls: they pass on old behavior and guard the
new implementation against the two report errors and the wrong reach. Production was
then restored from a byte-exact copy. `shasum -a 256 src/sim/projectile_arrow.rs` was
`ae1b2a330837c9c362a1b50a62d476804461e54941f35a5f400b69db18e8038e` both before and
after, and `cargo test --lib projectile_arrow` was green again (7 passed, 0 failed).
This lane did not run `cargo fmt`; the coordinator's formatting pass then reordered the
`super::specials` and `super::terrain` imports. Current checksum is
`57fb1271d9825ef634f29119e0eba549591075d02e7e54eba5ee99519d542d3e`, `cargo fmt -- --check`
is clean, and the targeted arrow tests were re-run after that pass at 7 passed, 0 failed.

## 5. PARITY wording and scripted counts

`PARITY.md` rows 4 and 58 and their section 3 bucket entries now record the landed
dry-landing mine arm; row 4's deferred list drops `:3912`, its source list gains
`projectile_arrow_mine_tests.rs` and its stale `projectile_arrow.rs:1-135` becomes `:1-155`.
No status, count or bucket moved.

A temporary Bun script parsed section 2 by id (`^\d+[abc]?$`) and section 3 by the bucket
key before `:`, then asserted the expected counts. Output:

```
section2 rows: 124 {"match":81,"differs":36,"invented":6,"missing":1}
section3 rows: 37 {"accepted divergence":23,"accepted by the rule":10,"deliberate addition":4}
PARITY COUNTS OK
```

The script and the production backup were deleted in this turn.

## 6. Performance notes

The extra work is bounded to a landing that finds no unit and no prop: one linear scan of
`w.terrains` for the nearest unarmed mine, and one SplitMix64 draw only when a mine is
within 9.45 px. A dry landing with no mine and every deep-water landing spend no draw, so
the RNG stream and all unrelated draws are unchanged. No new allocation, per-tick pass,
state table or sound channel was added. Measured incremental compile time for
`cargo test --lib projectile_arrow` after the change was 10.37 s (33.38 s cold); the
fail-on-old rebuild was 12.01 s.

## 7. Scope

The full gate was not run in this lane, per brief line 21. The coordinator ran
`cargo fmt`, then `scripts/gate.sh` in the main session after formatting:
`ARROW_MINE_ARM_GATE2_EXIT=0`, `FMT_OK`. All three `test result:` lines from
`/tmp/bd-arrow-mine-arm-gate2.log`:

- `test result: ok. 1585 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 438.52s`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 68.45s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

Rank-3 flame deep-water steam and all other deferred divergences remain untouched.

Report path: `docs/reports/2026-12-17-arrow-mine-arm.md`.
