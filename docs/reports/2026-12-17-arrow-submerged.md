# 2026-12-17 — arrow life-end uses the bundle's `submerged` predicate

Implementation of `docs/briefs/2026-12-17-arrow-submerged.md`. One tree, no worktree,
branch `fix/arrow-submerged`. No commit, push, tag, PR, gate, capture or GUI launch.

## 1. Factual checks and errors found

- **Brief line 3/14 and feasibility line 4 say HEAD is `163af6e`.** It is not: `git rev-parse HEAD`
  reads `bd1f642336643dcd53bf898d806ff730597292a8`, a docs-only commit ("docs: tenth residual
  slice feasibility") whose parent is `163af6e3bf9fa4397a1b47cf50161759edff4e58`. Every production
  file is byte-identical between the two, so the fail-on-old proof still reproduces 163af6e's
  behaviour at the tested code path. Flagged, not "fixed": no commit was made.
- **Feasibility section 3 asks for an unpiped `scripts/gate.sh` log as proof.** Brief line 23 forbids
  the full gate and `scripts/gate.sh`. The brief wins; no gate was run and the final line of this
  report records that the coordinator owns it.
- **Feasibility line 69's "compiles against 163af6e" is satisfied in substance.** The new test module
  reads only existing fields/methods (`WaterField::deep_cells`, `depth_at`, `Unit::undead`, `radius`,
  `z`, `defs::UNIT_DEFS`) and production `at_point`; its `x` oracle is a local transcription, not a
  new production symbol. Fail-on-old therefore restores the exact old skip line and leaves the new
  helpers in place, so the unchanged test file compiles and reports behaviour only.
- Every bundle citation checked out against `docs/research/assets/c3e6031.pretty.js`: `c3:3851`
  skip, `:12258-12262` `submerged`, `:12302` `v = 2.2`, `:12303-12304` `y = 4`/`w = 26`,
  `:12305-12310` `x`, `:11952-11956` `f/l/h/d = 0.05/0.45/1/0.75`, `deepWalker` Dragon `:1440`,
  Giant `:21354`, Zombie `:15222`, all risen `:5145`, ZombieAlligator `!1` at `:5775`. No data
  error in the brief or the feasibility report.

## 2. Production change

- `src/sim/projectile_hit.rs`: `at_point`'s body skip now calls `submerged(w, j)` instead of
  `super::damage::wet(w, j)` (`c3:3851`). Added `submerge_x` (the bundle's `x`, `c3:12305-12310`)
  and `submerged` (`c3:12258-12262`): no deep cells, non-deep-walker or `z > 0` reads dry, else
  `x(depthAt) >= radius * 2.2`. Depth comes from `w.water.depth_at`, the bundle's `depthAt`, not
  the ice-aware `World::depth_at`. `AT_POINT_REACH 5` and the alive/team/airborne skips are unchanged.
- `src/sim/defs_flags.rs`: `deep_walker_for(name)` for Dragon, Giant and Zombie; risen bodies are
  carried by `Unit::undead` (`c3:5145`), so no new unit state is stored. Re-exported through
  `src/sim/defs_table.rs`.
- `src/sim/terrain_mask.rs`: one constant `SUBMERGE_DEPTH_MAX = 1.0` (module 461 `h`, `c3:11954`);
  `DEEP_LEVEL 0.75` is the bundle's `d`, deliberately not reused as the `x` upper bound.
- `damage_wet.rs` is untouched: row 13's water armour still uses `wet` (`c3:12250-12256`). No land,
  dry/deep splash, mine-arm or sound arm changed. Flame grid-cell hit order and the arrow kindled
  field stay deferred.

## 3. Targeted tests

`src/sim/at_point_tests.rs` (new, 160 lines) is wired into `src/sim/mod.rs`. Seven tests, all green:

```
running 7 tests
test sim::at_point_tests::x_ramp_pins_the_bundle_endpoints ... ok
test sim::at_point_tests::dry_body_is_still_hit ... ok
test sim::at_point_tests::shallow_wet_body_is_hit_at_the_arrow_endpoint ... ok
test sim::at_point_tests::deep_water_deep_walker_still_skips ... ok
test sim::at_point_tests::deep_water_risen_non_zombie_still_skips ... ok
test sim::at_point_tests::deep_water_non_walker_is_hit ... ok
test sim::at_point_tests::spent_arrow_expiry_hits_the_shallow_wet_body ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 0.00s
```

The shallow fixture is a 1 px water dab on cell (50, 38) centre `(404, 308)`: `deepCells == 0` and
`depthAt = 0.3375`, so it is wet but never submerged. The deep fixture is a 120 px dab centred
`(400, 300)` with `depthAt = 1` and deep cells present. Expected hit/skip comes from a local `x`
transcription pinned at 0 below 0.05, 4 at 0.45 and 26 at 1.0, not from the production helper.

Existing arrow/water tests, run with their real module paths after the first pass used too-short
filters and matched zero tests (corrected, see section 6):

| Filter | Result |
|---|---|
| `projectile_path_tests` | 6 passed, 0 failed |
| `landing_tests` | 12 passed, 0 failed (includes `projectile_arrow::landing_tests`) |
| `mine_tests` | 5 passed, 0 failed |
| `block_sound_tests` | 4 passed, 0 failed |
| `behaviour_water_tests` | 1 passed, 0 failed |
| `terrain_mask::field::tests` | 4 passed, 0 failed |

## 4. Fail-on-old proof

Before the red run, `shasum -a 256 src/sim/projectile_hit.rs` was
`5924c97d3288884ed389c81e62f701f146623f4f4cc29484b6366ccbf03d5519`. The single skip line was then
restored byte-for-byte to 163af6e's `super::damage::wet(w, j)`; `cargo test at_point_tests` gave:

```
running 7 tests
test sim::at_point_tests::x_ramp_pins_the_bundle_endpoints ... ok
test sim::at_point_tests::dry_body_is_still_hit ... ok
test sim::at_point_tests::deep_water_deep_walker_still_skips ... ok
test sim::at_point_tests::shallow_wet_body_is_hit_at_the_arrow_endpoint ... FAILED
test sim::at_point_tests::spent_arrow_expiry_hits_the_shallow_wet_body ... FAILED
test sim::at_point_tests::deep_water_non_walker_is_hit ... FAILED

---- sim::at_point_tests::spent_arrow_expiry_hits_the_shallow_wet_body stdout ----
thread 'sim::at_point_tests::spent_arrow_expiry_hits_the_shallow_wet_body' (57658371) panicked at src/sim/at_point_tests.rs:156:5:
spent arrow never reached the shallow body

---- sim::at_point_tests::shallow_wet_body_is_hit_at_the_arrow_endpoint stdout ----
thread 'sim::at_point_tests::shallow_wet_body_is_hit_at_the_arrow_endpoint' (57658370) panicked at src/sim/at_point_tests.rs:105:5:
assertion `left == right` failed: old wet skip passed the shallow body through
  left: None
 right: Some(0)

---- sim::at_point_tests::deep_water_non_walker_is_hit stdout ----
thread 'sim::at_point_tests::deep_water_non_walker_is_hit' (57658367) panicked at src/sim/at_point_tests.rs:141:5:
assertion `left == right` failed
  left: None
 right: Some(0)

test result: FAILED. 4 passed; 3 failed; 0 ignored; 0 measured; 1614 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
```

Production was then restored. The post-restore checksum is
`5924c97d3288884ed389c81e62f701f146623f4f4cc29484b6366ccbf03d5519`, identical to before the red
run. The green seven-test run in section 3 was re-run after restoration. No reverted production is
left in the tree.

## 5. PARITY wording and scripted counts

`PARITY.md` gained one section-1 paragraph, one sentence in row 4's section-2 delta and one in row
4's section-3 accepted-divergence wording. Row 4 stays `differs` / accepted divergence; no row,
status or bucket moved. Script-check after the edit (`awk` over section 2 and section 3 plus `rg -c`):

```
124   81 match   36 differs   1 missing   6 invented
23 accepted divergence   10 accepted by the rule   4 deliberate addition   = 37
```

Open: none. The `x` upper-bound choice (`h = 1`, not `DEEP_LEVEL 0.75`) and the risen `undead`
path are named in the report and the row so a later lane does not regress them.

## 6. Performance and execution notes

- No GUI launch, capture, worktree, gate, commit or push. Incremental `cargo test` compile was
  19-23 s per changed-source run, 0.12-0.40 s afterward; each targeted test group finished in
  0.00 s. `cargo fmt` and `cargo fmt --check` are both clean.
- Seven pre-existing compiler warnings in unrelated files (`chrome_controls_tests.rs`,
  `e2e_hover_tests.rs`, `arm_layer.rs`, `terrain_ice_stroke_tests.rs`) remain untouched; no new
  warning comes from the changed files.
- `wc -l` after formatting: `projectile_hit.rs` 160, `defs_flags.rs` 93, `defs_table.rs` 131,
  `terrain_mask.rs` 133, `mod.rs` 173, `at_point_tests.rs` 160; all under the 200-line cap.
- Execution mistakes made and corrected in this lane: one `rg -rn` call used `-r` (replace) instead
  of `-n` and printed garbled matches but changed no file; one `sed -n` call was blocked by the
  shell guard and replaced with `read`; the first targeted-test chain used filter names
  `projectile_arrow_landing_tests` and `terrain_mask_field_tests` that matched zero tests because
  the modules nest under `projectile_arrow::landing_tests` and `terrain_mask::field::tests`, and was
  re-run with the correct paths (section 3).

This lane did not run `scripts/gate.sh` or `cargo test` without a filter. The coordinator ran
`scripts/gate.sh` in the main session after the lane stopped: `ARROW_SUBMERGED_GATE_EXIT=0`,
`FMT_OK`; all three `test result:` lines from `/tmp/bd-arrow-submerged-gate.log`:
`ok. 1604 passed; 0 failed; 17 ignored; finished in 95.71s`; `ok. 48 passed; 0 failed; finished in 25.95s`;
`ok. 0 passed; 0 failed; finished in 0.00s`.
