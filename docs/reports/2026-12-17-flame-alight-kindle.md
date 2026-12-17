# 2026-12-17: Flame alight kindle branch fix

Implementation of `docs/briefs/2026-12-17-flame-alight-kindle.md`. One tree, no worktree, no commit.
Branch `fix/flame-alight-kindle`; production pinned to merged `ad1572ced37361208150225020ca55faf1425108`
(`origin/main`). No GUI launch, capture, brief or prior report was edited.

## 0. Factual checks and errors found

1. **Brief line 13 is stale about HEAD.** It says the branch is at `ad1572c`. Actual HEAD during this
   lane was `8fb6a5068535ac2020c2cc5055aa49ac4a68a4ae` (`docs: fifth residual slice feasibility`),
   one docs-only commit above `ad1572c`. `git diff --stat ad1572c HEAD -- src/ assets/` is empty, so
   the production tree used here is byte-identical to the pinned merge. The fail-on-old restore below
   returns production to the same source as `ad1572c`.
2. **Feasibility-5 line 117 names the wrong second PARITY row.** It says "PARITY rows 4 and 58 get
   wording only". Row 58 is "Grenadier death-drop" and has no flame or kindle content; the earlier
   half-damage report (`docs/reports/2026-12-17-flame-alight-half-damage.md:23-27`) already recorded
   this. Only row 4 ("Projectile hit resolution and causes") cites `projectile_flame.rs`, so only row 4
   and its section 3 bucket were edited here. Row 58 was left untouched.
3. The rest of the feasibility report checks out against the bundle and source. `B.j` is module 399's
   `j` export bound to `N` (`c3:10892-10894`, `c3:11057-11060`), the kindle helper; the old
   "stun/fling deferred" reading of PR #153 was already corrected there. `W.a = 4` (`c3:13674`),
   `P = 0.5` (`c3:11061`, `:11081`), Ant flammability 0.8 (`assets/data/unit-stats.json:12`) and
   the 99-line / 158-line pre-fix file sizes all verify.
4. The report's claim that the kindle draw is the first RNG draw inside `step` was verified in source:
   `first_flammable_hit`, `damage::apply_cause` (including `voices::hit`/`voices::damaged`),
   `explosion::knockback` and `mk_unit` make no `w.rng` draws, and `World::new` only seeds it. The two
   draws are therefore the chance at `projectile_flame.rs:59` and `fire::kindle`'s `range(0.5, 1)`.

## 1. Bundle lines and production fix

- `c3:1986`: the Flamethrower spawn sets `alight = 1`, so every port flame is alight.
- `c3:3644`: `B.h(damage)` then the `p.alight[e]` branch; `c3:3645`: `B.j(t,n,1.6*W.a,2.5)`.
- `c3:11057-11060`: `N(t,e,n,o)` draws `rng.next() < o * r` where `r` is the def's flammability and
  calls `I(t,e,n)` with burn base `n`. So the alight arm is chance `2.5 * flammability`, base
  `1.6 * 4 = 6.4 s`; `c3:3656` is the unreachable non-alight arm (`1 * flammability`, `W.a = 4 s`).
- `c3:3661` damage halving and the `c3:3644-3655` push predicate are unchanged. Rank-2 hp>0 push
  guard and rank-3 dropped `blocked` factor stay deferred.

`src/sim/projectile_flame.rs` now declares `ALIGHT_KINDLE_CHANCE = 2.5` and
`ALIGHT_KINDLE_SECONDS = 1.6 * fire::IGNITE_SECONDS`, uses them in the chance/duration arguments,
corrects the `c3:3656` citation to `c3:3645`, and replaces the wrong "B.j stun/fling deferred" comment
with the resolved facts (`B.j` is the kindle helper; `B.p`'s stun argument is 0.0 at `c3:3655`).
No new state, no new RNG draw, no other production file.

## 2. Tests and fail-on-old evidence

New module `src/sim/projectile_flame_kindle_tests.rs`, hooked from `projectile_flame.rs:110-111`.
Expected values are local constants, not production constants, so the module compiles against the
pre-fix branch. It drives production `step` on an Ant with `w.rng` reseeded immediately before the
hit; no `burning` value is hand-set and no production path is bypassed.

- `alight_kindle_lights_on_a_draw_the_old_arm_rejects`: seed 8 draws 0.8830454 then 0.3662179. The
  old `1 * 0.8 = 0.8` gate rejects that draw; the alight `2.5 * 0.8 = 2.0` gate accepts it. Green
  asserts burn timer `6.4 * jitter = 4.371` and nonzero burning.
- `alight_kindle_burns_past_the_old_four_second_maximum`: seed 1 draws 0.6912974 then 0.8010273, so
  both arms light. Green asserts burn timer `5.763 > 4.0`, the old maximum, and the exact alight value.

Green targeted run (`cargo test --lib kindle_tests`, log `bd-kindle-green.log`):
`test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.00s`.
Existing flame tests (`cargo test --lib alight_tests`, log `bd-alight-green.log`):
`test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 0.00s`.

Fail-on-old: with the new test file and hook in place, production's chance/duration arguments were
reverted to `def.flammability` / `fire::IGNITE_SECONDS` only, the targeted tests were rerun, and the
exact output was captured in `bd-kindle-red.log`:

```
test sim::projectile_flame::kindle_tests::alight_kindle_burns_past_the_old_four_second_maximum ... FAILED
test sim::projectile_flame::kindle_tests::alight_kindle_lights_on_a_draw_the_old_arm_rejects ... FAILED
thread '...alight_kindle_burns_past_the_old_four_second_maximum' panicked at src/sim/projectile_flame_kindle_tests.rs:93:5:
alight burn 3.6020546 did not beat old max
thread '...alight_kindle_lights_on_a_draw_the_old_arm_rejects' panicked at src/sim/projectile_flame_kindle_tests.rs:72:5:
alight flame did not kindle: 0
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 1580 filtered out; finished in 0.00s
```

Exit code 101. Production was then restored from the saved fixed copy; SHA-256 before and after
both read `6eaea06382b13a0dbbe9cac7916ba6dcaf29d148f362153843d79ee301659c20`, and `rg` confirms the
restored `ALIGHT_KINDLE_CHANCE * def.flammability`, `fire::kindle(w, j, ALIGHT_KINDLE_SECONDS)` and
`mod kindle_tests` lines. No reverted production was left behind.

## 3. PARITY wording and scripted counts

`PARITY.md` row 4 and its section 3 bucket line gained a recorded sentence for the landed alight
`B.j` arm (`c3:3645`): chance `2.5 * flammability`, base 6.4 s, with the unreachable non-alight arm
named. The old "B.j stun term deferred" phrase in both lines was corrected to `B.p`'s 0.0 stun
argument plus the resolved `B.j` kindle binding. Statuses and counts did not move. Row 58 was not
edited.

Awk over the final table (`| <id> | ... | status | ... |` rows, reading bucket cells before any
`:` suffix) gives:

```
rows=124 match=81 differs=36 missing=1 invented=6
divergence=23 byrule=10 addition=4 total=37
```

This matches the required 124 rows, 81/36/1/6 and buckets 23/10/4 = 37 with **Open: none**.

## 4. Performance notes

The fix adds one float multiply per flammable hit and swaps one constant for another in the existing
`fire::kindle` call. RNG consumption is unchanged (one `next_f32` for the chance, one `range(0.5,1)`
inside `fire::kindle`); no allocation, no new field, no new draw. Two green targeted tests ran in
0.00 s each after a 22.75 s optimized test-profile build. The new test module adds two test-only
fixtures of one Ant and one projectile each.

## 5. Gate block

`scripts/gate.sh > /tmp/bd-flame-alight-kindle-gate.log 2>&1` was started in the background and completed
with **`GATE_EXIT=0`**. The log has all three `test result:` lines:

```
test result: ok. 1565 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 90.52s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.44s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Both new kindle cases appear in the lib run
(`sim::projectile_flame::kindle_tests::alight_kindle_burns_past_the_old_four_second_maximum ... ok`,
`alight_kindle_lights_on_a_draw_the_old_arm_rejects ... ok`). `cargo fmt --check` and `cargo clippy`
pass (the log's unused-import and unused-variable warnings are pre-existing in unrelated files), the
test profile finishes in 13.22 s and the release build in 18.26 s. `cargo fmt` and `cargo fmt --check`
were also run directly before the gate and both exited 0. The gate log was read unpiped; no test-run
output was piped through `tail` or `rg`.

## 6. Files changed and line caps

- `src/sim/projectile_flame.rs` (modified, 111 lines, cap 200)
- `src/sim/projectile_flame_kindle_tests.rs` (new, 102 lines, cap 200)
- `PARITY.md` (modified, wording only in row 4 and its section 3 bucket)
- `docs/reports/2026-12-17-flame-alight-kindle.md` (new, this report)

No commit, push, tag or PR was made.
