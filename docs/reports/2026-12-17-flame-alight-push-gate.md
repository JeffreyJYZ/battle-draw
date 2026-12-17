# 2026-12-17 — Flame alight push-gate predicate fix

Implementation of `docs/briefs/2026-12-17-flame-alight-push-gate.md`, the
rank-2 slice from `docs/reports/2026-12-17-next-slice-feasibility-4.md`. One
tree, no worktree, no commit, no push, no GUI launch or capture. Bundle
citations are lines in `docs/research/assets/c3e6031.pretty.js` (`c3`).
HEAD `52a3adfaae4c38b935958da72e352ec6d376ef95` (PR #152, damage halving),
branch `fix/flame-alight-push-gate`; the only pre-existing tree change was the
untracked brief.

## 0. Factual checks and corrections

1. Brief lines 3, 7 and 14 check out. `git log -1` is `52a3adf` on
   `fix/flame-alight-push-gate`, and the branch's parent change is PR #152.
   The feasibility report's `p.alight` diagnosis is correct.
2. The exact old predicate was `let was_alight = w.units[j].burning > 0.0;`
   (`projectile_flame.rs:50` at `52a3adf`). The bundle gate is `p.alight[e]`
   at `c3:3644`, which is set to 1 for every flame at its own spawn
   (`c3:1986`), so the target's burning state is the wrong predicate. Fixing
   it to the always-alight projectile predicate is the verified behaviour.
3. Push vector verified: `B.p(t, n, vx/o, vy/o, 0.35*p.damage[e], 0)` at
   `c3:3648-3655`, with `o = hypot(vx, vy) || 1`. The port already applies
   `ALIGHT_PUSH(0.35) * p.damage * blocked` along the flame's unit velocity
   with stun `0.0` (`explosion::knockback`, `c3:11236-11243`); only the gate
   was wrong, so the vector and stun term are unchanged.
4. **Minor imprecision in the feasibility report (line 80):** it says the
   bundle applies both `B.j` and `B.p` on every alight hit. In the bundle
   snippet, `B.p` is additionally guarded by `u.hp[n] > 0` (`c3:3647`): a
   body killed by that hit is not pushed. The port applies knockback
   unconditionally once a flammable body is hit. This brief asks for a
   bounded predicate fix, and the report defers `B.j`, so I did not add the
   liveness guard or the `B.j` fling; "match the bundle" here means the
   predicate only. Recorded as a still-deferred detail, not implemented.
5. **Line drift in the feasibility report (line 84):** it cites
   `projectile_flame.rs:49,58-70`; after PR #152 added comment lines the push
   arm sat at `:50-72` in the `52a3adf` baseline; only the line numbers moved.
   The `fire::kindle(...); // c3:3656, chance 1` citation at
   `projectile_flame.rs:53` is also pre-existing and does not describe bundle
   line 3656 (the non-alight `B.j` branch); left untouched as out of scope.
6. No other factual error was found in the brief or the feasibility report.
   Damage halving, spawn alight, all other flame/projectile behaviour and
   the full `alight` field / arrow kindled path were left alone.

## 1. Production change

`src/sim/projectile_flame.rs` (99 lines, was 100 at `52a3adf`):

- Removed `let was_alight = w.units[j].burning > 0.0;` and the
  `if was_alight { ... }` wrapper. Every landed flame hit now applies the
  existing `explosion::knockback(w, j, dir, ALIGHT_PUSH * p.damage * blocked,
  0.0)` unconditionally, matching the bundle's `p.alight[e]` gate that is
  always 1 for a flame (`c3:3644-3655`, `c3:1986`).
- Rewrote the push comment to name the real predicate and push vector
  (`c3:3644-3655`, `c3:3648-3655`, `c3:1986`) and to state that the `B.j`
  stun/fling term remains deferred, with stun left at 0.0.
- Module diagram line 9 now reads "hit: B.h(damage), kindle, alight push
  (always on) // 3644-3655".
- `blocked`, kindle, hit count, sound, wall/expiry and the post-hit
  `damage *= 0.5` law (`c3:3661`) are byte-for-byte unchanged.

SHA-256 of the final production file:
`b0e359e7a96cd46990cb9d27ceb4be74fd61dd8dd51c67496f231593fd299bbd`.

## 2. Tests

`src/sim/projectile_flame_alight_tests.rs` (158 lines, was 119), same declared
`#[cfg(test)] #[path] mod alight_tests;` hook. Two new tests plus two small
helpers were added; no existing test or assertion was changed or relaxed.

- `vel_after_hit(burning)`: one Ant at x=140, burning set to the given value,
  one flame tick, returns the Ant's velocity. Reuses the existing `field`,
  `ant`, `shot`, `DT` and `ORIGINAL_DAMAGE` fixtures.
- `assert_alight_push(vel)`: asserts magnitude `ALIGHT_PUSH * ORIGINAL_DAMAGE /
  mass` (`c3:3648-3655`, `c3:11236-11243`, mass via `motion_for`) and a zero
  y component, i.e. the push is along the flame's velocity. `ALIGHT_PUSH` is
  imported from production, not duplicated as a bare 0.35.
- `non_burning_ant_is_pushed_by_alight_flame`: the old predicate's false case;
  the Ant starts at `burning = 0.0` and must still be pushed.
- `burning_ant_is_pushed_by_alight_flame`: the old predicate's true case;
  both burning states now agree with the always-alight projectile.

Targeted green (`cargo test alight_tests >
/tmp/bd-flame-alight-push-gate-green.log 2>&1`, read after completion, never
piped):

```
test sim::projectile_flame::alight_tests::flame_does_not_spend_damage_on_nonflammable_body ... ok
test sim::projectile_flame::alight_tests::non_burning_ant_is_pushed_by_alight_flame ... ok
test sim::projectile_flame::alight_tests::flame_hurts_a_second_body_at_half_damage ... ok
test sim::projectile_flame::alight_tests::flame_halves_damage_after_first_body ... ok
test sim::projectile_flame::alight_tests::burning_ant_is_pushed_by_alight_flame ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 0.00s
```

A toolchain limitation (no field access in format strings) cost one compile
round; the assertion binds `(vx, vy)` locals instead. No test semantics changed.

## 3. Fail-on-old proof

Checksum of the fixed production file before the temporary swap:

```
b0e359e7a96cd46990cb9d27ceb4be74fd61dd8dd51c67496f231593fd299bbd  src/sim/projectile_flame.rs
```

The old predicate was temporarily restored by re-adding
`let was_alight = w.units[j].burning > 0.0;` and wrapping the knockback in
`if was_alight { ... }`, reproducing `52a3adf`'s push gate while leaving the
new tests and their module hook in place. Then
`cargo test alight_tests > /tmp/bd-flame-alight-push-gate-fail-on-old.log 2>&1; echo TEST_EXIT=$?`
gave `TEST_EXIT=101`:

```
test sim::projectile_flame::alight_tests::flame_halves_damage_after_first_body ... ok
test sim::projectile_flame::alight_tests::flame_does_not_spend_damage_on_nonflammable_body ... ok
test sim::projectile_flame::alight_tests::burning_ant_is_pushed_by_alight_flame ... ok
test sim::projectile_flame::alight_tests::flame_hurts_a_second_body_at_half_damage ... ok
test sim::projectile_flame::alight_tests::non_burning_ant_is_pushed_by_alight_flame ... FAILED
thread '...non_burning_ant_is_pushed_by_alight_flame' panicked at src/sim/projectile_flame_alight_tests.rs:138:5:
push magnitude 0, expected 1.1666666
test result: FAILED. 4 passed; 1 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 0.00s
```

The burning case passes on old and the non-burning case fails with zero push,
isolating the predicate defect; the three damage tests stay green on old,
proving halving was untouched. Production was restored to the fixed form with
the same SHA-256 `b0e359e7a96cd46990cb9d27ceb4be74fd61dd8dd51c67496f231593fd299bbd`;
`cargo fmt --check` was clean (`FMT_CHECK_OK`) and `cargo test alight_tests`
reran to `ok. 5 passed; 0 failed` (`/tmp/bd-flame-alight-push-gate-restored-green.log`).
No reverted production was left in the tree.

## 4. PARITY wording and scripted counts

Two lines of `PARITY.md` changed: row 4 in section 2 and its section 3 bucket
entry. Both now record the landed `c3:3644-3655` push gate for every flame,
with the projectile's `alight` (`c3:1986`) as the predicate rather than the
target's burning state, the `0.35 * damage` push along the flame's velocity,
and the `B.j` stun/fling still deferred. The deferred lists now name only the
full `alight` field and arrow kindled arm alongside the pre-existing perch,
decal, oil, cell-padding, blind-guard and blind-marker items. Row 4 stays
`differs` / accepted divergence; no status or count moved, and no other row
was edited.

Script checks on the final table (awk over `| <id> | ... | status |` rows):

- Section 2: 124 rows, `match 81`, `differs 36`, `missing 1`, `invented 6`
  (`81+36+1+6 = 124`).
- Section 3 buckets: accepted divergence 23, accepted by the rule 10,
  deliberate addition 4, open 0 (37 equals `differs 36 + missing 1`). The
  awk read is used because a plain `rg -c` undercounts rows 87 and 88, whose
  bucket cells carry a `feature-complete:` suffix. Sub-rows `80a` match,
  `80b` differs, `80c` differs are still present.

## 5. Performance notes

The change turns one conditional `knockback` call into one unconditional call
per landed flame hit. No new state, allocation, RNG draw, sound, pool or
field is added. On the first hit of a non-burning body the port now applies a
velocity impulse it previously skipped, so a flame can leave a line of bodies
with more knockback than before, but RNG consumption and sound emission are
unchanged by this gate (kindle's existing draw and the hit sound are the same
calls as before). Determinism and timing are checked by the gate and the
fresh `four_thousand_strokes` run below.

A fresh `cargo test --lib sim::robustness_tests::four_thousand_strokes -- --exact`
to `/tmp/bd-flame-alight-push-gate-fourk.log` gave
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1579 filtered out; finished in 20.72s`
(`FOURK_EXIT=0`), against 18.47 s in the half-damage report; the difference is
noise under concurrent machine load, not a stall. The five targeted tests run
in 0.00 s; the temporary-revert targeted recompiles were about 17 to 21 s.

## 6. Gate

`cargo fmt` and `cargo fmt --check` were clean. The full gate ran with
`background: true`, unpiped, to `/tmp/bd-flame-alight-push-gate-gate.log` (1862 lines):

`scripts/gate.sh > /tmp/bd-flame-alight-push-gate-gate.log 2>&1; echo GATE_EXIT=$?`
→ `GATE_EXIT=0`.

Every `test result:` line in that log:

- line 1799 `test result: ok. 1563 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 93.77s`
- line 1853 `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 32.21s`
- line 1859 `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

The library count rose from 1561 in the half-damage report to 1563, exactly the
two new tests; the five alight tests are all listed as `ok` at lines 1171-1175.
Clippy emitted 10 library warnings and 1 binary warning, all pre-existing and
none naming `projectile_flame.rs` or `projectile_flame_alight_tests.rs` (a
`rg 'projectile_flame'` over the gate log matches only those five test rows).
`cargo build --release` finished at log line 1862.

## 7. Changed files and line caps

- `src/sim/projectile_flame.rs`: 99 lines (was 100).
- `src/sim/projectile_flame_alight_tests.rs`: 158 lines (was 119).
- `PARITY.md`: 247 lines, two lines edited.
- `docs/reports/2026-12-17-flame-alight-push-gate.md`: this report (new).

All changed or new source and test files are at or under the 200-line cap.
