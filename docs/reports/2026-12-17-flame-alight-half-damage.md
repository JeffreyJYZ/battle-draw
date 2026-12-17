# 2026-12-17 — Flame alight damage halves after the first body

Implementation of `docs/briefs/2026-12-17-flame-alight-half-damage.md`, the
rank-1 slice from `docs/reports/2026-12-17-next-slice-feasibility-4.md`. One
tree, no worktree, no commit, no push, no GUI launch or capture. Bundle
citations are lines in `docs/research/assets/c3e6031.pretty.js` (`c3`).

## 0. Factual checks and corrections

1. Read the bundle directly before editing. `c3:1986` sets
   `p.alight[p.count - 1] = 1` in the Flamethrower's own spawn, so every flame
   is alight even though the generic spawn at `c3:12708` initialises `0`.
   `c3:3661` reads `I && (p.damage[e] = p.alight[e] ? 0.5 * p.damage[e] : 0)`,
   so an alight flame halves its damage after a hit, not zeroes it. The push
   arm at `c3:3644-3655` is indeed gated on `p.alight[e]`. Brief line 7 and
   feasibility lines 17-24 are correct on the law and the path.
2. **Brief lines 3 and 14 and feasibility line 4 are stale on HEAD.** The
   checkout is at `fca99a6` ("docs: fourth residual slice feasibility"), not
   `1ab5385`. `git log -1` shows `fca99a6` with parent `1ab5385`, and the commit
   adds only `docs/reports/2026-12-17-next-slice-feasibility-4.md`; the
   production tree is still merged main, so the fail-on-old baseline is
   unaffected. The branch name `fix/flame-alight-half-damage` is correct.
3. **Feasibility section 3 line 114 overstates PARITY scope.** It says rows 4
   and 58 get wording only, but row 58 is "Grenadier death-drop" with no flame
   content. Only row 4 ("Projectile hit resolution and causes") cites
   `projectile_flame.rs` and records the deferred `alight` arm. Row 4 was
   reworded; row 58 was left untouched.
4. **Feasibility section 3 line 75 ("restore the one production file from
   HEAD") is not directly executable.** The module hook
   `#[cfg(test)] #[path = "projectile_flame_alight_tests.rs"] mod alight_tests;`
   is declared in that same production file, so restoring the whole file from
   HEAD removes the hook and the new test cannot compile. The fail-on-old run
   swapped only the assignment line, which reproduces old behaviour and keeps
   the hook; production was then restored byte-identically by checksum.
5. The one-line claim checks out: at HEAD, `src/sim/projectile_flame.rs:86` is
   the only damage-zeroing site in the flame path, and no new field, pool,
   state, RNG draw or art is needed. Comments at `:55-57`, `:83-85` and the
   module diagram at `:9` were the only other text claiming the old law.
6. No other factual error was found in the brief or the feasibility report.

## 1. Production change

`src/sim/projectile_flame.rs` (100 lines, was 94):

- One code line: `w.projectiles[i].damage = 0.0;` becomes
  `w.projectiles[i].damage *= 0.5;`. First-hit damage, the flammability-only
  hit test, damping, reach growth, kindling, wall/expiry, sound and the
  still-deferred target-burning push predicate are unchanged.
- Module diagram line 9 now reads "after a hit, alight damage halves, not
  zeroes // 3661" and a new line records "every flame spawns alight = 1
  // 1986".
- The comment at `:56-59` now states that every port flame is spawned alight,
  so the `c3:3644-3655` push arm is always-on for flames; the target's burning
  state is only the still-deferred rank-2 push predicate and does not gate the
  damage law.
- The comment at `:85-87` cites `c3:1986` and `c3:3661` for the halving.
- Rank-2 push predicate, the full `Projectile.alight` field and the arrow
  kindled path stay deferred. No `sim/mod.rs` change.

## 2. Tests

`src/sim/projectile_flame_alight_tests.rs` (new, 119 lines), declared from
`projectile_flame.rs` with `#[cfg(test)] #[path = ...] mod alight_tests;`,
matching the `projectile_step.rs` test-module pattern. It drives production
`projectile_flame::step` directly on `World`/`mk_unit`/`index_of` fixtures,
with named constants `ALIGHT_HIT_FACTOR = 0.5`, `ORIGINAL_DAMAGE = 2.0` and
`DT = 0.2` as independent bundle oracles, so no bare `0.5` is asserted.

- `flame_halves_damage_after_first_body`: one Ant, one hit. Asserts the
  projectile's damage becomes `ORIGINAL_DAMAGE * ALIGHT_HIT_FACTOR` and the
  first body took the full `ORIGINAL_DAMAGE`. The Ant starts non-burning, so
  this also proves the halving does not depend on the target's alight-like
  state.
- `flame_hurts_a_second_body_at_half_damage`: two Ants at x=140 and x=188,
  two ticks. The first hit lands on the nearer body at full damage; the second
  tick lands on the farther body at half damage while the nearer one is still
  alive and behind the swept segment, so both HP deltas are exact and the
  nearer loss is larger.
- `flame_does_not_spend_damage_on_nonflammable_body`: a Dragon at x=140 is
  untouched and the miss leaves projectile damage at `ORIGINAL_DAMAGE`.

Targeted green (`cargo test alight_tests > /tmp/bd-flame-new-green.log 2>&1`,
read after completion, never piped):

```
test sim::projectile_flame::alight_tests::flame_does_not_spend_damage_on_nonflammable_body ... ok
test sim::projectile_flame::alight_tests::flame_halves_damage_after_first_body ... ok
test sim::projectile_flame::alight_tests::flame_hurts_a_second_body_at_half_damage ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 0.00s
```

Process note: the first filter, `projectile_flame_alight_tests`, matched 0
tests because the declared module name is `alight_tests`; the rerun with
`alight_tests` ran all three. No assertion was relaxed.

## 3. Fail-on-old proof

Checksum of the fixed production file before the temporary swap:

```
6bc302047fd0a01361f91e6790806c5ccb42586effea063dd0d869ebf448550d  src/sim/projectile_flame.rs
```

Temporarily changed only `w.projectiles[i].damage *= 0.5;` back to
`w.projectiles[i].damage = 0.0;`, then ran
`cargo test alight_tests > /tmp/bd-flame-fail-on-old.log 2>&1; echo TEST_EXIT=$?`
against the test file and module hook unchanged. Result `TEST_EXIT=101`:

```
test sim::projectile_flame::alight_tests::flame_does_not_spend_damage_on_nonflammable_body ... ok
test sim::projectile_flame::alight_tests::flame_halves_damage_after_first_body ... FAILED
test sim::projectile_flame::alight_tests::flame_hurts_a_second_body_at_half_damage ... FAILED
thread '...flame_halves_damage_after_first_body' panicked at src/sim/projectile_flame_alight_tests.rs:61:5:
alight flame did not halve damage: 0
thread '...flame_hurts_a_second_body_at_half_damage' panicked at src/sim/projectile_flame_alight_tests.rs:91:5:
far body lost 0, expected half
test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 0.00s
```

Restored `*= 0.5`, re-read the SHA-256 as the same
`6bc302047fd0a01361f91e6790806c5ccb42586effea063dd0d869ebf448550d`, ran
`cargo fmt --check` (`FMT_CHECK_OK`) and reran `cargo test alight_tests` to
`ok. 3 passed; 0 failed` (`/tmp/bd-flame-restored-green.log`). No reverted
production was left in the tree.

## 4. PARITY wording and scripted counts

Two lines of `PARITY.md` changed: row 4 in section 2 and its section 3 bucket
entry. Both now record the landed `c3:3661` post-hit halving for every flame
(`c3:1986`), with full first-body damage and half on later bodies, and defer
only the still-open arms: the `c3:3644-3655` push predicate and the full
`alight` field, plus the pre-existing perch, decal, oil, blind-guard and blind
marker items. Row 4 stays `differs` / accepted divergence; no status moved and
row 58 was not edited.

Script checks on the final table:

- Section 2: 124 rows, `match 81`, `differs 36`, `missing 1`, `invented 6`
  (`81+36+1+6 = 124`); `rg -c '^\| [0-9]+[a-z]? \| .* \| (match|differs|missing|invented) \|'` gives 124.
- Section 3: `accepted divergence 23`, `accepted by the rule 10`, `deliberate addition 4`, `open 0` (37 equals `differs 36 + missing 1`). A plain `rg -c` on the exact bucket phrase reports 22/9/4 because rows 87 and 88 carry a `feature-complete:` suffix inside their bucket cell; reading the table with `awk -F'|'` gives 23/10/4. Sub-rows `80a` match, `80b` differs, `80c` differs are still present.

## 5. Performance notes

The code path changes one float assignment into one float multiply per landed
flame hit. No new state, allocation, RNG draw, pool or sound is added per hit;
the existing kindle draw and hit sound are unchanged. The one behavioural
difference is that a flame now keeps damaging later bodies, so a line of
bodies can emit more `apply_cause` calls, hit sounds and knockback impulses
than before. RNG consumption therefore grows with the number of bodies hit,
but stays a pure function of the seeded world; the full gate and the fresh
`four_thousand_strokes` run below are the determinism and timing evidence.

The three new tests build small worlds and finish in 0.00 s in aggregate; the
targeted compiles were about 11 to 21 s because the test binary is rebuilt.
A fresh `four_thousand_strokes` run after the gate,
`cargo test --lib sim::robustness_tests::four_thousand_strokes -- --exact`
redirected to `/tmp/bd-flame-fourk.log`, gave
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1577 filtered out; finished in 18.47s`
with wall 18.749 s (`FOURK_EXIT=0`), against 30.25 s in the shot-puncture
report and 54 s for an old HEAD control. No stall returned.

## 6. Gate

`cargo fmt` and `cargo fmt --check` were clean before the gate. The full gate
was started with `background: true` and run unpiped to
`/tmp/bd-flame-alight-half-damage-gate.log` (1860 lines):

`scripts/gate.sh > /tmp/bd-flame-alight-half-damage-gate.log 2>&1; echo GATE_EXIT=$?`
→ `GATE_EXIT=0`.

Every `test result:` line in that log:

- line 1797 `test result: ok. 1561 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 89.13s`
- line 1851 `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 22.81s`
- line 1857 `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

The library count rose from 1558 to 1561, exactly the three new tests. Clippy
emitted 7 pre-existing warnings, none naming `projectile_flame.rs` or
`projectile_flame_alight_tests.rs`, and `cargo build --release` finished at
log line 1860.

## 7. Changed files and line caps

- `src/sim/projectile_flame.rs`: 100 lines (was 94).
- `src/sim/projectile_flame_alight_tests.rs`: 119 lines (new).
- `PARITY.md`: 247 lines, two lines edited.
- `docs/reports/2026-12-17-flame-alight-half-damage.md`: this report (new).

All changed or new source and test files are at or under the 200-line cap.
