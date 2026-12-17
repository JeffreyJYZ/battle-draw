# 2026-12-17 — exact flame push vector and liveness guard

Implementation of `docs/briefs/2026-12-17-flame-push-exact.md`. One tree, no
worktree. Base `2fe560e2ba79ac76e54a7fa08e0c577ca3ec169a` on
`fix/flame-push-exact`, the commit that landed the alight kindle arm (#154).
Ranks 2 and 3 of `docs/reports/2026-12-17-next-slice-feasibility-5.md` are
implemented here. No commit, push, tag or PR. No GUI launch or capture.

## 1. Production summary

Two changes, both in `src/sim/projectile_flame.rs`, both inside the one
`c3:3644-3655` push arm:

1. Liveness guard (`c3:3647`). After `damage::apply_cause` has run, the push is
   applied only when `w.units[j].hp > 0.0`. `apply_cause` zeroes hp and clears
   `alive` on a lethal hit (`src/sim/damage.rs:178-182`), so a body killed by the
   flame keeps its pre-hit velocity.
2. Unscaled push vector (`c3:3653`). The old `ALIGHT_PUSH * p.damage * blocked`
   is now `ALIGHT_PUSH * damage` in a small extracted helper
   `apply_alight_push(w, j, vel, damage, _blocked)`. The bundle discards
   `B.h`'s shield-scaled return with a comma expression (`c3:3644`) and pushes
   the raw `0.35 * damage`; the caller's `blocked` remains only as the
   ricochet/impact sound selector (`projectile_flame.rs:95-105`).

Unchanged: the landed `p.alight[e]` predicate (`c3:3644`, always 1 for a port
flame at `c3:1986`), the alight kindle constants and call (`c3:3645`), the
post-hit damage halving (`c3:3661`), the sound choice, and the `0.0` `B.p` stun
argument (`c3:3655`). New deterministic module
`src/sim/projectile_flame_push_tests.rs` is hooked at
`projectile_flame.rs:127-129`; the existing `alight_tests` and `kindle_tests`
files were not edited.

Production file is 129 lines, new test module 132 lines, both under 200.

## 2. Bundle lines checked

From `docs/research/assets/c3e6031.pretty.js`:

- `c3:3644`: `if ((Object(B.h)(t, n, p.damage[e], N), p.alight[e])) {` — the
  shield-scaled return of `B.h` is evaluated and thrown away; the gate is the
  projectile's own `alight`.
- `c3:3645`: `Object(B.j)(t, n, 1.6 * W.a, 2.5);` — alight kindle arm, already
  landed in #154.
- `c3:3646`: `const o = Math.hypot(p.vx[e], p.vy[e]) || 1;` — the port's
  `max(1.0)` length clamp is the same guard.
- `c3:3647`: `u.hp[n] > 0 &&` — the missing liveness guard.
- `c3:3648-3655`: `Object(B.p)(t, n, p.vx[e]/o, p.vy[e]/o, 0.35*p.damage[e], 0);`
  — unit direction, `0.35 * damage` force, `0` stun; no shield factor.
- `c3:3656`: `} else Object(B.j)(t, n, W.a, 1);` — the non-alight arm is
  unreachable here (every flame spawns alight, `c3:1986`).

## 3. Fail-on-old proof

Recipe: with the new production in place, temporarily reverted exactly the two
behaviours (helper back to `ALIGHT_PUSH * damage * blocked` and the caller's
liveness guard removed), ran only the new module, captured the output, then
restored production byte-identically.

- New production SHA-256 before and after the temporary revert:
  `f6ce62ab13cf33322dbfcd304ddb9735eade29737b7dac139647f9efe76a2e84`.
  `cargo fmt --check` passed after restore. No reverted production remains.
- Old-behaviour command: `cargo test push_tests > <log> 2>&1`; exit `101`;
  `test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 1582 filtered out; finished in 0.00s`.
- Exact captured failure lines:

```text
test sim::projectile_flame::push_tests::a_surviving_body_gets_the_exact_unscaled_push ... ok
test sim::projectile_flame::push_tests::a_body_killed_by_the_hit_is_not_pushed ... FAILED
test sim::projectile_flame::push_tests::shield_blocked_factor_does_not_scale_the_push ... FAILED
thread 'sim::projectile_flame::push_tests::a_body_killed_by_the_hit_is_not_pushed' (55733514) panicked at src/sim/projectile_flame_push_tests.rs:73:5:
dead body was pushed: 1.1666666
thread 'sim::projectile_flame::push_tests::shield_blocked_factor_does_not_scale_the_push' (55733516) panicked at src/sim/projectile_flame_push_tests.rs:122:5:
blocked push 0.5833333, expected unscaled 1.1666666
```

- Green command after restore: `cargo test projectile_flame > <log> 2>&1`;
  exit `0`; `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 1575 filtered out; finished in 0.00s`.
  The 10 are the five `alight_tests`, two `kindle_tests` and three `push_tests`;
  no existing burning/alight/flame assertion was relaxed or removed.

## 4. Pin and test results

- `cargo fmt` and `cargo fmt --check`: both clean.
- Targeted suite above: 10 passed, 0 failed.
- Full gate: see section 8.

Tests pin the bundle numbers locally, not through production constants:

- Lethal case: Ant hp `1.0`, flame damage `2.0`, owner `-1`; after one
  `step` hp is `0`, `alive` is false and both velocity components stay `0`.
- Live case: Ant at full hp gets exactly `0.35 * 2.0 / 0.6 = 1.1666666` along
  +x, with zero y component.
- Direct blocked fixture: `apply_alight_push(..., blocked = 0.5)` still gives
  `1.1666666`, not `0.5833333`.

## 5. PARITY wording and scripted counts

`PARITY.md` row 4 (section 2) and the row-4 bucket entry (section 3) gained one
`2026-12-17-flame-push-exact.md` sentence each: the `u.hp[n] > 0` guard and the
unscaled `0.35 * damage` arm are landed, `c3:3644` discards `B.h`'s shield
return, `blocked` only picks the sound, and the unscaled vector is pinned with
a direct `blocked < 1` fixture. No status, count or deferred-arm name moved:
the arrow perch redirect, stuck-arrow decal, oil ignition, flame query padding,
full projectile `alight` field and arrow kindled arm, away-from-fire blind guard
and cosmetic blind marker stay named. `Open: none` is unchanged.

Script checks after the edits (awk over `PARITY.md`, section delimited by the
`## 2.`/`## 3.`/`## 4.` headings, splitting table rows on `|`):

```text
rows=124 match=81 differs=36 missing=1 invented=6
accepted divergence=23 accepted by the rule=10 deliberate addition=4 total=37
```

## 6. Factual errors and caveats found in the brief and feasibility-5

1. **Material: no shielded flammable target exists in this port.** Feasibility-5
   §2 rank 3 (`:101-105`) says a shield-facing flammable body takes the full
   knockback and proposes such a target as the test. `UNIT_DEFS` carries the
   only shield on `Roman` (`assets/data/unit-stats.json:5`, arc `0.5`, block
   `0.5`), while `flammability_for` (`src/sim/defs_table.rs:39-45`) gives a
   positive value only to `Ant`/`SoldierAnt` (`0.8`) and `AntHill` (`0.35`);
   every other def is `0`. `damage::apply_cause` reads the *target's* shield
   (`src/sim/damage.rs:100-106`), so `blocked == 1.0` for every body that
   `first_flammable_hit` can select. The rank-3 change is therefore a faithful
   structural fix with no currently observable live effect, and its fail-on-old
   proof has to drive the extracted helper with a direct `blocked < 1` fixture.
   This brief's parenthetical "or a direct `blocked < 1` fixture" is correct and
   is what was used.
2. **Material: the flammability list in feasibility-5 §2 rank 1 (`:69-72`) is
   not live.** It names Rat 1, Ape 0.7, Zombie 0.6, Snake/Necromancer 0.5 and
   Soldier/Giant 0.3, but those numbers come from the JSON `special` prose and
   `flammability_for` returns `0` for all of them. Only Ant/SoldierAnt and the
   hill can ignite today. The landed #154 tests use an Ant, so nothing in this
   wave depended on the wrong list.
3. **Minor: line drift.** Feasibility-5 cites `src/sim/projectile_flame.rs:69`
   for the old push and `:61-71` for the arm; those are correct at its pinned
   `ad1572c` but shift by the constants added in #154 (push arithmetic was at
   `:77` at `2fe560e`). No code fact is wrong.
4. Brief line 7 and line 24 are correct: `c3:3647` is the guard and `c3:3653`
   pushes unscaled; the two changes belong to the same arm and one file.
   Feasibility-5's correction that `B.j` is the kindle helper, not a stun, is
   consistent with the landed #154 code and was kept.

## 7. Performance notes

No new RNG draw, allocation, state or per-tick pass. The guard is one `hp`
read after `apply_cause` has already written the field; `apply_alight_push` is
the same `hypot` clamp and division that were previously inline, extracted so
the unscaled vector has a direct test seam. `blocked` is still computed by
`apply_cause` and consumed by the sound selector, so no arithmetic is added.
Full-gate timings are in the gate log; no GUI capture was taken or needed, as
both behaviours are sim-visible.

## 8. Gate block

Background run of `scripts/gate.sh` (which runs `cargo fmt --check`,
`cargo clippy`, `cargo test` and `cargo build --release`) finished with
`GATE_EXIT=0`. All three `test result:` lines, read from the redirected log:

```text
test result: ok. 1568 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 87.21s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 24.94s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The gate log has five compiler warnings (four unused imports, one unused
variable) in files this wave did not touch; none reference
`projectile_flame.rs` or either flame test module. All ten flame tests,
including the three new `push_tests`, report `ok` inside the full suite. No
hang, failure or diagnosis was needed.
