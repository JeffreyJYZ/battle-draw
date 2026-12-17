# 2026-12-17 — eighth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-8.md`. One tree, no worktree.
HEAD `0f58b24b1ef0f22441746b7018926cf8991edb08` (PR #161); `git status --short` showed only the
untracked brief before this report. Bundle citations are lines in
`docs/research/assets/c3e6031.pretty.js` (`c3`). No source, test, PARITY, asset, brief or existing
report was touched; no gate, build, capture, commit or push was run.

## 0. Factual checks and errors

1. Brief lines 3 and 27 check out. `git log -12` gives #149 shot-puncture, #150 chain jitter, #151
   iceGrip, #152-#158 flame, #159 arrow Splash, #160 arrow mine arm, #161 flame water steam.
   `PARITY.md:11-18` gives 124 rows, 81 match / 36 differs / 1 missing / 6 invented; buckets
   accepted divergence 23, accepted by rule 10, deliberate additions 4, **Open: none**. 37 = 23 +
   10 + 4. No status or count may move.
2. Brief line 7 is accurate but its consequence is new: all three slices ranked by feasibility-7
   landed (#159, #160, #161), so its "dispatch rank 1" recommendation is fully superseded, just as
   feasibility-6's rank list was superseded by #156-#158. Read feasibility-7 as provenance only.
3. **New finding, absent from every prior report:** the flame `ct` path has a live ice arm the port
   never calls. `c3:3587-3595` runs `t.ice.cells > 0 && t.ice.harm(r, c, age*scale, 0.9*scale*dt)`
   and, when that returns true, rolls `rng.next() < 3*dt` for one size-`0.8` Steam puff at `-PI/2`.
   The port's `projectile_flame::step` (`src/sim/projectile_flame.rs:61-157`) has no `ice.harm` call;
   `IceField::harm` is reached only from blasts, stomps and swings (`explosion.rs:132`, `stomp.rs:99`,
   `giant_swing.rs:97`). This is not row 28 phase 2: feasibility-4 `:29-37` correctly separates the
   footstep harm gate (`c3:6517-6527`) from this direct projectile call. No prior factual error here.
4. **Visual interaction to flag:** `src/battle/effects/terrain.rs:52-56` already approximates the
   same `c3:3595` Steam as a periodic render-side puff for any unit over ice (`spawn.rs:10`, every 12
   ticks). Adding the sim-side dust puff makes both pools spawn for a flame under a unit on ice. The
   sim dust is the faithful trigger; reconciling the render helper is a separate, capture-gated wave.
5. Brief line 11 leads checked: flame ordering is real (`projectile_hit.rs:96-99` sorts by distance
   then index against the bundle's grid-cell scan at `c3:3618-3634`), but the port's grid tile
   (`world.rs:34-35`) is not proven equal to the bundle's, so it is not a clean oracle. Flock filters
   are named but need new def flags plus an indoors query (`flock.rs:92-97`, `c3:16843-16862`).
   Barrel burn/hp/landing, row 44 ramp, row 36 pose channels, row 75, row 78 and the wall raycast
   stay infrastructure or accepted, as recorded in feasibility-3 `:35-43` and feasibility-7 `:128-132`.
6. No other factual error was found in the brief or the prior feasibility/decomposition reports.

## 1. Assessment

One bounded, code-reachable mismatch remains and was found this pass: the flame's ice-harm and ice
Steam arm. It needs no new field, asset, draw channel or capture: `World::ice`, `IceField::harm`,
`DustKind::Steam`, `w.dust` and `w.rng` are all present at `0f58b24`. Two weaker candidates follow
(arrow `submerged` predicate; flame hit ordering), both real but each needing a constant or a grid
oracle pinned first. Everything else in the brief's lead list lacks a write path, a published channel
or a capture this brief forbids.

## 2. Ranked next three candidate slices

### 1. Flame over live ice cracks the ice sheet and steams (recommended)

- Bundle: `c3:3587-3595`; `harm` signature `harm(x, y, reach, damage, minFactor = 1)` at
  `c3:1348-1376`; `P.d` clamp 0..1 at `c3:3591`. `age` is read **before** the `4*dt` deep-water cut
  at `c3:3599`.
- Production: `src/sim/projectile_flame.rs::step`. Move the existing `age` local (`:100`) above the
  deep-water arm (`:74`), keep its expression byte-identical, then add, before `:81`:
  `let reach = age * p.scale; let damage = 0.9 * p.scale * dt;` and
  `if w.ice.harm(from, reach, damage, 1.0) && w.rng.next_f32() < 3.0 * dt { w.dust.add(from.x,
  from.y, -std::f32::consts::FRAC_PI_2, 0.8, DustKind::Steam); }`. Pass `min_factor = 1.0` for the
  bundle's omitted fifth arg (`c3:1350`). Three named constants, e.g. `ICE_HARM_DAMAGE_FACTOR 0.9`,
  `ICE_HARM_STEAM_CHANCE_PER_S 3.0`, `ICE_HARM_STEAM_SIZE 0.8`. The roll must precede the deep-water
  roll (`c3:3600`) to keep RNG order. No other file.
- Live change: a flame over live ice lowers per-cell ice hp (cracks and breaks) and occasionally
  raises a size-`0.8` Steam puff; dry/no-ice ticks and all landed hit, push and halving behaviour
  are unchanged.
- Tests: new `src/sim/projectile_flame_ice_tests.rs`, hooked beside the seven existing modules
  (`projectile_flame.rs:159-181`), using the `projectile_flame_steam_tests.rs:41-71` fixture. Ice
  case: Water + Ice terrain, `rebuild_water()`, one `Projectile` with `scale 1.0`, one tick, assert
  `w.ice.hp_at(from)` fell and a `DustKind::Steam` of size `0.8` is written on a pinned seed whose
  first draw is below `3*dt`; pinned dry/no-ice controls assert unchanged hp and no puff; a second
  seed asserts the roll gate. Drive production `step`, never hand-set hp or dust.
- Fail-on-old: compiles against `0f58b24` (`w.ice`, `IceField::harm`, `w.dust`, `DustKind::Steam`,
  `Rng`, `Projectile` all present). Red on ice hp and puff; dry controls stay green.

### 2. Arrow end-point skip should use `submerged`, not `wet`

- Bundle: `c3:3851` skips a body with `t.water.submerged(u, e, O.c[u.type[e]])`; definition at
  `c3:12258-12262` (`deepCells > 0 && !t.deepWalker` false, `z <= 0`, `depthAt >= radius * v`).
  `deepWalker` declarations at `c3:1440`, `:5145`, `:15222`, `:21354`, `:5775` (false).
- Production: `src/sim/projectile_hit.rs::at_point` (`:105-117`) uses `damage::wet`
  (`damage_wet.rs:13-24`, `WET_DEPTH 0.05`), which skips any shallow-wet body. The port has
  `w.water.deep_cells()` (`terrain_mask_field_query.rs:21`) and `deep_water` (`:54`), but no
  `deepWalker` field and the radius-scale `v` was not resolved in this read (it is not one of the
  water module constants at `c3:11952-11956`).
- Live change: an arrow landing near a body in shallow water would hit where it now passes through;
  a deep-walking body in deep water stays skipped.
- Tests: new `at_point` module; a shallow-water body currently skipped is the fail-on-old case,
  plus a deep-water fallen/control body.
- Fail-on-old: compiles only if the test avoids reading a new def field (drive production
  `at_point` on existing data); **do not dispatch until `v` and the `deepWalker` list are pinned**.
  Larger than rank 1: touches `defs.rs`, `unit-stats.json`, a flags helper and `projectile_hit.rs`.

### 3. Flame hit order should follow the bundle's grid-cell scan

- Bundle: `c3:3618-3634` walks grid cells row-major over `T = w.h + j + 5`, then `cellStart`/`items`
  insertion order; `c3:3645` draws one kindle roll per body, so order changes ignition under a seed.
- Production: `src/sim/projectile_hit.rs::flammable_hits` (`:61-100`) iterates `w.units` and sorts by
  path fraction then index. The port has `w.grid`/`grid_cell` (`world.rs:34-35`) but no proof their
  tile matches the bundle's query tile; reproducing `cellStart` order needs a grid-build seam.
- Live change: with multiple bodies in one sweep, which bodies ignite changes under a fixed seed;
  damage totals and halving do not.
- Tests: two bodies whose cell order differs from distance order, pinned kindle draws.
- Fail-on-old: compiles; red on the ignition fixture. High risk, separate lane, after ranks 1-2.

## 3. Recommendation

Dispatch rank 1 alone. One writer owns `src/sim/projectile_flame.rs` and a new
`src/sim/projectile_flame_ice_tests.rs`; no second writer, no worktree, no new state or asset. Line-cap
estimate: about 8 changed production lines plus three constants and one new ~70-line test module;
`projectile_flame.rs` is 181 lines and stays under 200. Proof before any completion claim: pinned
ice/dry red-then-green log with HEAD production restored byte-identically, an unpiped
`scripts/gate.sh` log with its `test result:` lines, and PARITY row 4 wording only. No capture needed
for ice hp or dust; the render-side ice steam helper (§0 item 4) is a separate reconciliation.
Counts stay 81/36/1/6 and buckets 23/10/4, Open none. Ranks 2 and 3 are separate lanes.

## 4. Blockers and facts for the coordinator

- Every residual row is an accepted bucket. Rank 1 narrows row 4; it closes no row and moves no
  PARITY status or count.
- Do not compute `age` after the `c3:3599` life cut, and do not pass a reach of `0.9 * scale * dt`;
  the bundle's third `harm` arg is reach `age*scale` and its fourth is damage `0.9*scale*dt`
  (`c3:3588-3592`). Do not emit a Steam sound here: `c3:3595` only adds a puff.
- The `min_factor = 1.0` argument is load-bearing; the port's `harm` has no default (`terrain_ice_field.rs:76`).
- Do not dispatch rank 2 before pinning `submerged`'s radius scale and the full `deepWalker` set.
- Perch redirect, stuck-arrow decal, oil, cosmetic blind marker, away-fire, full `alight`, row 28
  phases 2/3, flock filters, pose channels, live meat ramp, barrel burn/hp/landing/ram, peels,
  flying hats, row 75 and row 78 still lack a write path, a published channel or a permitted
  capture, or are accepted/test-only. The wall raycast still needs a wall grid (feasibility-7 §0.3).
- No gate, test suite, build or capture was run in this lane, per the brief. No completion claim
  about any implementation is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-8.md`.
Summary: one bounded new slice remains. The flame's `ct` ice-harm and size-`0.8` Steam arm
(`c3:3587-3595`) is absent from `src/sim/projectile_flame.rs` and is reachable with existing state;
a pinned ice/dry fail-on-old test compiles against `0f58b24`. Feasibility-7's three ranked slices all
landed (#159-#161). The arrow `submerged` predicate and flame grid-cell hit order are weaker
follow-ons. One render-side periodic ice steam helper must be reconciled in a later capture-gated wave.
