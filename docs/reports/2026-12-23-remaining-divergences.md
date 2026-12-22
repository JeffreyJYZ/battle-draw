# Remaining recorded divergences: audit, exactness corrections, verified blockers

2026-12-23 · branch `fix/remaining-divergences` · brief
`docs/briefs/2026-12-23-remaining-divergences.md` · bundle `docs/research/assets/c3e6031.pretty.js`

One tree, no worktree. Every bundle and source claim below was re-read at the
cited line this session; no stale report was trusted. No sim behaviour changed, so there is no fail-on-old run and the golden digest is unchanged.

## 1. `contactSince` and group-contact reactions

**Status: unbounded here; production has no consumer of the group contact time. Recorded, no code change.**

Bundle: `contactSince` is a per-group `Float32Array` beside `contactAge`
(`:2731-2732`, `:2777-2778`), started at infinity (`:2822`) and aged with
`contactAge` in `groups.update` (`:2917`). `reportContact(g, x, y, time)` sets
it while the contact is old, `contactAge[g] > 2 && (contactSince[g] = n)`
(`:2851`), then refreshes the point and zeroes the age (`:2860-2862`); the brain
calls it for every member with a live target (`:6085-6088`).

Its only two readers:

- the movement helper `m`, module 440's `a` (`:11849-11878`, exported
  `:11815-11817`): `if (l && time - contactSince[g] >= reactTime)` walks the body
  toward the group contact point, else toward intel, else along its velocity.
  It is called by the ranged/holds-ground fallback at `:12937`.
- the holds-ground Alert reaction (`:12918-12936`): if
  `contactAge < contactMemory` and `time - contactSince >= reactTime`, set
  `Alert`, face the contact point and return.

Production: `Cohort` carries `contact_age`, `in_contact`, `contact_x/y`,
`obj_x/y`, `wheeling`, `marching` but no contact time (`src/sim/world.rs:95-117`).
The reaction delay is per unit, `react_time` stamped at spawn
(`src/sim/battle_setup.rs:38-43`) and armed from a changed target by
`ai::tick_reaction` (`src/sim/ai.rs:86-102`, called `src/sim/step.rs:215`).
Advance/Engage movement walks the actual target through standoff and flock
(`src/sim/step_move.rs:121-165`), not a group contact point; there is no `m`
counterpart. Holds-ground Alert comes from engage distance
(`src/sim/step_move.rs:438-444`), not contact age.

So the underlying consumer does not exist: porting `contactSince` first needs
`m`'s contact/intel/velocity goal law in the shared movement path and a
re-keyed holds-ground reaction, which changes broad AI movement rather than
filling a bounded gap. `src/sim/formation_wheel.rs:50-51` is accurate and stays.

## 2. Roman marched-cohort items

### 2a. Heard-march audio and the Roman footstep skip

**Status: unbounded (audio assets absent). Recorded, no code change.**

Buffers `"amb-march"` and `"amb-march-crowd"` (`:7341`, `:7348`); a Roman's step
is skipped while `marchHeard`, its cohort marches and it is not charging
(`:8417-8424`); the count is living Romans in marching, non-charging cohorts
(`:8613-8627`); `marchHeard = A >= 4 && amb-march buffer exists`, with the beds
at `A >= 4` and `A >= 11` (`:8628-8639`).

Production synthesises no march voice: `src/audio` has no `amb-march` name, and
`src/audio/voice.rs:121-124` lists only zero-sample reference names
`amb-water`/`amb-gallop` among the ambient families. With no bed, `marchHeard`
can never become true, so the footstep skip cannot apply; the count is
audio-only. A real accepted divergence, not a missing sim rule.

### 2b. `stampAt` 0.22 s size bob

**Status: no clean channel; recorded, no code change.**

The animation system owns its own per-cohort `marching` copy and `stampAt`
(`:23830-23847`) on its own clock `time + frame * dt` (`:23821-23826`). When a
cohort was marching and no longer is, and it is not charging,
`stampAt[g] = clock` (`:23841-23845`). The bob: for a brush with `gait.inStep`
and a cohort, with `t = clock - stampAt[g]`, `t >= 0 && t < 0.22` subtracts
`0.07 * sin(PI * t / 0.22)` from the drawn size `gt` (`:24172-24175`).

Production has no drawn-size channel: `SnapMotion` is per unit with no size
field (`src/sim/snapshot_motion.rs:17-94`), `Motion::from_snap` maps none
(`src/visuals/motion_from.rs:20-52`), and the field quad is the fixed
`6 * radius` (`src/battle/field.rs:163`). The stamp is per cohort on the
animation clock while the channels are per unit on the sim clock, so a port
would add a sim field, a per-unit derived channel and a render scale input to
approximate a 0.22 s 7 % cosmetic squash. Not carried cleanly; left recorded.

### 2c. `nav.direction` route around blocked objects

**Status: unbounded (no nav grid). Recorded, no code change.**

`nav.direction(faction, x, y, out, careful)` is `:3115-3125`. The march helper
calls it when a wall exists or a mine blocks the segment, writing the route
goal and `pathing = 1` on success (`:11830-11843`); it is also used at `:18970`.

Production has no nav grid: no nav/path-grid/route type in `src/sim`, `pathing`
is set only by the grenade dodge run (`src/sim/step_move.rs:22-45`,
`src/sim/unit.rs:180`), and `src/sim/roman_march.rs:57-59` says the branch sets
no nav route. Blocked wall/mine cases walk straight at the object
(`src/sim/roman_march.rs:75-85`), which the roman tests pin.

### 2d. `sync_cohorts` ordering

**Status: not a bounded reorder; recorded, no code change.**

Bundle order in `step()` (`:6829-6845`): grid rebuild and `groups.update`
(`:6841`, centroids, pressure, `contactAge += dt`, `inContact`, alert decay at
`:2871-2922`); then systems in registration order (`:6843`): `strategy`
(`:5821`), `formation` (`:5894`, wheel and `marching`), `morale` (`:6098`),
`brain` (`:6148`). `reportContact` runs inside the brain (`:6088`), so the wheel
reads the previous brain pass's contact.

Production merges those phases: `battle::tick` decays alerts and runs
`cohort_intel` early (`src/sim/battle.rs:54-57`), then perception and the unit
loop (`:63-110`), then `w.sync_cohorts(dt)` in `lifecycle` (`:194`).
`sync_cohorts` recounts sizes and calls `sync_cohort_formations`
(`src/sim/world.rs:205-218`), which centres cohorts, reports this tick's
contact, ages it, and wheels (`src/sim/formation_sync.rs:16-101`);
`layout_cohort` inside it mutates slots and positions (`:87`, `:94`).

A move before the unit loop would put layout and centroid refresh on the
previous tick's state and still not reproduce the bundle's split, because
`reportContact` belongs in the brain while the wheel belongs before it. A
faithful port needs the three phases separated, a refactor with golden-moving
risk, not a bounded fix.

### 2e. `inStep` gait versus `drilled`

**Status: exact for reachable brushes; doc corrected, no behaviour change.**

`inStep: !0` appears once, on the Roman's gait (`:5592`); `drilled: !0` appears
once, on the Roman def (`:5547`); consumers are the forced stride phase
(`:23935-23940`) and the stamp bob (`:24172`). The `drilled` stand-in is
therefore exact for every reachable brush, not an approximation.
`src/sim/roman_march.rs:92-97` and the matching PARITY sentence now say so.

## 3. Other recorded approximations swept

Each record was re-read against its source; none was stale.

| Record | Where | Verified |
|---|---|---|
| `aim` steady state, no look spring | `sim/snapshot_motion.rs:96-104` | bundle springs `look` at 260/26 (`:26006-26015`) then `kt = wt > 0 ? bt : PI - bt`, clamped ±1.1 (`:26016-26028`); port publishes the held-facing value |
| `naked` bit never published | `visuals/motion_from.rs:32`, `PARITY.md:272`, `:283`, `:201` | no naked channel in `SnapMotion` (`sim/snapshot_motion.rs:17-94`); section 5 lists it as an accepted beast-motion gap |
| mood mark `at` head offsets | `PARITY.md:303`, `visuals/mood_marks.rs:14-15` | 2026-12-23 visual-gaps record is current; Ape keeps 0.25 because `lying` is `v_spring.y`, unpublished |
| `slip`/`stagger` amplitude terms | `sim/anim_gait.rs:14`, `PARITY.md:155` (row 85) | bundle adds `0.9 * slip` and `0.9 * stagger`; the port has no such spring, so they stay zero |
| plague structural mask | `visuals/sickly.rs:6`, `visuals/sickly_mask.rs`, `docs/reports/2026-12-22-visual-overlays-fix.md:36` | clip to the body fill and splice under later layers approximates the shader's per-pixel colour mask; a vector shape has no per-pixel colour |
| wet Cavalry Engage and `X` | `PARITY.md:301`, `docs/reports/2026-12-23-cavalry-melee-x.md:44-53` | bundle `:15733-15742`, `:11313-11318`; the one unported arm is the perched redirect, because `stance.perch` is a terrain index (`sim/stance_perch.rs`) with no Tree unit to redirect to |

## Changes

- `src/sim/roman_march.rs:92-97` (doc only): the `drilled` stand-in is exact for
  reachable brushes, with the `:5547`/`:5592` reason.
- `PARITY.md` section 9 (doc only): the same correction, plus one paragraph
  recording this audit's verified blockers with exact lines.
- `docs/reports/2026-12-23-remaining-divergences.md` (new, this report).

The prior Roman-marching report and PARITY called the `inStep` gait flag
"approximated by `drilled`". It is exact for reachable brushes: the Roman is the
only brush declaring either flag (`:5592`, `:5547`). Nothing else in the prior
records was found stale.

## Tests and checks

No behaviour changed, so no new test and no fail-on-old run is claimed.

```
cargo test --lib roman_march
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1887 filtered out

cargo test --lib determinism
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1894 filtered out

cargo fmt --check   (no output, exit 0)
cargo clippy --all-targets   Finished `dev` profile ... in 1.99s   (no warnings)
```

## Fail-on-old

None: this run changes no behaviour, only a doc comment and PARITY prose. Final
bytes of the changed files:

```
51875f6f71a641a762ef8c5be39493316c5ea7b5b95c8d115143f4deb27e2509  src/sim/roman_march.rs
8fdc5ac947288f1933076cb62d48641b6acfc2dd94a8292fb1121ffa1031ab82  PARITY.md
```

## Golden

Unchanged: `cargo test --lib determinism` passed, including
`sim::determinism_tests::golden_trajectory_is_the_same_on_every_platform`; nothing was re-recorded.

## File sizes

```
144 src/sim/roman_march.rs
305 PARITY.md
```

## Changed files

- `src/sim/roman_march.rs` (doc only)
- `PARITY.md` (section 9 prose)
- `docs/reports/2026-12-23-remaining-divergences.md` (new)

The full gate (`scripts/gate.sh`) is left to the coordinator.
