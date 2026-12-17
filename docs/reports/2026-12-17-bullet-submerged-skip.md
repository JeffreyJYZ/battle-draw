# 2026-12-17: swept bullet skips submerged targets

Implementation of `docs/briefs/2026-12-17-bullet-submerged-skip.md`, the bounded
rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-11.md`.
One tree, no worktree. No commit, push, tag, PR, gate or GUI launch.

## 1. Production summary

`src/sim/projectile_hit.rs` `first_hit` now adds one predicate to its per-body
skip: `|| submerged(w, j)`. The bundle skips a submerged body before the segment
test (`c3:6325`) under `f = deepCells > 0` (`c3:6268`); the shared helper
`submerged` already folds `deep_cells() == 0`, so no outer `f` gate and no new
state are needed. Dead, same-team, airborne and `passed` skips stay byte-identical.

Two doc comments were corrected: `first_hit` now cites `c3:6325` for the
submerged skip beside its existing `c3:6322` and `c3:6328-6334` citations, and
`submerged` now records both call sites, the arrow endpoint (`c3:3851`) and the
swept body loop (`c3:6325`). The helper's body was not changed.

`src/sim/mod.rs` gains the `#[cfg(test)] mod bullet_submerged_tests;` hook beside
the other sim test modules. `src/sim/bullet_submerged_tests.rs` is new.
`src/sim/projectile_step.rs` and `src/sim/at_point_tests.rs` were not touched.

## 2. Bundle lines verified

- `docs/research/assets/c3e6031.pretty.js:6268`: `f = d.deepCells > 0`.
- `:6322`: `if (l[e] <= 0 || e === U) continue`.
- `:6325`: `if (f && d.submerged(u, e, O.c[h[e]])) continue`.
- `:6328-6334`: projection onto the step, clamped to `[0,1]`, nearest fraction kept.
- `:12258-12262`: `submerged(u, i, t)` is `!(deepCells === 0 || !deepWalker || z > 0)` and `x(depthAt) >= radius * v`.
- `:12302`: `v = 2.2`; `:12305-12310`: the `x` ramp; `:11952-11956`: `f/l/h = 0.05/0.45/1`.
- `src/sim/defs_flags.rs:59-61` matches the deep-walker set (Dragon, Giant, Zombie), with risen carried by `Unit::undead`.

Every citation in the brief and feasibility-11 report that was checked against
the bundle is correct. Zombie radius 8.63 (`unit-stats.json:18`) needs `x >= 18.99`,
below the 26 ceiling, so the skip is reachable; Dragon and Giant radius 19 need
41.8 and stay controls.

## 3. Targeted tests

All runs used the repo's `cargo test` with a single module or name filter; no
full gate, clippy or release build was run in this lane.

| Command | Result |
|---|---|
| `cargo test sim::bullet_submerged_tests` | 4 passed, 0 failed |
| `cargo test sim::at_point_tests` | 7 passed, 0 failed |
| `cargo test sim::projectile_path_tests` | 6 passed, 0 failed |
| `cargo test sim::barrel_shot_tests` | 4 passed, 0 failed |
| `cargo test penetration_` | 7 passed, 0 failed |
| `cargo test shield_facing` | 3 passed, 0 failed |
| `cargo test eye_shot_arrow_blinds` | 1 passed, 0 failed |
| `cargo test zombie_bite_infects` | 1 passed, 0 failed |

The new module drives production `first_hit` with a team-1 bullet swept through
a team-0 body at fraction 0.5. It asserts `None` for a deep-water Zombie and a
deep-water risen Soldier, and `Some(0)` for a dry Zombie and a deep-water
ordinary Soldier, with the hit point pinned to the body centre. Every expected
value comes from an independent local transcription of the `x` ramp and the
`submerged` predicate, not from the production helper. The seven pre-existing
compiler warnings in unrelated test files were present before this slice and
were not changed.

## 4. Fail-on-old evidence

Checksum before the temporary revert and after the restore, both identical:

```
30b6bf94912ae65d2270535392ab86d18b5ddd3674d1f97024591768a269f94d  src/sim/projectile_hit.rs
```

With only the production skip condition restored to its `30a5487` form
(`if !u.alive || u.team == p.team || u.airborne() || j as i32 == p.passed`), the
targeted run compiled and failed exactly on the two submerged cases:

```
running 4 tests
test sim::bullet_submerged_tests::dry_zombie_is_hit_by_the_bullet_sweep ... ok
test sim::bullet_submerged_tests::deep_water_non_walker_is_hit_by_the_bullet_sweep ... ok

thread 'sim::bullet_submerged_tests::deep_water_risen_non_zombie_is_skipped' (57949515) panicked at src/sim/bullet_submerged_tests.rs:155:5:
assertion `left == right` failed: old first_hit hit the risen deep-walker
  left: Some((0, Vec2 { x: 400.0, y: 300.0 }))
 right: None

thread 'sim::bullet_submerged_tests::deep_water_zombie_is_skipped_by_the_bullet_sweep' (57949516) panicked at src/sim/bullet_submerged_tests.rs:108:5:
assertion `left == right` failed: old first_hit hit the submerged Zombie
  left: Some((0, Vec2 { x: 400.0, y: 300.0 }))
 right: None

test sim::bullet_submerged_tests::deep_water_risen_non_zombie_is_skipped ... FAILED
test sim::bullet_submerged_tests::deep_water_zombie_is_skipped_by_the_bullet_sweep ... FAILED

test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 1621 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
```

After restoring the skip, `cargo fmt --check` was clean and
`cargo test sim::bullet_submerged_tests` was 4 passed, 0 failed. Production is
left byte-identical to the pre-revert checksum. The captured output file was
removed in the same turn.

## 5. PARITY wording and scripted counts

Row 4 records the landed swept-bullet skip with `c3:6325` and the helper
citation, the four test cases and the unchanged accepted-divergence bucket. The
section-1 bucket paragraph records the same day's landing and states that no
row moves. No status, count or bucket changed.

Script check after the edits:

```
awk '/^## 2\. Feature parity/{s=2;next} /^## 3\./{s=0} s==2 && /^\| [0-9]+[abc]? \|/{r++; split($0,a,"|"); st=a[4]; gsub(/^ +| +$/,"",st); c[st]++} END{print "rows",r; for(k in c) print k,c[k]}' PARITY.md
rows 124 / match 81 / differs 36 / missing 1 / invented 6

awk '/^## 3\. Buckets/{s=3;next} /^## 4\./{s=0} s==3 && /^\| [0-9]+[abc]? \|/{r++; split($0,a,"|"); b=a[4]; gsub(/^ +| +$/,"",b); if(b ~ /^accepted divergence/) b="accepted divergence"; if(b ~ /^accepted by the rule/) b="accepted by the rule"; c[b]++} END{print "bucket rows",r; for(k in c) print k,c[k]}' PARITY.md
bucket rows 37 / accepted divergence 23 / accepted by the rule 10 / deliberate addition 4
```

`Open: none` is unchanged.

## 6. Facts flagged in the brief or feasibility report

1. Brief line 13 says the branch is `fix/bullet-submerged-skip` at `30a5487`.
   The branch name is correct, but HEAD is `4e8336a` (`docs: eleventh residual
   slice feasibility`), a docs-only commit directly on top of `30a5487`. The
   production tree is byte-identical to `30a5487`, so the fail-on-old argument
   still holds; the HEAD reference is stale by one docs commit.
2. Feasibility-11 line 61 suggests hooking the new module with
   `#[cfg(test)] #[path]` beside `projectile_hit.rs`. The module is instead
   hooked with `#[cfg(test)] mod bullet_submerged_tests;` in `src/sim/mod.rs`,
   matching every existing sim test module. This is a wiring choice, not a
   report error.
3. No other factual error was found. Rank 2 bullet push and stun
   (`c3:6386-6398`), rank 3 Dragon and Giant deflect (`c3:3500-3537`,
   `:6368-6371`), flame grid-cell order and every other divergence row stay
   deferred.

## 7. Performance and scope notes

- Production change is one boolean term in an existing loop; no allocation, no
  new state, no data or asset change, no draw-path change.
- `submerged` is now consulted once per candidate body in `first_hit`. It is a
  constant-time predicate over existing water and def tables, and the loop
  already computes the same body fields. No measurable runtime cost was
  expected and none was observed; targeted sim tests complete in 0.00 s.
- Compilation of the test target took 20 to 28 s from a cold incremental state;
  later targeted runs took under 1 s. Only targeted tests were run here.
- No capture, GUI launch or probe. `first_hit` is sim-visible, so a capture would
  add no evidence.
- File caps verified with `wc -l`: `projectile_hit.rs` 162,
  `bullet_submerged_tests.rs` 160, `mod.rs` 175. All are at or under 200.

## 8. Gate handoff

The lane did not run the full gate. Coordinator ran `scripts/gate.sh` in the main session after the lane stopped: `BULLET_SUBMERGED_GATE_EXIT=0`, `FMT_OK`; `/tmp/bd-bullet-submerged-gate.log`: `ok. 1608 passed; 0 failed; 17 ignored; finished in 100.58s`; `ok. 48 passed; 0 failed; finished in 24.69s`; `ok. 0 passed; 0 failed; finished in 0.00s`.

Report path: `docs/reports/2026-12-17-bullet-submerged-skip.md`.
