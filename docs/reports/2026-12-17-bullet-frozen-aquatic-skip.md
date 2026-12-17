# 2026-12-17 — swept bullet skips a frozen aquatic body

Implementation of `docs/briefs/2026-12-17-bullet-frozen-aquatic-skip.md`, the
rank-1 slice of `docs/reports/2026-12-17-next-slice-feasibility-12.md`. One
tree, no worktree, no commit or push. Working branch
`fix/bullet-frozen-aquatic-skip`; `91e0f36` (#167) is the production base.

## 1. Production change

- `src/sim/defs_flags.rs`: new `aquatic_for(name)` returns true for `Piranha`
  only (`c3:5185`). It is deliberately not `swims_for`, which also matches
  Alligator, Rat, Snake and both Ants.
- `src/sim/defs_table.rs`: re-export `aquatic_for` beside `deep_walker_for`.
- `src/sim/projectile_hit.rs`: `first_hit` now skips a body when
  `aquatic_for(&UNIT_DEFS[u.def].name) && w.ice.frozen_at(u.pos, &w.water)`
  (`c3:6323`). No new state. The bundle's explicit `v = ice.cells > 0 &&
  water.cells > 0` gate (`c3:6269`) is omitted because `frozen_at` already
  requires a live ice cell and water at or above `WET_LEVEL`.
- `src/sim/terrain_ice_field.rs` and `src/sim/terrain_mask.rs` untouched:
  `frozen_at` (`terrain_ice_field.rs:187-189`) and `WET_LEVEL = 0.05`
  (`terrain_mask.rs:30`) are reused unchanged.
- `src/sim/mod.rs`: `#[cfg(test)] mod bullet_frozen_aquatic_tests;`.

## 2. Verified bundle lines (`docs/research/assets/c3e6031.pretty.js`)

- `:6255-6261` `V[t] = O.c[t].aquatic ? 1 : 0`.
- `:6269` `v = t.ice.cells > 0 && d.cells > 0`.
- `:6322-6325` `if (v && 1 === V[h[e]] && d.frozenAt(o[e], r[e])) continue;`
  before the submerged skip and the segment test.
- `:5180-5186` Piranha descriptor: `aquatic: !0`, `swims: !0`.
- `:12019-12027` `frozenAt`: `n.hp[c] > 0 && this.level[c] >= f`; `f = 0.05`
  at `:11956` (`:11952` is `const c = 8,`). `frozen_at` matches this.
- Only the Piranha carries `aquatic` in either game module; `module527.txt`
  has none.

## 3. Tests

New `src/sim/bullet_frozen_aquatic_tests.rs`, 162 lines. The oracle reads
`ice.hp_at > 0 && water.depth_at >= WET_LEVEL` plus the Piranha name directly,
never `aquatic_for` or `frozen_at`, and compiles against `91e0f36`. Fixture:
`World::new(800, 600, 3)`, water dab radius 60 and ice dab radius 16 at
`(400, 300)`, `rebuild_water()`, one team-0 body, one team-1 bullet swept
horizontally through the body.

- `frozen_piranha_is_skipped_by_the_bullet_sweep` -> `None`.
- `unfrozen_piranha_is_hit_by_the_bullet_sweep` (water, no ice) -> `Some(0)`.
- `ice_with_no_water_does_not_skip` -> `Some(0)`.
- `broken_ice_cell_does_not_skip` (`ice.harm(AT, 8.0, 2.0, 1.0)`) -> `Some(0)`.
- `soldier_on_the_frozen_cell_is_hit` -> `Some(0)`.

Executed results, production restored:

| Command | Result |
|---|---|
| `cargo test --lib bullet_frozen_aquatic -- --nocapture` | 5 passed, 0 failed |
| `cargo test --lib bullet` | 17 passed, 0 failed (includes `bullet_submerged_tests`, `bullet_push_tests`, `projectile_step` bullet) |
| `cargo test --lib at_point` | 7 passed, 0 failed |
| `cargo test --lib behaviour_ice` | 1 passed, 0 failed |
| `cargo test --lib projectile_arrow` | 11 passed, 0 failed |
| `cargo test --lib behaviour_water` | 1 passed, 0 failed |
| `cargo fmt --check` | clean |

The seven compiler warnings in the test build are pre-existing unused-import
and unused-mut warnings in unrelated files; none is in a changed file.

## 4. Fail-on-old evidence

Production `src/sim/projectile_hit.rs` was restored byte-identically from
`git show 91e0f36:src/sim/projectile_hit.rs` while the new test module stayed
in place. SHA-256 before the swap and after the restore matched exactly:

- `projectile_hit.rs` `b5910258fa113329b789f4bbeb79d70e94fd3f7d5e7751fd434b941dd53987d1`
- `defs_flags.rs` `dc70cedc459eeb7f96f9a5f56911f4e09c89a72c4d39da157f517f9b9f0941e3`
- `defs_table.rs` `82539a5f766100f9ab97fe7ec1ead127b6d8db328aeb0d7e1f1b090d3fb19390`

Old production SHA during the red run:
`b67f0288f199cd01982c7c9d210ad9c7e048e13b65e195d1d953bf28b63ef6d3`.
`diff` of the before/after SHA files printed nothing and the restore was
confirmed. `cargo test --lib bullet_frozen_aquatic -- --nocapture` exited 101.
Exact failure:

```
running 5 tests

thread 'sim::bullet_frozen_aquatic_tests::frozen_piranha_is_skipped_by_the_bullet_sweep' (58296253) panicked at src/sim/bullet_frozen_aquatic_tests.rs:97:5:
assertion `left == right` failed: old first_hit hit the frozen Piranha
  left: Some(0)
 right: None
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test sim::bullet_frozen_aquatic_tests::ice_with_no_water_does_not_skip ... ok
test sim::bullet_frozen_aquatic_tests::unfrozen_piranha_is_hit_by_the_bullet_sweep ... ok
test sim::bullet_frozen_aquatic_tests::soldier_on_the_frozen_cell_is_hit ... ok
test sim::bullet_frozen_aquatic_tests::broken_ice_cell_does_not_skip ... ok
test sim::bullet_frozen_aquatic_tests::frozen_piranha_is_skipped_by_the_bullet_sweep ... FAILED

failures:
    sim::bullet_frozen_aquatic_tests::frozen_piranha_is_skipped_by_the_bullet_sweep
```

Only the frozen-Piranha case goes red; the four controls stay green.

## 5. PARITY wording and scripted counts

`PARITY.md` row 4 in section 2, row 4 in the section-3 bucket and the
2026-12-17 summary paragraph now record the landed skip with `c3:6323`,
`:5185`, `:12019-12027` and `:11956`, and note that `aquatic_for` is not
`swims_for`. No status moves: row 4 stays `differs` (accepted divergence).
Script check over the section-2 table: 124 rows, 81 match / 36 differs /
1 missing / 6 invented. Section-3 buckets: 22 plain accepted divergence plus
one `accepted divergence: feature-complete` (23), 9 plain accepted by the rule
plus one `accepted by the rule: feature-complete` (10), 4 deliberate
additions, 37 total, Open none. All four counts and all three buckets are
unchanged.

## 6. Performance and scope notes

`aquatic_for` is one string compare and `frozen_at` is two lattice reads; both
run only for a body that already survived the earlier skip terms in the sweep.
No per-tick allocation, no new field, no change to other projectile paths.
Targeted test groups finish in 0.00 s each; the compile on the restored source
took about 24 s. No capture was taken (the brief forbids it, and `first_hit` is
sim-visible). The golden trajectory digest may change if a frozen Piranha is
present in the pinned battle; the coordinator re-records `GOLDEN` only if the
determinism test goes red.

This lane did not run the gate. Coordinator ran `scripts/gate.sh` in the main session after the lane stopped: `BULLET_FROZEN_AQUATIC_GATE_EXIT=0`, `FMT_OK`. Log `/tmp/bd-bullet-frozen-aquatic-gate.log`: `ok. 1618 passed; 0 failed; 17 ignored; finished in 93.68s`; `ok. 48 passed; 0 failed; finished in 34.22s`; `ok. 0 passed; 0 failed; finished in 0.00s`. Golden digest stayed green, no re-record needed.

## 7. Factual errors found in the brief and feasibility report

1. Brief line 13 says the branch is at `91e0f36`; before edits it was at
   `6c51c7e` (`docs: twelfth residual slice feasibility`), with `91e0f36` an
   ancestor. Feasibility-12 line 4 carries the same stale HEAD.
2. Feasibility-12 line 49 gives `f = 0.05` at `:11952`; the value is at
   `c3:11956`, while `:11952` is `const c = 8,`. The `:11952-11956` range used
   in `bullet_submerged_tests.rs` is correct.
3. Feasibility-12 line 69 and brief-derived fixture wording give
   `mk_unit(defs::index_of("Piranha"), 0, AT)`; the real signature is
   `mk_unit(id, team, def, pos)`. The test uses
   `mk_unit(0, 0, index_of("Piranha"), AT)`.
4. Feasibility-12 line 116 estimates `projectile_hit.rs` at `192 -> ~193`;
   rustfmt wraps the added `||` term into eight lines, so the file is 199
   lines after the change, still under the 200-line cap.
5. No other factual error was found. Bundle lines, the Piranha-only `aquatic`
   flag, `frozen_at` semantics, the redundant `v` gate, the deferred ranks 2
   and 3, and the PARITY counts all check out.

## 8. Changed files and line caps

| File | Lines | Cap |
|---|---|---|
| `src/sim/projectile_hit.rs` | 199 | 200 |
| `src/sim/defs_flags.rs` | 100 | 200 |
| `src/sim/defs_table.rs` | 131 | 200 |
| `src/sim/mod.rs` | 179 | 200 |
| `src/sim/bullet_frozen_aquatic_tests.rs` (new) | 162 | 200 |
| `PARITY.md` | edited, doc | n/a |
| `docs/reports/2026-12-17-bullet-frozen-aquatic-skip.md` (new) | this report | n/a |

No commit, push, tag, PR, gate run, GUI launch or probe was made. The fail-on-old
scratch files live only in the session temp dir and are removed in this turn.
