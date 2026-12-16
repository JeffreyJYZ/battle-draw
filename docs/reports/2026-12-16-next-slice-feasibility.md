# 2026-12-16 — next residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-16-next-slice-feasibility.md`. Bundle references are lines in
`docs/research/assets/c3e6031.pretty.js` (`c3`). Port references are current `src/` at `74eff67`.
`git rev-parse HEAD`, `git rev-parse origin/main` and the two trees all equal `74eff67`; the local
`main` branch is stale at `07db6cf`, so every citation below is from `HEAD`/`origin/main`, not local
`main`. No source, test, PARITY or report file was edited; no build, gate, capture, commit or push.
House rules kept: `rg`, `fd`, `read`, no `python3`, no `sed -n`, no piped test run, no sleep loops.

## 0. Factual corrections to the brief and to earlier feasibility reports

1. The brief calls the 36 `differs` plus 1 `missing` rows "open". PARITY section 3 says
   **Open: none** (`PARITY.md:194`). All 37 are bucketed: 23 accepted divergence, 10 accepted by
   the feature-complete rule, 4 deliberate additions (`PARITY.md:247`). A new slice advances an
   accepted deferred arm; it does not close an open row. Prior slices therefore changed PARITY
   wording only, with counts fixed at 81 match / 36 differs / 1 missing / 6 invented. Any future
   PARITY edit for these candidates must follow that precedent and must not move a status.
2. The earlier reports say the barrel shot-puncture arm "needs projectile penetration and
   armour-at-impact state this port has no counterpart for"
   (`docs/reports/2026-12-16-row58-residuals-feasibility.md:55`,
   `docs/reports/2026-12-16-barrel-fuse-slice.md:24-25`, `src/sim/blasts.rs:180-182`). That is wrong
   in a load-bearing way. The bundle's `n` is `et = Y >= 0 && p.pen[e] > tt` (`c3:6362`), with
   `tt = (density ?? 1) + (shield > 0 ? 2 : 0)` (`c3:6356-6361`) and the Barrel's extracted
   `density: 2` (`c3:18109`). The port already computes exactly that threshold at
   `src/sim/projectile_step.rs:151-155` and carries `penetration` at
   `src/sim/projectile.rs:51-53`. The only missing item is a `BARREL_DENSITY = 2.0` constant, the
   same kind of extracted literal as `BARREL_RADIUS` (`src/sim/terrain_consts.rs:32-36`). The shot
   arm is bounded, not infrastructure-sized.
3. `docs/research/REMAINING-GAPS.md:405-410` lists "eleven further gaps" with pre-renumbering row
   ids (rows 25, 37, 49, 50, 55, 60). Those ids do not match current PARITY rows. Do not dispatch
   from that list without re-reading the current row.

## 1. Remaining divergences, grouped by size

| Group | Rows | State at `74eff67` | Size / action |
|---|---|---|---|
| Barrel shot puncture | 58 | touch, shot and 70 px chain all arm the fixed 3.5 s table (`src/sim/blasts.rs:33-64,183-188`); bundle wants 60 % shot gate and 4.5/9 s (`c3:18235-18244`) | **bounded**, candidate 1 |
| Barrel chain-arm jitter | 58 | `barrel_state::chain_arm` arms fixed 3.5 s (`src/sim/barrel_state.rs:71-87`); bundle damage death calls `A(0.15)` = 0.09-0.21 s (`c3:18220-18223`, `:18249-18254`) | **bounded**, candidate 2 |
| Cosmetic blind death marker | 4 | `Unit::blind` is live (`src/sim/unit.rs:138-142`) but no death channel (`src/sim/snapshot_motion.rs:17-76`, `src/battle/effects/spawn.rs:128-140`) | **bounded sim, draw path unread**, candidate 3 |
| Burn / hp / landing / self-speed / ram fuses | 58 | `Terrain::hp` present but unused (`src/sim/terrain.rs:37-48`); `fire.rs:55-98` burns units only; barrels are static | **infrastructure**: movable prop, terrain hp write, terrain burn, oil. Defer. |
| Blast-flung peels | 58 | no peel velocity/angle (`src/sim/terrain_peel.rs:5`, `src/battle/terrain_layer_props.rs:37-51`); call absent at `src/sim/explosion.rs:196-198` | **infrastructure**: motion layer plus draw channel. Defer with flying hats. |
| Physical flying-hat pool | 58 | bit, `HatOff` and corpse bit live (`src/sim/explosion.rs:179-194`, `src/visuals/motion.rs:74-81`); no pool or draw | **infrastructure**: sim-to-battle effect channel. Defer with peels. |
| Arrow perch / decal / oil / alight | 4 | roll burned at `src/sim/projectile_arrow.rs:45-46`; no unit-valued perch, decal pool, oil field, `alight` or `kindled` | **infrastructure**. Defer. |
| Live meat ramp | 44 | one-step bank (`src/sim/colony_carry.rs:92-106`); no bite loop or held-corpse lifetime | **infrastructure**. Defer. |
| Flock filters, face/heading, lurk, pose channels, preview animation | 11, 28, 10, 36, 101 | named as absent in their own source (`src/sim/cohort_intel.rs:8-13`, `PARITY.md:239`) | **infrastructure or no counterpart state**. Defer. |
| Shader-limit, deliberate and user-kept rows | 56, 57, 84, 85, 88, 93, 79, 80, 9, 72, 97, 102, 103, 109, 113-116, 121 | accepted by rule, deliberate, or user-kept (`PARITY.md:163-186,214-221`) | **do not reopen**. Not candidates. |

## 2. Ranked next three candidates

### 1. Barrel shot-puncture arming (recommended)

- Bundle: `c3:18235-18244`; gate `(!e || !(o || rng.next() >= 0.6))`, then
  `aimY = time + (n ? 4.5 : 9)` and `aimX = n ? 2 : 1`. `o` is "already armed". `e` is true for a
  shot (`c3:6377`, called as `T.call(R, t, Y, !0, et)`) and false for an arrow, whose call has
  only three arguments (`c3:3866-3868`), so `n` is undefined and the arrow always takes 9 s.
  `n = p.pen > tt` (`c3:6362`) with the barrel's `density 2` (`c3:18109`). `A()`'s min rule is
  `c3:18249-18254`; `src/sim/barrel_state.rs:19-25` already implements it.
- Files/functions: generalize `barrel_state::arm` to take seconds
  (`src/sim/barrel_state.rs:19-25`); extend `apply_barrel_shot(w, seed, is_shot, penetrating)`
  (`src/sim/blasts.rs:183-188`); pass flags from `src/sim/projectile_step.rs:121` (shot, with
  `p.penetration`) and `src/sim/projectile_arrow.rs:85` (arrow, false/0); add `BARREL_DENSITY` to
  `src/sim/terrain_consts.rs:32-36` and 4.5/9 constants beside `BARREL_FUSE` at
  `src/sim/barrel_state.rs:15`. RNG is already `w.rng` (`src/sim/world.rs:38`); no new state.
- Live change: an unarmed barrel shot by a bullet arms only on `rng < 0.6` and blasts after 9 s
  (4.5 s when `penetration > 2`, e.g. a Sniper). Every arrow arms after 9 s. Touch and the 70 px
  chain stay 3.5 s. Already-armed barrels keep the shorter timer.
- Tests: re-record `src/sim/barrel_fuse_tests.rs:72-99` and the two 211-pass loops at
  `src/sim/barrel_shot_tests.rs:87-91,121-127` (9 s = 540 decrements, 4.5 s = 270). Add cases for
  a seeded roll at or above 0.6 leaving no arm, `pen 3` taking 4.5 s, the arrow path taking 9 s,
  and the min rule when already armed. No assertion may be relaxed; only the expected fuse ticks.
- Fail-on-old: against `git show HEAD:src/sim/blasts.rs`, old `apply_barrel_shot` always arms at
  3.5 s and consumes no RNG, so the new roll, 4.5 s and 9 s cases all fail on their first
  assertion. Use the PR #148 proof method (`docs/reports/2026-12-16-barrel-fuse-slice.md:58-89`):
  scratch copy plus checksum, add only the test module to the old file, restore, re-check checksum.
  Then run `scripts/gate.sh` unpiped and watch `four_thousand_strokes`; longer fuses keep more
  bodies alive, so the previously diagnosed mine-pass cost
  (`docs/reports/2026-12-16-barrel-fuse-slice-performance.md:9-44`) must be measured, not assumed.

### 2. Barrel chain-arm jitter `A(0.15)`

- Bundle: a barrel killed by blast damage sets `hp = 1` and arms `A(0.15)` (`c3:18220-18223`),
  i.e. `0.15 * rng.range(0.6,1.4)` = 0.09-0.21 s (`c3:18249-18254`). The port's 70 px chain is
  the local stand-in (`src/sim/blasts.rs:46`, `src/sim/barrel_state.rs:71-87`) and arms 3.5 s.
- Files: `barrel_state::chain_arm` after the `arm` generalization; re-record
  `src/sim/barrel_fuse_tests.rs:101-149`, where the neighbour must now expire in 6-13 decrements.
- Live change: a chained barrel blasts about 0.1-0.2 s after its neighbour instead of 3.5 s.
- Fail-on-old: old code arms 3.5 s and draws no RNG, so every new expiry assertion fails.
- Caveat: the bundle has no explicit chain call; this is a closer approximation of damage-driven
  `A(0.15)`, not an exact transcription. Keep row 58 `differs`.

### 3. Cosmetic blind death marker

- Bundle: `c3:6676` sets a `Blind` flag in the death snapshot, value 8 at `c3:15401`, published
  into the death draw channel at `c3:27708-27718`.
- Files: add a blind bit to the death `Pop` (`src/battle/effects/pool.rs:114-150`), publish it in
  `src/battle/effects/spawn.rs:128-140`, draw it in `src/battle/effects/draw.rs` beside the
  hatless kind (`src/battle/effects/headgear.rs:105-124`). `Unit::blind` already exists.
- Live change: a Giant blinded by an eye-shot arrow carries the mark on its death effect.
- Tests: a sim-driven death publish asserting the bit, and a headless draw test asserting the mark
  appears only for blind pops. Fail-on-old: old `Pop` has no field, so the publish test cannot
  compile against old production; use the same module-declaration trick as candidate 1.
- Caveat: the shader's mark itself has not been transcribed in this audit. Read that draw path
  before dispatch; if it needs new art, this candidate fails the brief's "no inventing assets"
  rule and should be dropped.

## 3. Recommendation and ownership

Dispatch candidate 1 alone. One writer owns `src/sim/barrel_state.rs`, `src/sim/blasts.rs`,
`src/sim/projectile_step.rs`, `src/sim/projectile_arrow.rs`, `src/sim/terrain_consts.rs`,
`src/sim/barrel_fuse_tests.rs` and `src/sim/barrel_shot_tests.rs`. Candidate 2 touches the same
`arm`/`chain_arm` functions; queue it behind candidate 1, never as a concurrent lane. Keep the
per-file 200-line cap (`barrel_shot_tests.rs` is 177 lines today, `barrel_fuse_tests.rs` 149).
Proof required before any report of completion: fail-on-old log with the exact old-file checksum,
restored-file checksum, unpiped gate log naming the three `test result:` lines, and a fresh timing
for `four_thousand_strokes`. PARITY row 58 and bucket 58 get wording only; counts stay unchanged.

## 4. Blockers and facts for the coordinator

- All 37 residual rows are accepted buckets. Advancing one still changes player-visible behaviour,
  but PARITY status and counts must not move.
- Candidate 1 depends on the corrected reading of `c3:6362`: `n` is penetration versus density plus
  shield, a computation the port already performs. If the coordinator accepts the older report's
  "armour-at-impact missing" verdict instead, candidate 1 would be wrongly deferred; the bundle
  line settles it.
- `c3:3866-3868` passes no `n` for arrows, so arrows take 9 s, not 4.5 s. Any implementation that
  reuses the shot's `penetrating` flag for both paths is wrong.
- RNG placement matters: the shot roll is one `next_f32` per eligible puncture at
  `apply_barrel_shot`, after the existing barrel-first decision at
  `src/sim/projectile_step.rs:114-125`. A different position shifts later draws and can invalidate
  seeded tests that are not about barrels.
- `src/sim/world.rs` is already 255 lines, `blasts.rs` 188 and `barrel_state.rs` 99. Prefer a
  constant and a signature change over a new module.
- No GUI capture is needed for candidates 1 and 2 (timing and RNG gates are sim-visible). Candidate
  3 would need a headless draw proof; a GUI launch is forbidden in this repo.

Report path: `docs/reports/2026-12-16-next-slice-feasibility.md`.
Summary: after PR #148 the smallest reachable residual is the barrel shot-puncture fuse
(`c3:18235-18244`): a 60 % shot gate plus 4.5/9 s arms, fail-on-old with existing test files. The
older "needs armour-at-impact state" verdict is false; `p.pen > density + shield` is already in
`src/sim/projectile_step.rs:151-155`. Everything else on row 58 and rows 4/44 needs new state or a
draw path; accepted-by-rule and deliberate rows are not candidates.
