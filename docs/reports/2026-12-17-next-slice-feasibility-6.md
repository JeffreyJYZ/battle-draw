# 2026-12-17 — sixth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-6.md`. One tree, no worktree.
HEAD `676f227` on `main`; `git status --short` showed only the untracked brief before this report.
Bundle citations are lines in `docs/research/assets/c3e6031.pretty.js` (`c3`). No source, test,
PARITY, asset, brief, existing report or capture was touched; no gate, build, commit or push was run.

## 0. Factual checks and errors

1. Brief lines 3 and 7 check out. `git log -12` gives #148-#151 in order, then #152 damage halving,
   #153 push predicate, #154 kindle arm, #155 liveness guard plus unscaled push. Brief line 27 checks
   out: `PARITY.md:11-18,188,194` gives 124 rows, 81 match / 36 differs / 1 missing / 6 invented,
   buckets 23 accepted divergence / 10 accepted by rule / 4 deliberate additions, **Open: none**.
   36 + 1 = 37 = 23 + 10 + 4. No status or count may move.
2. Brief line 11 is correct: the decomposition report names the padding only as a brief omission
   (`docs/reports/2026-12-17-large-slice-decomposition.md:29-30`) and `PARITY.md:188` names it without
   a bundle line. **New factual imprecision found:** PARITY row 4 and `flame-push-exact.md:103-105`
   call it "flame query/cell-query padding". In `c3:3612-3613`, `T = w.h + j + 5` bounds only the
   grid-cell scan (`c3:3619-3626`); the hit test is `M = radius + j` (`c3:3642-3643`), with no `+5`.
   The port adds `QUERY_PAD` to the hit reach (`projectile_flame.rs:25,69-70`, `projectile_hit.rs:80`),
   a real 5 px over-reach. Report it as a correctness gap, not a query detail.
3. Prior-report errors already on record are not re-raised here: feasibility-5's flammability list
   (Rat/Ape/Zombie/Snake/Soldier/Giant) is not live (`flame-push-exact.md:130-135`), row 58 has no
   flame content (`flame-alight-half-damage.md:23-27`, `flame-alight-kindle.md:14-18`), and no shipped
   def is both flammable and shielded (`flame-push-exact.md:117-129`).
4. Brief line 13's "31-literal, ~19-file rewrite" agrees with feasibility-4 `:97-100`. `Projectile`
   (`src/sim/projectile.rs:28-72`) derives `Default`, but every construction site is an explicit
   `Projectile { ... }` literal (`attack_fire.rs:113`, `projectile_step_tests.rs:14`,
   `projectile_flame_push_tests.rs:27`), so adding `alight: bool` breaks all of them: no smaller
   phase has a real consumer. The flame consumer is already unconditional (`projectile_flame.rs:75-93`)
   and the arrow's is draw-side (`c3:28130`), so no sim phase is reachable. Defer.

## 1. Assessment

**Flame cell-query padding is a bounded mismatch.** `QUERY_PAD = 5.0` (`projectile_flame.rs:25`)
is added to the age-scaled reach at `:69-70` and consumed as `u.radius + extra`
(`projectile_hit.rs:80`). The bundle's hit radius is `radius + j` with no `+5` (`c3:3642-3643`), so
a flammable body whose gap lies in `(radius + j, radius + j + 5]` ignites here but not in the
reference. Code-reachable: every flame comes from the Flamethrower spawn (`attack_fire.rs:113-136`)
and Ant, SoldierAnt and AntHill are the only flammable defs (`defs_table.rs:39-45`).

**Deferred `alight` field has no smaller phase** (section 0, item 4). Arrow kindled arms need a unit
`kindled` flag and a drawn flame trail; both are infrastructure.

**Other row 4 pieces stay infrastructure.** Perch redirect needs a unit-valued perch: the port's
`stance.perch` is a terrain index, so `projectile_arrow.rs:42-46` consumes the 0.6 RNG roll and
discards it; the bundle redirects to `u.perch[l] - 1` with `isCurrent` (`c3:3857-3860`). Stuck-arrow
decal (`c3:3911`) needs a new effect kind plus a draw channel; oil ignition (`c3:3913`) needs an oil
field (row 28); the blind marker needs geometry plus `more.x` publish and a 1x capture
(`c3:6676`, `:15401`, `:26329`); away-from-fire needs the `this.fire` cell grid (`c3:16992`). None
has a production write path a bounded slice can reach.

**A second real gap is live in the shared kindle helper.** `I` sets `wander = heading` on first
ignition for non-prop bodies (`c3:11069-11080`, inside `u.burn[e] <= 0`). `fire::kindle`
(`src/sim/fire.rs:124-137`) counts the ignition and emits sound but never writes `wander`. The port
has the exact consumer and the exact prop gate: `flee_goal` mixes `wander` for a burning body
(`step_move.rs:252-277`) and `UnitKind::is_prop()` exists (`unit_kind.rs:27-32`). Spawn seeds
`wander = facing` (`spawn_unit.rs:45`), so the gap is observable only when a body turns after spawn
and is then first ignited. No new RNG draw, state or asset is needed.

## 2. Ranked next three candidate slices
### 1. Remove the 5 px grid-window pad from the flame hit reach (recommended)

- Bundle: `c3:3612-3613` (`j`, `T = w.h + j + 5` used only at `:3619-3626`), `c3:3642-3643`
  (`M = radius + j`, hit test without `+5`).
- Production: `src/sim/projectile_flame.rs:25` (delete `QUERY_PAD`) and `:69-70` (use
  `let extra = age * p.scale;`). `src/sim/projectile_hit.rs:80` stays byte-identical. One file, two
  lines. Kindling, push, halving, sound and RNG draw order are untouched.
- Live change: a flame no longer lights a flammable body in the 5 px band just outside
  `radius + age * scale`; all landed alight behaviour and every first-hit-inside-reach case stay as
  they are.
- Tests: new `src/sim/projectile_flame_reach_tests.rs` hooked from `projectile_flame.rs` beside the
  three existing modules. Drive production `step` on an Ant with the body's gap set to
  `radius + j - 2` (hit) and `radius + j + 2` (miss), with a named local oracle for the bundle's
  `+5` window; no hand-set reach, no production bypass, no relaxed existing assertion.
- Fail-on-old: compiles against `676f227` (`step`, `Projectile`, `mk_unit`, `index_of`, `Rng` all present).
  The miss case is red on old (`+5` makes it hit); the hit case stays green. Keep the test file and
  hook, temporarily restore only the two production lines, record red, restore byte-identically, record
  green, then run `scripts/gate.sh` unpiped.

### 2. Reset `wander` to `facing` on a body's first ignition

- Bundle: `c3:11069-11080`, specifically `o.prop || (u.wander[e] = u.heading[e])` inside the
  `u.burn[e] <= 0` first-ignite branch.
- Production: `src/sim/fire.rs:124-131`, inside `kindle`'s `if was <= 0.0` branch, guarded by
  `!w.units[i].kind.is_prop()` (`unit_kind.rs:27-32`). Consumer is `step_move.rs:252-277`.
- Live change: a body that turns after spawn and is then first ignited flees/staggers along its
  current heading rather than its spawn heading; the hill is unchanged because it is a prop. No new
  draw: the jitter draw at `fire.rs:123` stays in place and in order.
- Tests: new `src/sim/fire_kindle_wander_tests.rs` or extension of `fire_tests.rs`: mutate `facing`
  after `mk_unit`, call production `kindle`, assert `wander == facing` and the timer is unchanged;
  a hill case asserts `wander` is untouched; optionally drive one `flee_goal` and compare the burn
  mix direction.
- Fail-on-old: compiles; red because old leaves `wander` at the spawn value. The test must mutate
  `facing` before `kindle`, otherwise spawn equality makes it pass on old.

### 3. Apply every in-reach flame hit in one tick before halving once

- Bundle: the nested cell scan at `c3:3618-3659` calls `B.h`/`B.j`/`B.p` for **each** body inside
  `radius + j`, sets `I = !0`, and halves damage once afterwards at `c3:3661`.
- Production: `src/sim/projectile_flame.rs:71-110` uses `if let Some(...)` from
  `first_flammable_hit` (`projectile_hit.rs:57-94`), so only the nearest body is hit per tick and
  damage halves after that one body. A new collector in `projectile_hit.rs` and a loop in
  `projectile_flame.rs` are needed; all damage must be applied at the pre-halving value, then the
  factor applied once.
- Live change: a flame crossing a line of flammable bodies in one tick hurts all of them at full
  damage instead of only the nearest; later ticks still use half, quarter, ... damage.
- Tests: extend `alight_tests.rs` with two Ants inside one swept segment and assert both HP deltas
  equal the original damage in a single `step`, plus a pinned RNG count (one kindle draw per body).
- Fail-on-old: compiles; red because the far body is untouched. This changes per-tick RNG and sound
  counts, so it is the highest-risk of the three and must be sequenced after ranks 1 and 2.

## 3. Recommendation

Dispatch rank 1 alone. One writer owns `src/sim/projectile_flame.rs` and a new
`src/sim/projectile_flame_reach_tests.rs`; no second writer, no worktree, no new state or asset.
Line-cap estimate: 2 changed production lines (one constant removed) and about 45 test lines.
`projectile_flame.rs` is 129 lines and stays under 200; a new test module avoids pushing the 158-line
`alight_tests.rs` toward the cap. Proof before any completion claim: pinned-gap red-then-green log
with production restored byte-identically, an unpiped `scripts/gate.sh` log with its `test result:`
lines, and PARITY row 4 wording only. No GUI capture: reach is sim-visible. Counts stay 81/36/1/6
and buckets 23/10/4 with Open none. Rank 2 is a separate lane; rank 3 is a third lane after both.

## 4. Blockers and facts for the coordinator

- All 37 residual rows are accepted buckets. These slices narrow row 4; none closes a row or moves
  a status. Do not change any PARITY count.
- The rank-1 oracle is the bundle's separation of grid window `T` (`c3:3613`) from hit radius `M`
  (`c3:3642`); do not "fix" it by keeping `QUERY_PAD` and changing `first_flammable_hit` instead,
  since that helper's `extra` is shared with other callers' semantics conceptually even though the
  flame path is the only caller passing a nonzero pad today.
- Rank 2 changes AI wander for every kindle caller, not only flames. Queue it behind the flame
  lanes and keep the prop gate; do not hardcode a def name.
- Rank 3 changes RNG consumption and sound counts per tick. Do not bundle it with ranks 1-2.
- Flame wall stopping uses the endpoint only (`projectile_flame.rs:64-67`, `wall_at` at
  `projectile_step.rs:172-176`), while the bundle raycasts the whole segment (`c3:3579`, `:3639`).
  There is no segment sampler in `src/sim/terrain.rs` (`contains` at `:52-53`), so this is a small
  helper plus a call, not a one-line slice; evaluate it after the three ranked candidates.
- Perch, decal, oil, blind marker, blind guard, full `alight`, barrel trigger set, peels, flying
  hats, face/heading, flock filters and pose channels still lack a write path, a published channel
  or a permitted capture. Do not dispatch them under this brief.
- No gate, test suite, build or capture was run in this lane, per the brief. No completion claim
  about any implementation is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-6.md`.
Summary: a bounded slice remains. The `+5` labelled "cell-query padding" is a grid-window term in
the bundle but a real 5 px hit over-reach in the port; remove it in `src/sim/projectile_flame.rs`
with a pinned-gap fail-on-old test against `676f227`. The kindle `wander = heading` gap is the second
bounded slice, and multi-body-per-tick flame hits the third. The full `alight` field has no smaller
phase; the rest of row 4 is infrastructure.
