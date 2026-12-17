# 2026-12-17 — twelfth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-12.md`. One tree, no worktree.
HEAD `91e0f366cdb19017ef550bbf788b0cc468d3f75f` (#167), branch `post-167`; `git status --short`
showed only the untracked brief before this report. `c3` = `docs/research/assets/c3e6031.pretty.js`.
No source, test, data, PARITY, asset, brief or existing report was touched; no gate, test suite,
build, capture, commit or push was run.

## 0. Factual checks and errors

1. Brief line 7 checks out: `git log --oneline -6` ends at #167, then #166 swept-bullet
   submerged skip, #165 arrow submerged end, #164 arrow `Block` sound, #163 Roman block 0.65.
   Feasibility-11's ranks 1 and 2 both landed; its "dispatch rank 1" recommendation is fully
   superseded, as are the recommendation lines of feasibility-7 through -11.
2. Brief line 28 checks out: `PARITY.md:11-18,22` gives 124 rows, 81 match / 36 differs /
   1 missing / 6 invented; 37 differs-or-missing = 23 accepted divergence + 10 accepted by
   rule + 4 deliberate additions, **Open: none**. No count or status may move.
3. **Brief line 13 is still imprecise.** "Grenadier bandolier" is wrong: the bandolier is
   transcribed (`tools/geom/shapes.ts:215-220`, `2026-12-13-silhouette-audit.md:20`); the missing
   part is the held bomb. "Trees gap" names no defect line: field-pass has trees ending above the
   counts panel (`:108-109`), trees growing out of it (`:142-144`) and trees as identical clones
   (`:196-199`). "Red team units are blue" (`field-pass.md:209-211`) is intended parity, not a
   bug: `PARITY.md:42` row 42 records own `look.color`, not team tint. "Arms invisible", "Dragon
   forms" and the bandolier/bomb are geometry or rest-gate work (`silhouette-audit.md:19-20,33`)
   needing a capture this brief forbids. None is a bounded sim slice.
4. No other factual error was found in the brief or the prior feasibility/decomposition reports.
   Field-pass-2 is correctly labelled the coordinator's own reading (`field-pass-2.md:3-6`).
5. **New correctness finding, absent from every prior report and from PARITY row 4:** the shared
   bullet sweep never applies the bundle's frozen-aquatic skip (`c3:6323`). All state it needs
   already exists. **Second new finding:** the sweep also omits the near-miss morale suppression
   (`c3:6335-6338`, helper `c3:11228-11235`). Details in ranks 1 and 2.

## 1. Assessment

Two code-reachable mismatches remain in the shared bullet sweep, plus the already-known deflect
family. The cheapest reuses the port's `frozen_at` helper and a Piranha-only name check; the
second needs a morale table field and a timestamp on `Unit`. Every other nominated lead still
needs a new projectile or render channel, geometry regeneration, a wall grid, or a capture this
brief forbids. A bounded slice does remain; the "no bounded slice" verdict in feasibility-3 is
already superseded by later waves and is not repeated here.

## 2. Ranked next three candidate slices

### 1. Swept bullet hits must skip a frozen aquatic body (recommended)

- Bundle: `c3:6255-6261` builds `V[t] = O.c[t].aquatic ? 1 : 0`; `c3:6269` sets
  `v = ice.cells > 0 && water.cells > 0`; `c3:6323` then `continue`s on
  `v && 1 === V[h[e]] && d.frozenAt(o[e], r[e])` before the segment test. `frozenAt` is
  `hp[c] > 0 && level[c] >= f` (`c3:12019-12027`, `f = 0.05` at `:11952`). The only `aquatic`
  declaration in either game module is the Piranha (`c3:5180-5186`); `module527.txt` has none.
- Production: `src/sim/projectile_hit.rs:28-57` `first_hit` skips dead, same-team, airborne,
  `passed` and submerged bodies at `:35` but has no frozen-aquatic term. The port already has
  `IceField::frozen_at` (`src/sim/terrain_ice_field.rs:187-189`), `water.cells()` /
  `ice.cells()` (`src/sim/terrain_mask_field_query.rs:17`, `src/sim/terrain_ice_field.rs:123`)
  and Piranha data (`assets/data/unit-stats.json:15`). Add `aquatic_for(name)` next to
  `deep_walker_for` in `src/sim/defs_flags.rs:56-61`, re-export it at
  `src/sim/defs_table.rs:11-14`, and add one `||` term in `first_hit`'s skip. The port's
  `swims_for` (`defs_flags.rs:43-48`) is **not** the flag: it also includes Alligator, Rat,
  Snake and both Ants, which the bundle does not mark aquatic.
- Live change: a bullet swept through a Piranha standing on live ice over wet water passes
  through instead of hitting; the same Piranha on dry ground, on unfrozen water or under broken
  ice is still hit. Every non-aquatic body on the same ice, and every arrow, flame, grenade and
  plasma path, is unchanged. The explicit `v` gate is redundant: `frozen_at` already requires a
  live ice cell and water at or above `WET_LEVEL`.
- Tests: new `src/sim/bullet_frozen_aquatic_tests.rs`, hooked with `#[cfg(test)] mod` in
  `src/sim/mod.rs` (the wiring used by both landed ranks). Fixture: `World::new(800,600,3)`,
  a water dab of radius 60 and an ice dab of radius 16 at `AT = (400,300)`, then
  `rebuild_water()` (`src/sim/world_lattices.rs:37-45` builds both fields), one team-0 Piranha
  from `mk_unit(defs::index_of("Piranha"), 0, AT)`, one team-1 bullet swept through `AT`.
  Cases: (a) frozen Piranha -> `None`; (b) no ice -> `Some(0)`; (c) ice with no water -> hit;
  (d) ice cell broken to hp 0 -> hit; (e) Soldier on the same frozen cell -> hit. The oracle
  independently reads `ice.hp_at > 0 && water.depth_at >= 0.05` and the Piranha name, never the
  production skip.
- Fail-on-old: compiles unchanged against `91e0f36`. The test reads only `first_hit`, `World`,
  `mk_terrain`, `mk_unit`, `defs::index_of`, `frozen_at`/`hp_at` and existing `Unit` fields; no new
  production symbol is touched. Red only on (a); (b)-(e) stay green.

### 2. Near-miss bullets must suppress the body's morale (`c3:6335-6338`)

- Bundle: after the direct-hit test, `else if (y < z) { n = M + 10; A < n*n && Object(B.x)(t,e) }`,
  where `z` is the wall raycast fraction and `M` the body radius plus the plasma 4 px. `B.x`
  is export `x` (`c3:10910-10912`) resolving to `tt` (`c3:11228-11235`):
  `morale = max(0, morale - morale.suppression)` and `flinchAt = time`. `flinchAt` is read by the
  duck animation at `c3:24201-24203`. Twelve defs declare `suppression`; only Cavalry `0.01`
  (`c3:15595`) and Ape `0.02` (`c3:17291`) are nonzero.
- Production: `src/sim/projectile_hit.rs` has no near-miss pass; `Unit::morale` exists
  (`src/sim/unit.rs:40`) but there is no `flinch_at`, and `Morale` (`src/sim/morale_table.rs:10-32`)
  has no `suppression` field. Files: `projectile_hit.rs`, `unit.rs`, `morale_table.rs`, new
  `bullet_near_miss_tests.rs`.
- Live change: a shot that whizzes within `radius + 10` px without hitting lowers a Cavalry's or
  Ape's morale by 0.01 / 0.02 and stamps a flinch time; all other brushes take no drop. Direct
  hits, damage, push and penetration are unchanged.
- Tests: new module asserting the morale delta for Cavalry and Ape, zero for Soldier, no drop on
  a direct hit or a team/dead/`passed` body, and the clamp at zero. Fail-on-old can compile if
  it reads no new symbol and omits the flinch assertion; red on the two suppression cases.
- Cost: real but larger than rank 1, and it changes the golden trajectory in ordinary volleys.

### 3. Dragon/Giant deflect arm (real, needs new projectile state)

- Bundle: `c3:3500-3505` rolls `rng.next() < h` from the off-centre impact; `c3:3507-3537`
  reflects the shot, scales velocity and damage by 0.7, halves `pen`, sets `passed` and
  `wild = 1`, emits `Ricochet` and increments hits. Called at `c3:6368-6371` before the direct
  arm; `deflects: !0` is declared for Dragon (`c3:1448`) and Giant (`:21361`), and the wild mask
  at `c3:6300` makes a deflected shot hit either faction.
- Production: no `deflect` symbol exists anywhere in `src/`; `Projectile` (`src/sim/projectile.rs`)
  has `passed` but no `wild` or `deflects`. Adding the field ripples every explicit `Projectile`
  literal (about 19 files per the decomposition report's rank 2). Code-reachable, but
  infrastructure rather than a one-file slice.

## 3. Recommendation

Dispatch **rank 1 alone**. One writer owns `src/sim/projectile_hit.rs` (one `||` term in
`first_hit`), `src/sim/defs_flags.rs` (`aquatic_for`), `src/sim/defs_table.rs` (one re-export
name) and the new `src/sim/bullet_frozen_aquatic_tests.rs`. No second writer, no worktree, no
new `Unit` or `Projectile` state, no data or asset change. Line-cap estimate: `projectile_hit.rs`
192 -> ~193, `defs_flags.rs` 93 -> ~98, `defs_table.rs` under 200, tests about 120 lines. Proof
before any completion claim: a pinned red-then-green log with `first_hit` and both helper files
restored byte-identically for the red run, the full gate log unpiped by the coordinator, and a
determinism re-run (re-record `GOLDEN` only if it goes red, as #167 did). No capture: `first_hit`
is sim-visible. PARITY row 4 wording narrows; it closes no row and moves no count or bucket
(81/36/1/6, 23/10/4, Open none).

## 4. Blockers and facts for the coordinator

- Do not reuse `swims_for` for rank 1; it is the swim/wade flag, not the bundle's `aquatic`.
- Do not change `frozen_at`: it is shared with wading, water life, toss landing and the Boar heal.
- Ranks 2 and 3 each need their own brief. Rank 2 needs `flinch_at` state and a duck-channel
  decision; rank 3 needs the `wild` field and the `Projectile` literal sweep.
- Still deferred for the same reasons as prior reports: hat knock (`c3:6397`, no `hat` def flag),
  `onPunctured` (`c3:6373-6382`, Slime and Barrel callbacks with no reachable port state),
  grenade apex/host/water/ice bounce (`c3:3711-3798`), wall raycast and its jitter puff
  (`c3:6303`, `:6410-6420`), oil, away-from-fire blind guard, flock filters, pose channels, live
  meat ramp, barrel burn/hp, blast peels and flying hats, row 75, row 78.
- The brief's visual-defect lead is exhausted under this scope (§0 item 3). No capture or new
  art is available, so none of those items is a dispatchable correctness slice.
- No gate, test suite, build or capture was run in this lane. No completion claim about any
  implementation is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-12.md`.
Summary: after #166 and #167, both feasibility-11 ranks landed. Two new bullet-sweep mismatches
remain. Rank 1 is the missing frozen-aquatic skip (`c3:6323`): one `||` term in `first_hit`, a
Piranha-only name helper, and a fail-on-old test that compiles against `91e0f36`. Rank 2 is the
near-miss morale suppression (`c3:6335-6338`, `:11228-11235`) and needs a morale field plus
`flinch_at`. Rank 3 is the Dragon/Giant deflect arm and needs a `wild` projectile field.
