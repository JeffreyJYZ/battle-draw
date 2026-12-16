# 2026-12-17 — third residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-3.md`. One tree, no worktree.
HEAD is `8a0d1cd` (PR #150), branch `post-150`; `git status --short` shows only the untracked
brief. Bundle citations are lines in `docs/research/assets/c3e6031.pretty.js` (`c3`). No source,
test, PARITY, brief or existing report was edited; no build, gate, capture, commit or push.

## 0. Factual checks and corrections

1. Brief lines 3 and 7 check out: `90ef86c` is PR #149 (shot-puncture fuse), `8a0d1cd` is PR #150
   (chain-arm jitter `A(0.15)`). The prior report's rank 1 (`2026-12-16-next-slice-feasibility-2.md:55-77`)
   is landed and is not a next slice.
2. Brief line 20 checks out: `PARITY.md:11-18` gives 81 match / 36 differs / 1 missing / 6 invented;
   `:18` gives 23 accepted divergence / 10 accepted by the rule / 4 deliberate additions / open 0;
   `:194` says **Open: none**. 36 + 1 = 37 = 23 + 10 + 4. No bucket may move.
3. Correction to the second feasibility report (`:79-92,103`): it ranks the blind death marker
   "bounded sim, draw path unread" and says it "likely fails no inventing assets". The draw path was
   read here. The bundle's blind state is a **live Giant face** in `giantBean`: `bool blind =
   more.x > 0.5` draws a puffy shut lid, a crease and the arrow stuck in the eye (shader block inside
   `c3:22213`). It is published through `more.x` (`c3:27708-27718`, flag 8 at `c3:15401`, snapshot
   flag at `c3:6676`, live channel at `c3:26329`), not merely a ghost marker. The port has no blind
   publish or draw: `Pop` has `burning`/`hatless` only (`src/battle/effects/kinds.rs:83-107`), the
   corpse paints one silhouette path with no eye state (`body.rs:120-161`), and the Giant's authored
   eye ops are the open eye alone (`tools/geom/eyes.ts:81-84`). The SDF is in the bundle, so
   "inventing assets" is not the blocker; the blocker is a new geometry op set, a regenerated
   `unit-geometry.json`, and a new render channel plus a 1x capture proof. It is not a bounded sim
   slice.
4. The second report's `aimX` note (`:50-52`) is confirmed: `c3:18241` sets `aimX = n ? 2 : 1`;
   the only consumer is the oil pour `(40/9)*max(1,aimX)*c.a` at `c3:18206`. No oil field exists here.
5. No other factual error was found in the brief or the two prior feasibility reports. The landed
   reports' fail-on-old logs, PARITY counts and timings are consistent with `8a0d1cd`.

## 1. Re-ranking after PR #150

| Candidate | Prior report | State at `8a0d1cd` |
|---|---|---|
| Barrel shot-puncture fuse | feasibility-1 rank 1 | landed #149; dead |
| Barrel chain-arm jitter `A(0.15)` | feasibility-1 rank 2, feasibility-2 rank 1 | landed #150; dead |
| Blind face / death marker | feasibility-1 rank 3, feasibility-2 rank 2 | unlanded; cross-cutting visual, not bounded sim |
| Barrel burn `A(1.3)` | feasibility-1/2 group | unlanded; infrastructure (no terrain burn flag) |
| Barrel hp / landing `A(0.045)` / ram / self-speed | row58-residuals §1, feasibility-1/2 | unlanded; infrastructure (no terrain hp/z/v write path) |
| Blast-flung peels, flying-hat pool | row58-residuals §2-3 | unlanded; infrastructure (one missing effect pool + draw path) |
| Meat ramp, perch, decal, oil, alight, flock filters, face/heading, pose channels | deferred-arms §2-8, feasibility-1 table | unlanded; no counterpart state |
| Accepted-by-rule / deliberate rows | `PARITY.md:163-186` | do not reopen |

No newly bounded sim slice was found. Every remaining code-reachable divergence either needs a
write path the port does not have or a draw channel it does not publish.

## 2. Ranked next three candidates

### 1. Giant blind face (conditional, NOT dispatchable under this brief)

- Bundle: eye-shot sets `blind` (`c3:3885-3894`), flag 8 (`c3:15401`) into the snapshot (`c3:6676`),
  published as `more.x` (`c3:27708-27718`, live `c3:26329`); the `giantBean` block at `c3:22213`
  reads `more.x > 0.5` and draws the shut lid, crease and stuck arrow instead of the open eye.
- Files/functions: `src/sim/snapshot_motion.rs` (new `blind` channel), `src/sim/snapshot_rebuild.rs`
  (set from `Unit::blind`, `src/sim/unit.rs:142`), `src/battle/field.rs` (publish),
  `src/visuals/motion.rs` (new field), `src/visuals/giant_eye.rs` (blind variant),
  `tools/geom/eyes.ts:81-84` (new transcribed ops), `assets/data/unit-geometry.json` (regenerate).
  The corpse's `Pop`/`body.rs` carry no eye layers, so a death marker needs extra art; the live
  Giant face is the smaller first step.
- Live change: an eye-shot Giant's eye closes around the arrow instead of darting open.
- Tests: a sim publish test (arrow from behind → `blind` → published bit) and a headless draw
  assertion that the blind Giant's op set has lid/arrow and no open pupil. No GUI capture allowed here.
- Fail-on-old **does not compile**: a test reading a new `SnapMotion`/`Motion` field fails against
  HEAD, so a scratch-copy behaviour-restore proof like PR #149 is required.
- Verdict: needs a widened brief (geometry regeneration + capture). Do not dispatch as-is.

### 2. Barrel burn fuse `A(1.3)` (infrastructure)

- Bundle: `c3:18161` calls `A(t,i,1.3)`; `A` at `c3:18249-18254` gives `1.3 * rng.range(0.6,1.4)`
  = 0.78-1.82 s.
- Files that must change: `src/sim/terrain.rs:37-48` (no burn flag; `maxHp 45` at `:121-126` is
  unused), `src/sim/fire.rs` (burns units only), `src/sim/blasts.rs:42-73` (touch pass), reusing the
  `arm` helper at `src/sim/barrel_state.rs:42-48`.
- Live change: a burning barrel would arm a 0.78-1.82 s fuse instead of staying inert.
- Tests: need a terrain burn write path; none is reachable. Fail-on-old cannot compile against HEAD.
- Verdict: defer. No production path sets `burn` on a terrain.

### 3. Barrel landing / hp fuses (infrastructure)

- Bundle: `onLanded` `e > 200 && A(t,i,0.045)` (`c3:18245-18247`) = 0.027-0.063 s; damage that
  would kill sets `hp = 1` and `A(0.15)` (`c3:18220-18223`).
- Files that must change: `src/sim/terrain.rs:37-48` (no z/vz, hp unused), `src/sim/toss.rs` (units
  only), `src/sim/barrel_state.rs`. No terrain landing or hp write path exists.
- Live change: a landing barrel would arm roughly 0.03-0.06 s before blast.
- Tests: cannot be written against any reachable HEAD path; fail-on-old cannot compile.
- Verdict: defer. The barrel is static terrain in this port.

## 3. Recommendation

**No bounded slice remains.** PR #150 landed the last candidate that fail-on-old tests against
existing production state. Do not dispatch any of the three above as written. If a next
implementation wave is wanted, the coordinator must either widen the brief to allow a geometry
regeneration and a 1x capture (candidate 1), or commission candidate 2 or 3 as a multi-file
infrastructure project with its own write path, test seam and proof. Ownership for candidate 1 if
widened: one writer owns `src/sim/snapshot_motion.rs`, `src/sim/snapshot_rebuild.rs`,
`src/battle/field.rs`, `src/visuals/motion.rs`, `src/visuals/giant_eye.rs`, `tools/geom/eyes.ts`,
the regenerated geometry JSON and a new test module. Proof: fail-on-old restore log, regenerated
geometry hash, an unpiped gate log, and a 1x capture read against the bundle's shut-eye face.

## 4. Blockers and facts for the coordinator

- All 37 residual rows are accepted buckets. Advancing any changes player-visible behaviour, but
  PARITY status and counts stay at 81/36/1/6; row 58 and its bucket get wording only.
- File caps: `src/sim/blasts.rs` 185 lines (15 headroom), `barrel_state.rs` 127,
  `barrel_fuse_tests.rs` 192, `barrel_chain_jitter_tests.rs` 180. New sim cases go in new modules.
- RNG placement is load-bearing for the landed mine/barrel fuses; one `rng.range(0.6,1.4)` per
  chained neighbour in terrain order (`src/sim/barrel_state.rs:109-112`). Do not shift draws.
- The 70 px chain remains a stand-in for the bundle's damage-driven `onDamaged` arm; PARITY must
  not claim a match. `aimX`'s oil consumer (`c3:18206`) is inert; do not add an oil field for a fuse.
- A blind-face slice changes the 23-brush geometry hash pinned in `PARITY.md:58`; it needs a fresh
  pin and a capture, not a prose claim.
- No gate, test suite, build or capture was run in this lane, per the brief. No completion claim
  about any implementation is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-3.md`.
Summary: after PR #150 both prior reports' bounded candidates are landed. The blind face is the
only remaining behaviour change with live sim state, but it needs a transcribed geometry op set, a
new render channel and a capture, so it is not dispatchable under this brief. Burn, landing/hp,
peels and flying hats lack a write path or effect pool. No bounded, verifiable slice remains.
