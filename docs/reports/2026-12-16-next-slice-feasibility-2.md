# 2026-12-16 — second residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-16-next-slice-feasibility-2.md`. Verified `HEAD`,
`git rev-parse --short HEAD` and `git log -1`: `90ef86c` (PR #149). Bundle citations are line
numbers in `docs/research/assets/c3e6031.pretty.js` (`c3`). No source, test, PARITY or report file
was edited; no build, gate, capture, commit or push. One tree, no worktree.

## 0. Factual corrections

1. The prior report (`docs/reports/2026-12-16-next-slice-feasibility.md:50-77`) was written at
   `74eff67` and recommended the shot-puncture fuse. That slice **landed** in PR #149
   (`90ef86c`; `docs/reports/2026-12-16-barrel-shot-puncture-fuse.md:35-49`): `c3:18235-18244` now
   runs as `src/sim/barrel_shot.rs:20-40` with 60 % gate, 4.5/9 s fuses and the arrow path. Its
   candidate 1 is not a next slice; its table line 37 ("touch, shot and 70 px chain all arm the
   fixed 3.5 s") is stale at `90ef86c`. Only touch and chain still arm 3.5 s
   (`src/sim/barrel_state.rs:17,83-99`, `src/sim/blasts.rs:67`).
2. Prior report line 66, "Already-armed barrels keep the shorter timer", is wrong for the shot
   callback. `onPunctured` tests `o = aimY[i] > 0` and returns before the RNG draw (`c3:18237-18242`);
   a later shot never re-arms or shortens. The landing report already corrected this
   (`:20-24`); `src/sim/barrel_shot.rs:25-29` implements the short-circuit.
3. Prior report line 132 ("prefer a constant and a signature change over a new module") was
   overtaken by the repo's 200-line cap: generalizing `arm` pushed `blasts.rs` over 200, so PR #149
   added `barrel_shot.rs` (40 lines) and brought `blasts.rs` back to 182
   (`docs/reports/2026-12-16-barrel-shot-puncture-fuse.md:26-27,142-145`).
4. Prior report's fail-on-old recipe (add only the new test module to the old file,
   `:71-74,101`) cannot work for candidate 1: the old signatures have fewer arguments. The landing
   report substituted a behaviour-restore proof (`:14-19,54-79`). Candidate 2 below needs no
   signature change, so its proof is simpler.
5. Prior report line 98 calls the blind marker a "death effect" (`c3:27708-27718`). The bundle
   actually writes the `Blind` status into the body quad's `v_more.x` in `writeBody` (`:27708-27718`);
   the ghost sprite's `v_extra` carries only shape plus the hat bit (`:27239`, shader `:22209`).
   The port's corpse draw is a silhouette with no face state
   (`src/battle/effects/body.rs:145-160`), so the marker needs new draw art, not just a bit publish.
6. Brief line 20 checks out: PARITY has **Open: none** (`PARITY.md:194`), 124 rows, 81 match /
   36 differs / 1 missing / 6 invented, buckets 23 accepted divergence / 10 accepted by rule /
   4 deliberate additions (`PARITY.md:9-18,247`). No status or count may move in any slice here.
7. Tool slip in this lane: one `sed -n` invocation was blocked by the shell guard. It changed
   nothing; the bundle lines were then read with the `read` tool.

## 1. Re-ranking after PR #149

| Rank | Slice | State at `90ef86c` | Verdict |
|---|---|---|---|
| 1 | Barrel chain-arm jitter `A(0.15)` | chain arms a fixed 3.5 s (`src/sim/barrel_state.rs:83-99`); bundle `A(0.15)` is 0.09-0.21 s (`c3:18220-18223`, `:18249-18254`) | **bounded, dispatch next** |
| 2 | Cosmetic blind body marker | `Unit::blind` live (`src/sim/unit.rs:138-142`); no death `Pop` bit or face draw (`src/battle/effects/pool.rs:104-154`, `body.rs:145-160`) | bounded sim, draw path unread; likely fails "no inventing assets" |
| 3 | Barrel burn / onDamaged / landing fuses | `Terrain::hp` present but unused (`src/sim/terrain.rs:37-48`); no terrain burn, movable prop or landing impact (`c3:18161`, `:18220-18223`, `:18245-18247`) | **infrastructure, not dispatchable** |
| - | Peels, flying hats, meat ramp, arrow perch/decal/alight, oil, flock filters, face/heading | no counterpart state; named in `docs/reports/2026-12-16-row58-residuals-feasibility.md:9-15` and `...-deferred-arms-feasibility.md:8-19` | deferred, unchanged |
| - | Accepted-by-rule and deliberate rows | `PARITY.md:178-185,214-221` | do not reopen |

No newly spotted bounded slice was found. The shot arm's unused `aimX = 2/1` (`c3:18241`) feeds
only the oil-pour amount (`:18206`), which is inert without an oil field, so it is not reachable.

## 2. Ranked next three candidates

### 1. Barrel chain-arm jitter (recommended)

- Bundle: a barrel killed by damage sets `hp = 1` and calls `A(t,i,0.15)` (`c3:18220-18223`);
  `A` is `time + e * rng.range(0.6,1.4)` with the shorter-of-existing rule (`:18249-18254`), so
  0.15 × [0.6,1.4) = 0.09-0.21 s, i.e. 6-13 `SIM_DT` decrements. The port's 70 px chain is the
  local stand-in (`src/sim/blasts.rs:52`, `src/sim/specials.rs:68`).
- Files/functions: `src/sim/barrel_state.rs:83-99` `chain_arm` draws one
  `w.rng.range(0.6,1.4)` per neighbour in terrain order and passes `0.15 * roll` to the existing
  `arm` (`:31-37`); add two constants beside `BARREL_FUSE` (`:17-27`). `w.rng` is already the
  world PRNG (`src/sim/rng.rs:25-27`).
- Live change: a chained barrel blasts 0.09-0.21 s after its neighbour instead of 3.5 s. Touch
  and shot fuses stay 3.5 / 4.5 / 9 s. Already-armed neighbours still take the shorter timer.
- Tests: new `src/sim/barrel_chain_jitter_tests.rs` driving `apply_barrels` (not `arm` directly):
  one case asserts the neighbour fuse lies in [0.09,0.21] and one RNG draw per neighbour; one
  case asserts expiry in 6-13 further `apply_barrels` passes, two blasts, no early blast. Re-record
  `src/sim/barrel_fuse_tests.rs:141-168`, whose second 211-pass loop becomes 6-13 passes. No
  assertion may be relaxed; only the expected fuse/tick count.
- Fail-on-old: the new tests use only `apply_barrels` and `w.barrel_fuses`, both present at HEAD,
  so they compile unchanged against pre-change production and fail on their first bound assertion
  (old code gives 3.5 s). Run them before editing `chain_arm`, then after; no scratch copy needed.
  Then run `scripts/gate.sh` unpiped and re-measure `four_thousand_strokes`: shorter chain fuses
  change how long bodies survive, so the earlier mine-pass cost
  (`docs/reports/2026-12-16-barrel-fuse-slice-performance.md:9-44`) must be measured, not assumed.

### 2. Cosmetic blind body marker (conditional, not recommended to dispatch yet)

- Bundle: `Blind` is flag 8 (`c3:15401`), set into the death snapshot at `:6676`, live `more.x`
  at `:26329`, read into the body quad at `:27708-27718`.
- Files: `src/battle/effects/pool.rs:104-154` `Pop`/`spawn_death`, `src/battle/effects/spawn.rs:128-140`,
  `src/battle/effects/draw.rs:140-159`, `src/battle/effects/body.rs:145-160`, using
  `src/sim/unit.rs:142` `blind`. The sim bit already exists; only the publish and draw are absent.
- Live change: a Giant blinded by an eye-shot arrow carries the marker on its dead body.
- Tests: a sim-driven death publish asserting the bit and a headless draw test asserting a mark
  appears only for blind pops; fail-on-old by adding the publish test to the old `Pop`, which has
  no such field.
- Caveat: the marker is a shader face state, not art this port owns. The corpse draw is a single
  silhouette path (`body.rs:149-160`) with no eyes to close. Confirm a transcribed mark exists
  before dispatch; otherwise this candidate fails the brief's "no inventing assets" rule.

### 3. Barrel burn / damage / landing fuses (defer, not a slice)

- Bundle: burn `A(1.3)` (`:18161`), damage `A(0.15)` (`:18220-18223`), landing `A(0.045)`
  (`:18245-18247`). Files that would need changes: `src/sim/terrain.rs:37-48` (hp, burn flag),
  `src/sim/fire.rs`, `src/sim/damage.rs`, `src/sim/explosion.rs`, `src/sim/unit.rs` (landing),
  plus the snapshot/editor paths. No fail-on-old test can be written against current state
  because there is no terrain damage write path. This is the movable-prop infrastructure already
  classified as large at `docs/reports/2026-12-16-row58-residuals-feasibility.md:88-114`.

## 3. Recommendation, ownership, proof

Dispatch rank 1 alone. One writer owns `src/sim/barrel_state.rs`, `src/sim/blasts.rs`, new
`src/sim/barrel_chain_jitter_tests.rs` and `src/sim/barrel_fuse_tests.rs`. Keep the 200-line cap:
`barrel_fuse_tests.rs` is 169 lines today, so the new cases go in a new module, not by trimming the
existing one (`blasts.rs` 182, `barrel_state.rs` 112). PARITY row 58 and its bucket get wording
only; status `differs`, bucket `accepted divergence` and all counts stay unchanged.

Proof before any completion claim: fail-on-old log (new tests red on unmodified HEAD production,
then green after the edit), unpiped gate log with its three `test result:` lines, and a fresh
`four_thousand_strokes` timing. No GUI capture: timing and RNG gates are sim-visible.

## 4. Blockers and facts for the coordinator

- The bundle has no explicit barrel-to-barrel chain call. This slice is a closer approximation of
  damage-driven `A(0.15)`, not an exact transcription; PARITY must say so rather than claim a match.
- RNG placement is load-bearing: one `w.rng.range(0.6,1.4)` per chained neighbour in terrain order
  inside `chain_arm`, after neighbour collection, matching the mine chain's placement
  (`src/sim/mine_state.rs:115-118`). Moving it changes later draws and can invalidate seeded tests.
- Keep `arm`'s min rule: a shot-armed neighbour will be shortened to ~0.1-0.2 s by the chain. This
  is already how touch interacts with a shot fuse; do not silently change that policy in this slice.
- The shot arm's `aimX` (`:18241`) has no reachable consumer; do not add an oil field for it.
- All 37 residual rows are accepted buckets. Advancing one changes player-visible behaviour but
  must not move PARITY status or counts.
- No build, gate or capture was run in this lane, per the brief.

Report path: `docs/reports/2026-12-16-next-slice-feasibility-2.md`.
Summary: PR #149 landed the prior report's candidate 1. The remaining smallest code-reachable
slice is barrel chain-arm jitter: `A(0.15)` gives 0.09-0.21 s (`c3:18220-18223`, `:18249-18254`)
against the port's fixed 3.5 s chain (`src/sim/barrel_state.rs:83-99`), fail-on-old with new tests
that compile against HEAD. The blind body marker needs a face draw the port does not have; the
burn/damage/landing tier is infrastructure. One `sed -n` call was blocked and replaced with `read`;
no file changed.
