# 2026-12-17 — seventh residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-7.md`. One tree, no worktree.
HEAD `91f50df5903db806c8dcfd0979b9f73ef539e9f7` on branch `post-158`; `git status --short` showed
only the untracked brief before this report. Bundle citations are lines in
`docs/research/assets/c3e6031.pretty.js` (`c3`). No source, test, PARITY, asset, brief or existing
report was touched; no gate, build, capture, commit or push was run.

## 0. Factual checks and errors

1. Brief line 27 checks out. Over `PARITY.md`: 124 rows, match 81, differs 36, missing 1, invented 6;
   buckets accepted divergence 23 (22 plain + 1 `feature-complete`), accepted by rule 10 (9 plain +
   1 `feature-complete...`), deliberate addition 4, **Open: none**. 36 + 1 = 37 = 23 + 10 + 4. No
   status or count may move.
2. Brief line 3 checks out: `git log -7` gives #152 damage halving, #153 push gate, #154 kindle arm,
   #155 liveness/unscaled push, #156 reach pad, #157 kindle wander, #158 multi-hit. **All three
   slices ranked by feasibility-6 landed** (#156/#157/#158), so its "dispatch rank 1" recommendation
   is fully superseded. Its rank-3 ordering residual is only recorded, not fixed
   (`docs/reports/2026-12-17-flame-multi-hit.md:47-51`).
3. **Correction to feasibility-6 §4 (`:135-138`): the flame wall-raycast gap is not "a small helper
   plus a call".** The bundle's walls are a tile grid: `raycast` (`c3:1127-1154`) walks `isSolidTile`
   cells via `tile`/`invTile` and returns a fraction; `v <= 1` removes the projectile (`c3:3663`) and
   `w >= v` skips bodies behind the wall (`c3:3639`). The port models walls as painted stamp boxes
   (`src/sim/terrain.rs:139-146`, `src/sim/terrain_shape.rs:37-46`) and tests only the endpoint
   (`src/sim/projectile_step.rs:57,172-176`, `src/sim/projectile_flame.rs:64-67`). A segment-vs-box
   sampler would change the model, not transcribe the reference; faithful raycast needs a grid.
   Treat as infrastructure, not a bounded next slice.
4. `docs/reports/2026-12-16-deferred-arms-feasibility.md:329-338` calls flame `QUERY_PAD` "already
   implemented" and conflates grid-window and hit padding. Both were superseded by #156 and by
   feasibility-6 §0 item 2. Provenance only; do not re-open.
5. **Omission, not a count error:** PARITY rows 4 and 58 name the arrow's perch/decal/oil/blind arms
   but not two other `ft` landing arms the bundle reaches: the deep-water Splash sound/puff
   (`c3:3907-3910`) and the 50 % mine arm (`c3:3912`, module 615 `j` at `c3:20098-20103`). They are
   new findings below; landing either one needs PARITY wording only.
6. Brief line 11's remaining leads are accurate but mostly infrastructure: row 78 `bench_5000` is an
   ignored benchmark (`docs/reports/2026-12-17-large-slice-decomposition.md:31`), row 75 is accepted
   by rule, and the full `alight` field still ripples ~19 `Projectile { ... }` literals
   (feasibility-4 `:97-104`). No further factual error found in the brief.

## 1. Assessment

Bounded, code-reachable slices still exist, but none closes a row or moves a PARITY status/count.
The two cheapest live in the arrow's `ft` landing branch
(`src/sim/projectile_arrow.rs:94-103`), which the port already reaches whenever an arrow's life
expires with no unit (`at_point`, `:41`) and no Tree/Barrel (`prop_at`, `:81,108-112`) at the final
point. Both use state the port already carries: `World::depth_at`, the `w.dust` puff ring, `Sfx` and
`mine_state::{arm, nearest_unarmed, fuse}`. No new asset, field, draw channel or capture is needed.
A third, higher-risk slice remains in the flame `ct` water arm. Everything else in the brief's lead
list still lacks a write path, a published channel or a permitted capture.

## 2. Ranked next three candidate slices

### 1. Arrow landing over deep water: Splash sound and Splash puff (recommended)

- Bundle: `c3:3822-3834` (arrow ages to its final point); `c3:3906-3910`: when there is no body or
  prop, if `water.cells > 0 && depthAt(n,o) >= K.d` emit `X.d.Splash` at volume **0.6** and add one
  `puffs.add(n, o, -PI/2, 0.6, time, m.a.Splash)`; otherwise `ArrowHit` at **0.5**. The stuck-arrow
  and oil arms (`c3:3911-3913`) stay deferred.
- Production: `src/sim/projectile_arrow.rs:94-103` (the `else` branch). Gate on
  `w.depth_at(at) >= super::terrain_mask::DEEP_LEVEL`; emit `Sfx::Splash` at `0.6` through the same
  `w.sounds.emit_source` call, and record the puff with `super::water_fx::splash_puff(w, at,
  -PI/2, 0.6)`, which also splats the ripple (`src/sim/water_fx.rs:40-53`). Keep `ArrowHit` `0.5`
  and the size for dry ground byte-identical. No RNG draw and no ordering change.
- Live change: an arrow that lands in a deep pond splashes and ripples the water; dry and unit/prop
  landings are unchanged.
- Tests: new `src/sim/projectile_arrow_landing_tests.rs`, hooked from `projectile_arrow.rs` beside
  its existing modules. Water case: `World::new`, one Water terrain at `at`, `rebuild_water()`, an
  arrow with `life <= dt`, no units; assert the sound is `Splash`, one `DustKind::Splash` puff of
  size `0.6` at `at`, and a positive ripple peak (`battle_tests_splash.rs:29-53` pattern). Dry
  control: no water, assert `ArrowHit` and no new puff. Use local oracle constants `0.6`/`0.5`.
- Fail-on-old: compiles against `91f50df`. `depth_at`, `mk_terrain`, `rebuild_water`, `DustKind`,
  `Sfx::Splash`, `water_fx::splash_puff` and the `Projectile` literal are all present. Red on old
  because the branch always emits `ArrowHit` `0.5` and records no puff.

### 2. Arrow landing arms the nearest unarmed mine (50 % gate, 0.4 s fuse)

- Bundle: `c3:3912` calls `Object(U.a)(t, n, o)`; `U = n(615)` (`c3:3478`), module 615's `a` is `j`
  (`c3:20024-20025`), defined at `c3:20098-20103`: if a mine is within `c.b` and `rng.next() < A`,
  call `E(t,e,n,0,-1)`. `c.b = 9.45` (`c3:14370`, module 526), `A = 0.5` (`c3:20039`), `m = 0.4`
  (`c3:20037`); `E` arms the nearest unarmed mine and emits `MineArm` (`c3:20080-20086`).
- Production: the same `else` branch in `src/sim/projectile_arrow.rs`, after the sound/puff arm:
  `if w.rng.next_f32() < 0.5 { if let Some(p) = mine_state::nearest_unarmed(w, at, MINE_RADIUS) {
  mine_state::arm(w, p, MINE_ARM_FUSE); w.sounds.emit_at(Sfx::MineArm, 1.0, p.x, w.w); } }`.
  Use `MINE_RADIUS` **9.45**, not `MINE_ARM_PAD` 13.45 (that pad is body contact, `c3:14371`), and
  `MINE_ARM_FUSE` 0.4 (`src/sim/specials.rs:93`). One new named constant for the 0.5 chance.
- Live change: an arrow landing within 9.45 px of an unarmed mine arms it 50 % of the time with the
  bundle's 0.4 s fuse and one `MineArm` sound; an already-armed mine keeps its shorter timer.
- Tests: same new module; pin a seed whose first `next_f32()` is below 0.5 and one above; place a
  Mine terrain at the landing point; assert `mine_state::fuse == Some(0.4)` plus one `MineArm` in
  the first case and no fuse in the second. The arrow's miss branch consumes no RNG before this
  call, so the first draw is the mine roll.
- Fail-on-old: compiles against `91f50df` (`mine_state::{arm, nearest_unarmed, fuse}`, `MINE_RADIUS`,
  `MINE_ARM_FUSE`, `Sfx::MineArm` all exist); red on the armed-fuse assertion.
- **Same file as rank 1: strictly sequential under one writer, never concurrent.**

### 3. Flame `ct` deep-water life cut and Steam puff

- Bundle: `c3:3596-3603`. With `water.cells > 0`, `depthAt(r,c) >= K.d` and `slickAt(r,c) === 0`
  (no oil field here, so the third gate is inert), `p.life -= 4 * w.a`; then `rng.next() < 0.08`
  adds a Steam puff of size `0.5` at angle `-PI/2` and emits `Steam`.
- Production: `src/sim/projectile_flame.rs:51-70`, gated on `w.depth_at(from) >= DEEP_LEVEL`. Needs
  a direct `w.dust.add(..., DustKind::Steam)` plus `water_fx::splash` (`splash_puff` records Splash,
  not Steam) and two named constants. The bundle's `t.steam.add` channel has no port counterpart,
  so this is a partial slice, to be recorded as such.
- Live change: a flame traversing deep water expires 4·dt sooner per tick and occasionally steams.
- Tests: extend a flame test module with a pinned seed; assert the life delta and one Steam
  puff/sound. Fail-on-old compiles; red on both. Highest risk of the three: adds an RNG draw and
  changes flame lifetime, so sequence it after ranks 1-2 and re-check flame fixtures.

## 3. Recommendation

Dispatch rank 1 alone. One writer owns `src/sim/projectile_arrow.rs` and the new
`src/sim/projectile_arrow_landing_tests.rs`; no second writer, no worktree, no new state or asset.
Line-cap estimate: about 6 changed production lines and ~70 test lines; `projectile_arrow.rs` is 112
lines and stays under 200, the new module is well under the cap. Proof before any completion claim:
a pinned water/dry red-then-green log with HEAD production restored byte-identically, an unpiped
`scripts/gate.sh` log with its `test result:` lines, and PARITY row 4/58 wording only. No GUI
capture: sound, puff and ripple are sim-visible. Counts stay 81/36/1/6 and buckets 23/10/4, Open none.

## 4. Blockers and facts for the coordinator

- Every residual row is an accepted bucket. These slices narrow row 4/58 wording; none closes a row
  or moves a status. Do not change any PARITY count.
- Ranks 1 and 2 touch one file and one branch. Land 1, then send a follow-on to the same session;
  never put two writers there. Rank 3 is a separate file and a separate lane.
- Do not "fix" rank 2 with `MINE_ARM_PAD` 13.45; the arrow arm's pad is `MINE_RADIUS` 9.45
  (`c3:14370`, `c3:20098-20102`). Do not add an oil or stuck-arrow arm to rank 1.
- Do not dispatch the wall raycast as a small slice: the bundle's wall grid (`c3:1127-1154`) has no
  port counterpart, only stamp boxes. Perch redirect, stuck-arrow decal, oil, blind marker,
  away-fire, full `alight`, pose channels, live meat ramp, flock filters, Barrel burn/hp/landing
  fuses, peels, flying hats, row 75 and row 78 still lack a write path, a published channel or a
  permitted capture, or are accepted/test-only.
- No gate, test suite, build or capture was run in this lane, per the brief. No completion claim
  about any implementation is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-7.md`.
Summary: a bounded slice remains. Feasibility-6's three ranked slices all landed (#156-#158); the
next smallest is the arrow's deep-water landing Splash sound and puff in
`src/sim/projectile_arrow.rs:94-103`, with a fail-on-old test that compiles against `91f50df`. The
arrow's 50 % mine arm is a sequential follow-on in the same file; the flame deep-water steam arm is
third. The wall raycast needs a wall grid and is infrastructure, not a bounded slice.
