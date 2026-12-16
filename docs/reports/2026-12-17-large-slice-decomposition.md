# 2026-12-17 — large residual slice decomposition

Implementation of `docs/briefs/2026-12-17-large-slice-decomposition.md`. One tree, no worktree.
HEAD is `8a0d1cd` on branch `post-150`; `git status --short` shows only the untracked briefs and
the two 2026-12-17 feasibility files. Bundle citations are lines in
`docs/research/assets/c3e6031.pretty.js` (`c3`). No source, test, PARITY, existing report or
reviewed asset was edited; no build, gate, capture, commit or push was run.

## 0. Factual checks and corrections

1. Brief line 3 and the third feasibility report check out: `8a0d1cd` is PR #150, and that
   report's verdict is "No bounded slice remains." `PARITY.md:9-18` and `:194` confirm 124 rows,
   81 match / 36 differs / 1 missing / 6 invented, buckets 23 accepted divergence / 10 accepted
   by rule / 4 deliberate additions, **Open: none**. Its file counts are also right: `blasts.rs`
   185, `barrel_state.rs` 127, `barrel_fuse_tests.rs` 192, `barrel_chain_jitter_tests.rs` 180.
2. The "no bounded slice" verdict is too strong. It surveyed only the barrel fuses and the blind
   face. Row 28's **per-def `iceGrip`** was never decomposed. Five defs declare exact bundle
   values, the port already has the grip seam and a live ice field, and a test can drive
   `motion::apply` without new art, a new pool or a capture. It is the cheapest remaining slice.
3. Real error in production, and hence in brief line 7's "alight" family: `projectile_flame.rs:55-57,83-86`
   claims `c3:12708` leaves `p.alight` at 0 at spawn and therefore zeroes a flame's damage after
   its first body. False. `c3:1966-1987` is the Flamethrower's flame spawn `et`, and `:1986` sets
   `p.alight[p.count-1] = 1` with kind `m.a.Flame` at `:1982`. `c3:3644-3655` then pushes an
   alight body, and `c3:3661` halves damage after the first hit:
   `p.damage[e] = p.alight[e] ? 0.5*p.damage[e] : 0`. Arrows also become alight from a kindled
   archer (`c3:22397`) and consume it at `:28130`. So the port under-damages a flame after its
   first body and drops the kindled-arrow arms. "alight" is not merely deferred; it is
   mis-modelled. This belongs in PARITY rows 4 and 58 as a wording fix, not a new invented state.
4. Brief line 7 omits row 4's other named deferred arm, the flame cell-query padding
   (`PARITY.md:188`). It also calls row 78 a "bench"; that is accurate only in the test sense:
   `bench_5000` is `#[ignore]` and prints elapsed time with no assertion (`PARITY.md:101`).
5. The third report's blind-face citations check out (`c3:15401` flag 8, `:6676` snapshot,
   `:26329` live, `:27708-27718` publish, `:3887-3894` eye shot). One nuance worth recording:
   `v_more.x` is multiplexed, since the same channel carries the Sniper's perch height
   (`PARITY.md:76`). A blind-face lane must not treat `more.x` as a Giant-only channel.
6. `docs/reports/2026-12-16-motion-mode-fixes.md:42-45` is accurate for its own commit: at
   `8a0d1cd` `UnitDef` still has no `iceGrip` (`src/sim/defs.rs:28-127`) and `grip_for` still
   hard-codes `S = 0.2` / `M = 0.35` (`src/sim/motion.rs:31-34,175-184`). No other factual error
   was found in the brief or the three feasibility reports.

## 1. Cost ranking of the remaining families

| Rank | Family (rows) | Production files touched | State / infrastructure added | Test plan | Risk |
|---|---|---|---|---|---|
| 1 | Per-def `iceGrip` (28) | `defs.rs`, `unit-stats.json`, `motion.rs`, new `motion_grip.rs` | one optional def field; pure grip helper | `motion::apply` on a live ice sheet, five declared defs; fail-on-old compiles | low |
| 2 | Flame/arrow `alight` (4, 58) | `projectile.rs`, flame spawn, `projectile_flame.rs`, `projectile_arrow.rs` | one `Projectile` field; ripples into 19 files with `Projectile {` literals | real projectile-step damage and push tests | medium: RNG and hit order |
| 3 | Crouch/gallop and Ape elbow pose channels (36) | `snapshot_motion.rs`, `snapshot_rebuild.rs`, `battle/field.rs`, `visuals/legs.rs`, `visuals/walk.rs` | two `SnapMotion` fields | headless draw-op assertions; no capture allowed here | medium: no pixel proof |
| 4 | Flock filters (11) | `flock.rs`, `flock_def.rs`, unit data | three per-def flags plus terrain-type queries | neighbour fixtures per filter | medium-high: bundle filters named but not transcribed |
| 5 | Live meat ramp (44) | `colony_carry.rs`, `corpse.rs`, effects publish | held-corpse bite timer | sim-driven H-ramp test | medium-high: changes colony timing |
| 6 | Separate `face`/`heading` (28) | `unit.rs`, `step_move.rs`, most brains, renderer | second angle field on every brain write | per-brain heading tests | high |
| 7 | Oil field (4, 28, 58) | `world.rs`, `fire.rs`, `terrain_hazards.rs`, `motion.rs` | new field plus hazard and grip consumers | ignitions and grip over oil | high |
| 8 | Away-from-fire blind guard (4) | `step_move.rs` plus a fire grid | bundle's `this.fire` cell grid (`c3:16304-16319`) | grid-driven seek test | high: no fire grid in port |
| 9 | Barrel burn / hp / landing / ram / self-speed (58) | `terrain.rs`, `fire.rs`, `toss.rs`, `barrel_state.rs` | terrain burn, hp and z/vz write paths | no reachable HEAD path today | high |
| 10 | Blast-flung peels and flying-hat pool (58) | `terrain_peel.rs`, effects pool and draw | peel velocity/spin and a second effect pool | pool publish and draw tests | high |
| 11 | Perch redirect, stuck-arrow decal (4) | `projectile_arrow.rs`, effects pool | unit-valued perch and a decal pool | arrow hit tests | high |
| 12 | Giant blind face (4) | snapshot pair, `field.rs`, `motion.rs`, `giant_eye.rs`, `tools/geom/eyes.ts`, regenerated geometry JSON | new geometry op set and render channel | needs geometry hash plus a 1x capture | highest; not verifiable under this brief |
| 13 | Cursor opacity fade (75) | `editor/cursor.rs`, editor view | per-frame alpha state | none that satisfies the bundle law | do not reopen: accepted by rule |
| 14 | `bench_5000` (78) | test only | none | ignored benchmark, no bundle claim | test-only gap, not a player slice |

## 2. Recommended family

Rank 1, **per-def `iceGrip` from row 28**, landed as phase 1 of a three-phase row-28 sequence.
It is the only remaining family with exact transcribed literals, an existing pure seam, no
new effect pool or geometry, and a fail-on-old test that compiles against unmodified HEAD.
It narrows row 28's accepted divergence without moving any PARITY status or count: oil and
`face`/`heading` stay deferred. All other candidates need state the port does not carry, a
draw channel it does not publish, or a capture this brief forbids.

## 3. Concrete phase 1 design: per-def `iceGrip`

**Bundle citations.** Declarations: Dragon `iceGrip: 1` (`c3:1446`), Cavalry `0.05`
(`:15614`), Ape `1` (`:17248`), Giant `1` (`:21359`), Cheetah `0.6` (`:23146`). Constants
`S = 0.2`, `M = 0.35` (`:16688-16689`). The grip law at `:17005-17010`: with `g = iceGrip ?? S`,
`de = he * g` and `he *= max(g, M)`, so `(accelGrip, decelGrip) = (max(g, M), g)`. Other
consumers, reserved for later phases: crack suppression at `g >= 0.5` (`:6523`), speed threshold
(`:17086-17094`), footstep/slip threshold at `g < 0.5` (`:23891`).

**Production changes and state ownership.**

- `src/sim/defs.rs` (190 lines): add `#[serde(default)] pub ice_grip: Option<f32>` to
  `UnitDef`. The struct already uses `rename_all = "camelCase"`, so `iceGrip` maps directly.
- `assets/data/unit-stats.json`: add the five declared keys to the Dragon, Cavalry, Ape, Giant
  and Cheetah rows only. Absent means the bundle's `S = 0.2` default. No value is invented.
- `src/sim/motion.rs` (200 lines, already at the cap): move `grip_for` (`:175-184`) and the two
  grip constants (`:31-34`) into a new `src/sim/motion_grip.rs` declared from `motion.rs` with
  `#[path]`, as its test modules already are. `motion.rs` keeps one `pub use` and the call at
  `:190`, dropping below 200 lines. No `mod.rs` change.
- `src/sim/motion_grip.rs` (new, about 35 lines): `grip_for(w, i)` keeps the existing live-ice,
  non-prop, non-aquatic gates and returns `(max(g, ICE_GRIP_FLOOR), g)` with
  `g = d.ice_grip.unwrap_or(ICE_GRIP_DEFAULT)`. A pure `ice_grip_factors(g)` helper makes the
  law testable without a `World`.

No new `Unit`, `World` or renderer state. `ICE_FRICTION` in `terrain_hazards.rs:171-172`,
applied by `battle.rs:129`, is a separate pass and stays untouched.

**Behaviour change.** On live ice: Dragon, Ape and Giant keep full 1/1 grip; Cheetah uses
0.6/0.6; Cavalry uses 0.35/0.05; every undeclared body keeps today's 0.35/0.2. Off ice, props
and the Piranha are unchanged. This is player-visible locomotion, so row 28 keeps `differs`.

**Deterministic tests.** New `src/sim/motion_ice_grip_tests.rs`, about 100 lines:

- `World::new(1280, 720, 17)`, water and ice terrain at one centre, `rebuild_water()`, one
  `mk_unit` per brush stunned on that cell, `vel = 0`, one `motion::apply` toward a 600 px/s
  goal; assert `vel.x == accel * expected_accel_factor * dt` for the five declared defs and a
  Soldier control.
- A braking case (`vel = 100`, goal `0`) pins the decel half of the law: Cavalry loses 5 px/s
  at `accel = 600` and `dt = 1/60` where a Soldier loses 20.
- Off-ice, prop and Piranha cases assert the unchanged 1/1 path.
- Fail-on-old recipe: put only this test file on unmodified HEAD. It calls `motion::apply`,
  `UNIT_DEFS`, `World` and `mk_unit`, all present at HEAD, so it compiles; do **not** read the
  new `ice_grip` field in the fail-on-old version, since that field does not exist at HEAD.
  Every per-def assertion fails there because old `grip_for` returns 0.35/0.2 for all bodies.
  Record the red log, edit, then record green; run `scripts/gate.sh` unpiped afterwards.

**File ownership.** One lane owns `defs.rs`, `unit-stats.json`, `motion.rs`, `motion_grip.rs`
and `motion_ice_grip_tests.rs`. No second writer and no worktree. PARITY row 28 and its bucket
get wording only; counts stay 81/36/1/6 and statuses do not move. No GUI capture: the proof is
a sim-visible velocity assertion.

**Line-cap estimate.** Production about 45 changed lines plus a 35-line module; tests about
100 lines; five JSON lines changed. Roughly 140 lines total, far under the 600-line target,
with `motion.rs` dropping from 200 and `defs.rs` reaching 194.

## 4. Remaining phases and blockers

Row 28 phase 2 takes `c3:6523`: skip ice-crack damage for declared `g >= 0.5` (Dragon, Ape,
Giant, Cheetah), touching the ice-field harm pass; phase 3 evaluates `c3:17086-17094` and
`c3:23891`, which may have no reachable port consumer. Queue both behind phase 1; they share
the def field. Rank 2 (`alight`) needs its own brief because of the `Projectile` literal
ripple; it is a correctness fix under rows 4/58, not a cosmetic advance. Ranks 3-11 are each
their own lane with disjoint files. The hard blockers stand: the blind face needs a geometry
regeneration and a 1x capture; away-from-fire needs a fire cell grid; oil needs a world field;
`face`/`heading` needs brain rewrites; peels and flying hats need an effect pool plus a draw
channel; row 75 needs per-frame alpha state and is accepted by rule; row 78 is test-only.

Report path: `docs/reports/2026-12-17-large-slice-decomposition.md`.
Summary: the prior "no bounded slice" verdict was too narrow. Per-def `iceGrip` (row 28) is a
bounded, ~140-line phase with five exact bundle literals, no new art, and a fail-on-old test
that compiles against `8a0d1cd`. Separately, the port's flame `alight` handling contradicts
`c3:1986` and `c3:3661` and should be recorded as a factual error in rows 4/58.
