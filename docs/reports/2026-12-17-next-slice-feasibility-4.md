# 2026-12-17 — fourth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-4.md`. One tree, no worktree.
HEAD `1ab5385e89f141f5dbfb61e3eb9a7c6194e059aa` (PR #151, row 28 phase 1); `git status --short`
shows only the untracked brief. Bundle citations are lines in
`docs/research/assets/c3e6031.pretty.js` (`c3`). No source, test, PARITY, asset, brief or existing
report was edited; no build, gate, capture, commit or push was run.

## 0. Factual checks and corrections

1. Brief lines 3 and 7 check out: HEAD is PR #151, PR #150 is chain-arm jitter and PR #149 is the
   shot-puncture fuse, per `git log -1` and `docs/reports/2026-12-17-next-slice-feasibility-3.md`.
2. Brief line 26 checks out: `PARITY.md:9-18,194,247` gives 124 rows, 81 match / 36 differs /
   1 missing / 6 invented; 37 = 23 accepted divergence + 10 accepted by rule + 4 deliberate
   additions; **Open: none**. All candidates below are accepted deferred arms; no status or count
   may move, only row wording.
3. **The brief's `p.alight` lead is correct and now fully verified.** `c3:12708` does initialise
   `alight[v] = 0` in the generic `spawn`, but the Flamethrower's own spawn `et` overwrites it:
   `c3:1982` passes kind `m.a.Flame` and `c3:1986` sets `p.alight[p.count-1] = 1`. The port's
   `projectile_flame.rs:55-57,83-86` claims the opposite and zeroes a flame's damage after one
   body (`projectile_flame.rs:86`). Bundle `c3:3661` reads
   `I && (p.damage[e] = p.alight[e] ? 0.5 * p.damage[e] : 0)`: a flame halves, not zeroes. The
   push arm at `c3:3644-3655` is likewise gated on `p.alight[e]`, always true for flames, while
   the port gates on the target's own burning (`projectile_flame.rs:49,58`).
4. **Minor imprecision in the brief and the decomposition report:** arrows "consume" alight at
   `c3:28130` is a *draw/publish* arm (a Flame effect pushed for an alight arrow's drawn trail),
   not a damage consumer. There is no damage-side arrow alight law. A faithful arrow arm needs a
   render channel, which makes it infrastructure, not a sim slice.
5. **Decomposition report §4 overstates row 28 phase 2** (`c3:6523`) as a cheap gate on "the
   ice-field harm pass". The bundle's gate is inside a per-unit *footstep* loop
   (`c3:6517-6527`: `e.harm(c, l, u.radius[i], (u.mass[i]/5)*0.05*dt)` then the `iceGrip >= 0.5`
   skip). The port has no footstep harm pass: `IceField::harm` (`src/sim/terrain_ice_field.rs:76`)
   is called only by blasts, stomps, swings and landing (`explosion.rs:132`, `stomp.rs:99`,
   `giant_swing.rs:97`, `battle_tests_landing.rs:26`). Phase 2 needs a new pass first.
   Phases 3 (`c3:17086-17094` grip speed gate, `c3:23891` footstep/slip `g < 0.5`) likewise have
   no reachable port consumer. This matches `PARITY.md:190` ("no crack/speed/footstep grip
   consumer") and the decomposition's own hedge. Keep them deferred.
6. The third feasibility report's "No bounded slice remains" (`:92`) was true for the paths it
   surveyed at PR #150 but is now superseded: it never read `projectile_flame.rs`, where a
   one-line, state-free mismatch is live. It is a narrow-survey verdict, not a new error.

## 1. Assessment

The `p.alight` lead is the only remaining family with a verified, one-line correctness mismatch in
code the port already reaches. Flames are spawned only by the Flamethrower's `et`
(`src/sim/attack_fire.rs:113-136` builds the projectile; `attack_fire_flame.rs:27-30` rolls speed
and life), so every port flame corresponds to a bundle flame with `alight = 1`. The port's zeroing
therefore under-damages every flame after its first body: a flame cannot hurt a second target,
where the bundle can hurt a line with 0.5, 0.25, ... damage. `first_flammable_hit`
(`src/sim/projectile_hit.rs:52-94`) deliberately has no passed-body skip, so the port already has
the multi-hit path; only the post-hit multiplier is wrong. This is testable without new state, art
or a draw channel. Row 28 later phases and every other named accepted arm remain infrastructure
(no write path, no published channel, or a capture this brief forbids).

## 2. Ranked next three candidate slices

### 1. Flame damage halves after its first body (recommended)

- Bundle: `c3:1986` (`alight = 1` at flame spawn), `c3:3661` (`0.5 * damage` after a hit).
- Production: `src/sim/projectile_flame.rs:83-86`; change `w.projectiles[i].damage = 0.0;` to
  `w.projectiles[i].damage *= 0.5;` and replace the two misleading comments at `:55-57,83-85` with
  the verified `c3:1986`/`c3:3661` reading. No new field, no RNG change, no other file.
- Live change: a flame that has hit one flammable body keeps flying and can damage further bodies
  at half, then a quarter, of its original damage; a single-body flame is unchanged on its first
  hit.
- Tests: new `src/sim/projectile_flame_alight_tests.rs`, declared with
  `#[cfg(test)] #[path]` from `projectile_flame.rs` like the other modules. Drive production
  `projectile_flame::step` on the existing `World`/`mk_unit`/`index_of` fixtures used by
  `projectile_path_tests.rs:38-91`. Assert (a) after one hit `p.damage == original * 0.5`, (b) two
  flammable bodies in line both lose HP, the nearer taking the larger hit, (c) a non-flammable or
  wall case is untouched.
- Fail-on-old: compiles against unmodified `1ab5385` — `step`, `Projectile`, `World`, `mk_unit`,
  `index_of` all exist. Case (a) fails on old (damage is 0), case (b) fails (second body untouched).
  Save the test file plus the module hook, restore the one production file from `HEAD`, record red,
  restore, record green; then run `scripts/gate.sh` unpiped and re-measure `four_thousand_strokes`
  because more hits mean more sounds and knockback.

### 2. Flame alight push arm is always-on (follow-on, same file)

- Bundle: `c3:3644-3655`: for an alight projectile every hit applies `B.j(t,n,1.6*W.a,2.5)` and
  `B.p(...,0.35*p.damage[e],0)`; `c3:3656` is the non-alight branch.
- Production: `src/sim/projectile_flame.rs:49,58-70`. The port's `was_alight =
  w.units[j].burning > 0.0` gate is the wrong predicate; remove it so every flame hit applies the
  existing `explosion::knockback(w, j, dir, ALIGHT_PUSH * p.damage * blocked, 0.0)`. The exact
  semantics of the `B.j` helper were not resolved in this audit (`j` at `c3:102` is a peel fling;
  `Object(B.j)` at `:3645` is a different export), so leave the stun term 0.0 and record `B.j` as
  still deferred rather than inventing a mapping.
- Live change: a non-burning flammable body is now knocked back by a flame hit as the bundle does.
- Tests: extend the same test module with a case asserting a non-burning Ant's velocity changes
  after one flame hit. Fail-on-old compiles (same fixtures); red on old because no push occurs.
- Do not dispatch concurrently with rank 1: one writer owns `projectile_flame.rs`.

### 3. Full `Projectile.alight` field and arrow kindled arm (defer, infrastructure)

- Bundle: spawn reset `c3:12708`, flame set `c3:1986`, arrow set from `u.kindled[i]` `c3:22397`,
  alight set by `I` at `c3:11069`, draw-side flame trail `c3:28130`.
- Production: adding `pub alight: bool` to `src/sim/projectile.rs:28-72` ripples every explicit
  `Projectile { ... }` literal — 31 sites across roughly 19 files, including
  `attack_fire.rs:113`, `projectile_path_tests.rs:14` and all the test helpers. Arrows additionally
  need a unit `kindled` flag (the port folds it into `burning`, `water_life.rs:99-104`) and the
  render channel at `:28130`.
- Live change: faithful alight semantics for both paths, but this is a broad rewrite, not a bounded
  slice. Fail-on-old would not compile until every literal is updated; do not bundle it with ranks
  1-2.

## 3. Recommendation

Dispatch rank 1 alone. One writer owns `src/sim/projectile_flame.rs` and the new
`src/sim/projectile_flame_alight_tests.rs`; no second writer, no worktree, no new state or asset.
Line-cap estimate: production about 2 changed lines plus comment rewrite, test about 80-100 lines,
both far under the 200-line cap (`projectile_flame.rs` is 94 lines today). Proof before any completion
claim: red-then-green log for the new tests against unchanged HEAD production, an unpiped gate log
with its `test result:` lines, and a fresh `four_thousand_strokes` timing. No GUI capture: both the
damage multiplier and the multi-body hit are sim-visible. PARITY rows 4 and 58 get wording only;
counts stay 81/36/1/6 and buckets 23/10/4 with Open none.

## 4. Blockers and facts for the coordinator

- Every residual row is an accepted bucket. Rank 1 narrows row 4's `alight` arm; it does not close
  a row. Do not change any PARITY status or count.
- The rank-1 change relies on the verified invariant that every port flame comes from the
  Flamethrower spawn (`attack_fire.rs:113`) and therefore corresponds to `alight = 1`. If a future
  wave adds the real `alight` field, replace the unconditional `*= 0.5` with a read of that field;
  the test's oracle should then hold a named constant for the half factor, not a bare 0.5.
- Do not re-damage the same body through `passed`: `first_flammable_hit`
  (`projectile_hit.rs:55-56`) intentionally has no passed skip, so repeated hits on one body while
  it stays in reach are bundle-faithful. The test must not "fix" this with a skip.
- RNG is untouched by rank 1 (no new draw), but more hits emit hit sounds and knockback; verify
  seeded determinism and timing through the gate rather than assuming.
- Row 28 phases 2/3, blind face, barrel burn/hp/landing/ram, peels, flying hats, meat ramp, flock
  filters, oil, `face`/`heading` and pose channels all still lack a write path, a published channel
  or a permitted capture. Do not dispatch them under this brief.
- No gate, test suite, build or capture was run in this lane, per the brief. No completion claim
  about any implementation is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-4.md`.
Summary: one bounded slice remains. The port zeroes flame damage after the first body, but bundle
`c3:1986` makes every flame alight and `c3:3661` halves its damage instead; a one-line fix in
`src/sim/projectile_flame.rs` with a fail-on-old test that compiles against `1ab5385` is the
smallest next slice. The always-on alight push is a follow-on in the same file; the full `alight`
field and arrow kindled path are infrastructure. Row 28 phases 2/3 have no reachable port consumer.
