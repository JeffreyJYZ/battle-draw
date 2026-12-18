# 2026-12-18: twenty-seventh residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-27.md`. One tree, no worktree.
Static/source analysis only. No production file, test, data, PARITY, asset, brief or existing report
was edited; no gate, test suite, build, capture, GUI launch, commit, push, sleep or background shell
was run. `c3` = `docs/research/assets/c3e6031.pretty.js`.

## 0. Factual checks and errors found

1. Brief line 3 checks out. `git log -3 --oneline` gives `5871aad fix: Grenadier and Giant launch
   emit Throw with named rows`, `fb94bc2 docs: twenty-sixth residual slice feasibility`, `dd186bf
   Complete four remaining audio routing and key fixes (#183)`, on branch
   `fix/grenadier-throw-sound`. `git status --short` shows `M
   docs/reports/2026-12-14-hud-pass.md`, `?? crops/` and `?? docs/briefs/…27.md`; none was touched.
2. PR #184 completed Grenadier/Giant Throw. `src/audio/route.rs:181-187` routes `Throw`,
   `src/sim/attack_fire.rs:143-148` emits it for a Grenadier at size 1, `src/sim/giant_throw.rs:165-169`
   emits it for a Giant at size 2, and `src/audio/names.rs:54,95-96,360-374,460-463,508-509` holds
   `GrenadePin` and `Throw` with `COUNT = 38`. `PARITY.md:58,143,199` record it. Brief line 11 is
   satisfied.
3. **New correctness finding; factual error in report 26 §2 rank 2 (lines 89-98) and in the landed
   report §2.** Report 26 line 52 correctly reads `c3:7532` as giving a Giant the single `[t]` arm,
   but its own rank-2 text (line 94) says the Giant "gains one `throw` layer" and "b == Giant takes
   the default `throw` arm". The port's default `Throw` arm (`route.rs:181-187`) is **two** layers
   (`GrenadePin` + `Throw`) for every brush. PR #184 added the Giant emitter without making the arm
   brush-conditional, so a thrown body plays an extra `grenade-pin` layer that `c3:7532` does not
   name. This is reachable at runtime: the ring carries the emitter's `who`
   (`events.rs:92-109,118-140`; `mixer/frame.rs:44-54` calls `event.route(who, …)`), and
   `voices::who` (`sim/voices.rs:26-33`) resolves the Giant to `Brush::Giant`. `grenade-pin` has a
   non-empty bank (`AUDIO.md:76`), so the extra layer is audible.
4. **Stale larger-phase claim in report 26 §4 (lines 136-138).** It names the row-58 Barrel fuse
   table as the cheapest larger phase, but that slice already landed: `PARITY.md:121` records the
   bounded fuse, shot puncture, chain jitter and the performance fix
   (`docs/reports/2026-12-16-barrel-fuse-slice-performance.md`), and `src/sim/barrel_state.rs`
   exists. Do not re-dispatch it.
5. Brief line 13 leads re-verified: `rg -o 'Projectile \{' src --glob '*.rs' | wc -l` is 63, and
   `rg -n 'deflect|flinchAt|shuriken' src --glob '*.rs'` returns no matches. No new bounded sim slice
   was found in projectile/material, unit/flock, terrain/water/ice, explosion, morale or effect
   lifetime code; every remaining named lead needs state this port does not carry.
6. PARITY counts and brief line 28 hold (`PARITY.md:11-18,22,48,52-58`): 124 rows, 81 match /
   36 differs / 1 missing / 6 invented; of the 37 differs-or-missing rows, 23 accepted divergence /
   10 accepted by the rule / 4 deliberate additions, Open none. No row, status, count or bucket
   may move; every candidate below is wording-only in row 80.

## 1. Assessment

One bounded, code-reachable slice remains and it is new. Audio name rows, direct-arm gain/rate/delay
folds, gate variables and event identity are exhausted (reports 22-26, all landed). The only fresh
mismatch is the Giant's `Throw` layer count introduced by PR #184: the bundle names one voice for a
Giant, the port starts two. It needs one route arm, one existing test file and no state, asset,
preset, RNG draw or effect channel. WaterShock's count is bounded to change but overrides a recorded
accepted choice. Everything else on the brief's lead list is infrastructure or accepted divergence.

## 2. Ranked next three candidate slices

### 1. Make the `Throw` route brush-conditional (recommended)

- Bundle: `c3:7529-7533` — Ninja returns `[l("shuriken-throw")]`; Grenadier returns
  `[l("grenade-pin"), t]`; every other brush, including Giant, returns `[t]`. Rows `c3:7216`
  `grenade-pin v(0.2,1,3,0.06)` and `c3:7214` `throw v(0.22,1,3)` (jitter 0.08 by default,
  `c3:7194-7200`); gain `min(1.4,n)` and rate `R(n)` at `c3:7531`, `c3:7416-7418`. Emitters:
  `c3:5080` Grenadier size 1, `c3:21441` Giant size 2.
- Production: `src/audio/route.rs:181-187`, the `Throw =>` arm. Build `GrenadePin` before `Throw`
  only when `who.brush == Brush::Grenadier`; every other brush builds `Throw` alone. No new
  `Voice`/`Id`/`Row`/`Gate` (`names.rs` `COUNT` stays 38), no preset, delay, sim, RNG or digest
  change. Runtime `who` already reaches the route (`events.rs:92-109`, `mixer/frame.rs:44-54`);
  `giant_throw.rs:167-169` passes `Brush::Giant`, `attack_fire.rs:139-148` passes Grenadier.
- Live change: a Giant's thrown body starts one `throw` layer at priority 3, volume 0.22, gain
  `min(1.4,2)=1.4`, rate `R(2)≈0.707`, instead of an extra `grenade-pin` layer at priority 3,
  volume 0.2, gain 1, rate 1. Grenadier keeps both named rows; `Bow`, `BowDraw`, every `Shot`, all
  other arms, emitter sizes, the throw arc, cooldown, RNG draws and golden digest stay unchanged.
- Tests: rewrite `src/audio/tests/throw_rows.rs`: `:43-74` and `:79-96` drive
  `Who::new(Brush::Grenadier)` so the two-row/gain-fold assertions keep their meaning; `:98-114`
  becomes a brush-conditional test (Grenadier two named layers, Giant and `Who::NONE` one named
  `throw` layer, citing `c3:7532`); `:131-143` drives `play_event_from` with Grenadier for the
  two-start path and adds a Giant case asserting exactly one started voice. No assertion is
  weakened or deleted; the three that encode the wrong "not brush conditional" behavior are
  corrected. No new `mod` line is needed.
- Fail-on-old: **compiles against `5871aad`.** Tests name only existing symbols (`Event::Throw`,
  `Who::new`, `Brush::Giant`/`Brush::Grenadier`, `Voice`, `GATES`, `Key`). On old code the Giant
  case returns two layers, so only the new assertions go red; the Grenadier control stays green.
  Red restores `route.rs` byte-identically.
- PARITY: wording only at `PARITY.md:58` (dated note), `:143` (row 80 table) and `:199`
  (section-3 clone): a Grenadier names `grenade-pin` + `throw`, a Giant only `throw`.

### 2. Derive WaterShock's layer count from magnitude (bounded, not dispatch-ready)

- Bundle `c3:7467-7482`: `t = min(8, 3 + floor(n/8))` with `n = size`; port `route/shock.rs:15-22`
  records the deviation and derives 3..=8 from the ring draw, with `route.rs:200` passing `random`.
- Code: `water_shock(size, random)` with count `(3 + (size / 8.0) as usize).clamp(3, 8)`, Park–Miller
  seed still from `random`. Tests to rewrite: `tests/shock.rs:19-47,53-70`, `tests/shock_emit.rs:78-83`,
  `route/layer.rs:190-196`, `tests/params.rs:136`. Fail-on-old compiles when tests drive
  `Event::route(Who::NONE, size, random, 0.0)` and assert layer count.
- Blocker: overrides a documented accepted choice and shares `route.rs` with rank 1. Needs the
  owner's word before dispatch.

### 3. Cheapest larger phase (not a bounded slice)

- No third bounded code-reachable mismatch was found. Rank the shared flying-props pool, which is
  the one infrastructure item that closes two accepted rows at once: blast-flung peels (`c3:11182`,
  module 1075 `:102-118`, reach `radius * 1.2`, speed 420) and the physical flying-hat pool
  (`c3:11284-11312`, `:2556-2609`, `:27135-27193`). Files from
  `docs/reports/2026-12-16-row58-residuals-feasibility.md` §2-3: `src/sim/world.rs`,
  `src/sim/explosion.rs`, a new peel step beside `src/sim/terrain_peel.rs`,
  `src/battle/effects/{pool,draw}.rs`, `src/sim/snapshot_rebuild.rs` and editor stroke paths.
  Estimate 200-300 lines across 6-8 files plus a new render channel and capture; needs its own
  brief. Other larger leads stay deferred: wall Spark (`Puff::ALL` has no Spark kind or draw arm),
  deflect on 63 `Projectile` literals, `flinchAt` render consumer, full `alight` + unit `kindled`,
  and row 44's live meat ramp. The Barrel fuse table is **not** available: already landed.

## 3. Recommendation

Dispatch **rank 1 alone**: one lane, one job, one writer. Ownership: `src/audio/route.rs:181-187`,
`src/audio/tests/throw_rows.rs` (four test bodies) and the row-80 wording lines in `PARITY.md`
(`:58`, `:143`, `:199`). No second writer, no worktree, no new symbol or name row, no sim change,
no asset, no capture and no `--snap-state`. Line-cap estimate: `route.rs` 272 to about 275 (already
over the 200-line cap at HEAD); `throw_rows.rs` 143 to about 155 (under the cap). Proof before any
completion claim: a pinned red-then-green log with only `route.rs` restored byte-identically for
red; an unpiped full gate log from the coordinator; and assertions that a Giant's `Throw` starts
exactly one voice, a Grenadier's starts two named rows at priority 3, and `Bow`, `BowDraw`, every
`Shot`, all other arms, emitter sizes, sim RNG and the golden digest are unchanged.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. HEAD is PR #184's tip on
  `fix/grenadier-throw-sound`; the brief says CI is running, so branch from freshly merged `main`
  after it lands. Never revert the HUD report edit, `crops/` or the briefs.
- One lane runs no gate: targeted tests only; the full gate and CI watch belong to the coordinator.
  Every CI mention carries its run URL.
- Only rank 1 is dispatch-ready. Rank 2 needs owner approval; rank 3 needs its own brief.
- Do not re-dispatch reports 22-26: boar-hit gain, name rows, routing/key fixes and Grenadier/Giant
  Throw all landed. Do not re-dispatch the Barrel fuse table (report 26 §4 is stale).
- Keep Spark, deflect, duck, full `alight`, WaterShock and rows 4/11/28/36/44/58/75/78 out of this
  dispatch. PARITY counts and buckets stay fixed; rank 1 changes only wording, not status or count.
- No gate, test suite, build or capture was run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-27.md`.
Summary: one bounded slice remains. PR #184 made a Giant's throw emit `Throw`, but
`src/audio/route.rs:181-187` plays two layers for every brush while `c3:7532` names only `throw`
for a Giant, so a thrown body plays an extra `grenade-pin`. Make the arm brush-conditional with a
fail-on-old test that compiles against `5871aad`. Report 26 §2 wrongly promised "one `throw` layer"
for the Giant, and its §4 "cheapest larger phase" (Barrel fuse) already landed.
