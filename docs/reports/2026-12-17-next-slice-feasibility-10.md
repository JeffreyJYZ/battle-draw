# 2026-12-17 — tenth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-10.md`. One tree, no worktree.
HEAD `163af6e3bf9fa4397a1b47cf50161759edff4e58` (PR #164); `git status --short` showed only the
untracked brief before this report. Bundle citations are lines in
`docs/research/assets/c3e6031.pretty.js` (`c3`). No source, test, PARITY, asset, brief or existing
report was touched; no gate, build, capture, commit or push was run.

## 0. Factual checks and errors

1. Brief line 3 checks out. `git log -12` ends at #164; #163 set Roman `block` 0.65 and #164 changed
   the arrow shield sound. Feasibility-9's rank 1 and rank 2 both landed, so its "dispatch rank 1"
   recommendation is fully superseded, as are feasibility-7's and -8's earlier lists.
2. Brief line 29 checks out. `PARITY.md:11-20` gives 124 rows, 81 match / 36 differs / 1 missing /
   6 invented; buckets 23 accepted divergence / 10 accepted by rule / 4 deliberate addition;
   **Open: none**. 36 + 1 = 37 = 23 + 10 + 4. No count or status may move here.
3. **No new data error found.** The brief's "sibling data error" lead is exhausted. The only two
   shield declarations are Roman `arc 0.5, block 0.65, brace 40` (`c3:5549`, already fixed in #163)
   and Knight `arc 0.5, block 0.55, brace 0` (`c3:15931`), and Knight is `unpaintable` (`:15907`)
   with no port brush. `c3:7264` `block: v(0.15,1,2,0.1)` is a sound-bed magnitude, not a shield.
   Every water/density/ice field checked against the bundle matches the JSON: Dragon waterPace 0.7
   (`:1441`), iceGrip 1 (`:1446`), density 6 (`:1447`); Giant density 5 (`:21360`), iceGrip 1
   (`:21359`); Cavalry 0.05/2 (`:15614-15615`); Cheetah 110/0.6/1.2 (`:23133`, `:23146`, `:23122`);
   Alligator waterArmor 0.5 (`:2101`), density 1.5 (`:2108`), waterPace 1.5 (`:2104`). The Frog's
   waterPace 1.4 (`:19581`) and density 0.3 (`:19587`) belong to an `unpaintable` prop (`:19583`).
   `melee_reach_extra` is filled by `src/sim/defs_flags.rs:72`, not by `unit-stats.json`.
4. No factual error found in the brief or in any prior feasibility/decomposition report. Every pinned
   constant in feasibility-9's rank 3 was re-read and holds: `v = 2.2` (`c3:12302`), `x` at
   `:12305-12310`, `f/l/h/d = 0.05/0.45/1/0.75` (`:11952-11956`), and `deepWalker` Dragon (`:1440`),
   Giant (`:21354`), Zombie (`:15222`), all risen via `:5145`, with ZombieAlligator overridden false
   (`:5775`). The port carries `WET_LEVEL 0.05`, `SHALLOW_LEVEL 0.45`, `DEEP_LEVEL 0.75` and 8 px
   tiles (`src/sim/terrain_mask.rs:30-34`, `src/sim/terrain_cells.rs`), but no `h = 1` constant and
   no `deepWalker` lookup.

## 1. Assessment

One bounded, code-reachable mismatch remains: the arrow's life-end body test skips a body with
`wet`, where the bundle uses `submerged`. It needs no new asset, draw channel, state or capture:
`WaterField::deep_cells`, `depth_at`, the def-name helper pattern and `Unit::undead` already exist.
The flame grid-cell hit order is real but blocked on a grid oracle; every other nominated arm needs
new state, a published channel, a wall grid, or a capture this brief forbids.

## 2. Ranked next three candidate slices

### 1. Arrow end-point skip should use `submerged`, not `wet` (recommended)

- Bundle: `c3:3851` skips with `t.water.submerged(u, e, O.c[u.type[e]])`; definition at
  `c3:12258-12262`: `!(deepCells == 0 || !deepWalker || z > 0) && x(depthAt) >= radius * v`.
  `v = 2.2` (`:12302`), `x` at `:12305-12310`, constants `f/l/h = 0.05/0.45/1` (`:11952-11956`).
  `deepWalker` true for Dragon (`:1440`), Giant (`:21354`), Zombie (`:15222`) and all risen
  (`:5145`), false for ZombieAlligator (`:5775`, unpaintable here).
- Production: `src/sim/projectile_hit.rs:105-117` `at_point`, line 108 calls
  `super::damage::wet(w, j)` (`src/sim/damage_wet.rs:13-24`, threshold `WET_DEPTH 0.05`). Replace
  that skip with a local `submerged(w, j)` helper reading `w.water.deep_cells()` and `depth_at`
  (`src/sim/terrain_mask_field_query.rs:21,38`), `u.z`, a def-name `deep_walker_for` helper in
  `src/sim/defs_flags.rs` (Dragon/Giant/Zombie plus `u.undead`), `radius * 2.2` and `x(depth)`.
  Add one `SUBMERGE_DEPTH_MAX 1.0` constant (`h`), reuse `WET_LEVEL`/`SHALLOW_LEVEL`; do not reuse
  `DEEP_LEVEL 0.75`, which is the bundle's `d`, not its `h`. Keep `AT_POINT_REACH 5` and the
  `airborne`/team skips byte-identical.
- Live change: an arrow landing near a body in shallow or moderate water now hits where the port
  currently passes through; deep-walking bodies (Dragon, Giant, Zombie, risen) still skip in deep
  water. Dry landings and all unit/prop landing arms are unchanged.
- Tests: new `src/sim/at_point_tests.rs` hooked beside `projectile_hit.rs`; drive production
  `at_point`. Fail-on-old case: a shallow-wet Roman (depth >= 0.05, `deepCells == 0`) is currently
  skipped, assert `Some(j)`; controls: a dry body hits and a deep-water risen body still skips.
  Add a direct `x` oracle asserting 0 below 0.05, 4 at 0.45 and 26 at 1.0.
- Fail-on-old plan: compiles against `163af6e` (the test reads only existing fields and the
  production `at_point`); red on the shallow-wet assertion because old `wet` returns true.
- Files: `projectile_hit.rs`, `defs_flags.rs`, new `at_point_tests.rs`; plus one constant in
  `terrain_mask.rs`. Four files, no new state stored on `Unit` or `Projectile`.

### 2. Flame grid-cell hit order should follow the bundle's scan (real but blocked)

- Bundle: `c3:3618-3634` walks grid cells over `T = w + j + 5` in `cellStart`/`items` order;
  `c3:3645` draws one kindle roll per body, so order changes which body ignites under a seed.
- Production: `src/sim/projectile_hit.rs:61-100` `flammable_hits` sorts by path fraction then index.
  The port has `w.grid`/`grid_cell` (`src/sim/world.rs:34-35`) but no proof its tile matches the
  bundle's query tile, and no `cellStart` seam (`docs/reports/...feasibility-8.md:33,98`).
- Live change: with two in-reach bodies the ignition winner can change under a fixed seed; damage
  totals and the single `c3:3661` halving do not.
- Tests / fail-on-old: two bodies whose cell order differs from distance order, pinned kindle draws;
  compiles, but only after a grid-build seam and a proven tile match. Not dispatchable as-is.

### 3. Arrow kindles a flammable target on hit (correctness fix, needs new state)

- Bundle: `c3:3863` `l >= 0 && p.alight[e] && B.m(t, l, W.a)` before the damage at `:3895`.
- Production: `src/sim/projectile_arrow.rs:51-93` has no projectile `alight` flag, so the arm is
  unreachable; the flame-side kindle landed in #154 but the arrow cannot select it.
- Live change: an alight arrow would kindle a flammable body it hits; every current Archer arrow
  is non-alight, so there is no code path to change without first adding a projectile field and an
  archer variant. This is infrastructure, not a bounded next slice.

## 3. Recommendation

Dispatch rank 1 alone. One writer owns `src/sim/projectile_hit.rs` (the `at_point` skip and a local
helper), `src/sim/defs_flags.rs` (one name-map helper) and the new `src/sim/at_point_tests.rs`, plus
one constant in `src/sim/terrain_mask.rs`. No second writer, no worktree, no new `Unit`/`Projectile`
state. Line-cap estimate: roughly 20 new `projectile_hit.rs` lines (~127 today, stays under 200),
about 8 lines in `defs_flags.rs` (86 today), one constant line, and a ~70-line test module.
Proof before any completion claim: a pinned red-then-green log with HEAD production restored
byte-identically for the red run, an unpiped `scripts/gate.sh` log with its `test result:` lines,
and no PARITY wording change (row 4 stays `differs`, accepted divergence). No capture needed:
`at_point` is sim-visible. Counts stay 81/36/1/6 and buckets 23/10/4, Open none.

## 4. Blockers and facts for the coordinator

- Every residual row is an accepted bucket. Rank 1 narrows row 4's arrow-path wording; it closes no
  row and moves no PARITY status or count. Do not "fix" `wet` in `damage_wet.rs`: row 13's water
  armour depends on it; the bug is the arrow's choice of predicate at `projectile_hit.rs:108`.
- The `deepWalker` lookup must treat risen units via `Unit::undead` (the bundle sets `deepWalker !0`
  on every risen template at `c3:5145`), not only the three base names. ZombieAlligator is
  `!1` at `:5775` but has no port brush.
- Do not pass `DEEP_LEVEL 0.75` as the `x` upper bound: the bundle's `h` is `1` (`:11954`), and `x`
  reaches 26 at depth 1 (`:12304`, `:12309`). A shallow pond has `deepCells == 0`, which already
  makes `submerged` false, so that is the clean fail-on-old fixture.
- Rank 2 remains blocked on a proven grid tile and a `cellStart` seam; do not dispatch it as a small
  slice. Rank 3 needs a new projectile field, so it is infrastructure.
- Perch redirect, stuck-arrow decal, oil, full arrow `alight`, away-fire blind guard, flock filters,
  pose channels, live meat ramp, Barrel triggers/peels/flying hats, row 75, row 78 and the wall
  raycast still lack a write path, a published channel, a grid or a permitted capture, or are
  accepted/test-only. The wall raycast needs the bundle's tile grid (`c3:1127-1154`); the port has
  only stamp boxes (`src/sim/terrain.rs:139-146`).
- No gate, test suite, build or capture was run in this lane, per the brief. No completion claim
  about any implementation is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-10.md`.
Summary: feasibility-9's rank 1 and rank 2 landed as #163 and #164, and the data/stat audit found no
new sibling error, so one bounded slice remains: the arrow's life-end skip uses `wet` where the
bundle uses `submerged` (`c3:3851`, `:12258-12262`). A shallow-wet fail-on-old test drives production
`at_point` and compiles against `163af6e`; four files, no new state. Flame grid-cell hit order is
real but blocked on a grid oracle, and the arrow kindle arm needs a projectile field.
