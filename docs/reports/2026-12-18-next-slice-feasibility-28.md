# 2026-12-18: twenty-eighth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-28.md`. One tree, no worktree.
Static/source analysis only: no files edited, no gate, test, build, capture, GUI launch, commit,
push, sleep or background shell. `c3` = `docs/research/assets/c3e6031.pretty.js`.

## 0. Factual checks and errors found

1. Brief line 3 checks out. `git log -1` is `708ff24 fix: Giant Throw starts only the throw layer`.
   `git status --short` shows the HUD report edit, `crops/` and the new brief; none was touched.
2. PR #185 completed report 27's rank 1. `src/audio/route.rs:182-193` builds `GrenadePin` only for a
   Grenadier and gives every other brush, including Giant, the single `throw` layer, matching
   `c3:7532`. Brief line 11 is satisfied. Report 27's §2 and §3 are superseded, not wrong at its own
   HEAD. Its §4 site/branch wording was already corrected by
   `docs/reports/2026-12-18-giant-throw-single-layer.md` §0(1).
3. **New correctness finding, and a factual error in reports 24-27.** Those reports classify `slip`
   as "no `Sfx` emitted" and file it with absent or accepted names (report 24 line 38, report 25
   line 26, report 26 §1, report 27 §0(5)). That is wrong. The peel-slip path is live in this port
   (`src/sim/terrain_hazards.rs:174-177` calls `specials_apply::peel_slip` at
   `src/sim/specials_split.rs:111-115`), and the bundle names its slip sound at `c3:7220`
   `slip: v(0.25, 2, 5, 0.1)` and `c3:7679-7680` `case f.d.Slip: return [l("slip")]`, emitted at
   `c3:94` with magnitude 1. The port carries `Event::Slip` (`catalog.rs:51`) and the route arm
   (`route.rs:254`), but no `Sfx` variant maps to it, so the live event is completely silent. Its bank
   has one sample (`AUDIO.md:77`), so the mismatch is audible.
4. Brief line 13 leads re-verified: `rg -o 'Projectile \{' src --glob '*.rs' | wc -l` is 63; `rg
   'deflect|wild|flinchAt' src --glob '*.rs'` returns nothing; `Puff::ALL` holds only Dust, Splash,
   Steam and Trail (`src/battle/effects/kinds.rs:11-26`). Wall Spark, deflect and duck each need new
   state or a new render channel.
5. PARITY and brief line 28 hold: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; buckets
   23 accepted divergence / 10 by the rule / 4 additions, Open none (`PARITY.md:11-18,22,48,52-58`).
   `names.rs:54` has `COUNT = 38`; 38 `gated(...)` calls plus one helper definition explain the 39.
6. `AUDIO.md` §3-6 is a stale 2026-12-07 snapshot (seven `Sfx`, no placement chime). Reports 22-27
   cite it only for bank contents, still valid; do not treat its inventory as current.

## 1. Assessment

Audio name rows, direct-arm gain/rate/delay folds, presets, routing and limiter keys are exhausted:
38 gated names (`names.rs:387-464`) and every reachable switch arm were audited in reports 22-27 and
landed in PR #179-#185. No new literal or name-row defect exists. One new bounded, code-reachable
slice remains, the silent slip event above. It needs no new state, preset, RNG draw, bank or render
channel; the one behaviour change is a speed gate that already has its input at the call site.
WaterShock's count is bounded to change but overrides a recorded accepted choice. Everything else on
the brief's lead list is a larger phase or an accepted divergence row.

## 2. Ranked next three candidate slices

### 1. Give the live peel slip its bundle sound and speed gate (recommended)

- Bundle: `c3:7220` `slip: v(0.25, 2, 5, 0.1)`; `c3:7679-7680` names `slip` with default gain and
  rate; `c3:38` sets the speed constant `v = 20`; `c3:88-95` skips a body below `v`, uses reach
  `peelRadius + bodyRadius` (`:90-91`), kicks the peel and emits `Slip` at magnitude 1 with the
  victim's type (`:92-94`), and breaks after one body per peel (`:95`); `c3:66` skips a peel with a
  positive `cool`.
- Production: `catalog.rs:51` (`Event::Slip`) and `route.rs:254` (`Slip => self.plays(Preset::Voice)`,
  grunt representative `0.055/3/1/0.08` at `presets.rs:161`) already exist. `sfx.rs:10-85` has no
  `Slip` variant, so nothing reaches the arm. Emitter site: `terrain_hazards.rs:174-177` calls
  `peel_slip` with no gate and no sound; `speed` is already computed at `:161`.
- Change: add `Sfx::Slip` (`sfx.rs` after `:84`) and map it in `catalog.rs` after `:126`; add
  `Voice::Slip` (`voice.rs:82`), map `Slip => Preset::Voice` at `:97`, keep it out of `empty()`
  (`:120-135`); in `names.rs` raise `COUNT` to 39 (`:54`), add `Id::Slip` (`:96`), `Rows::SLIP` with
  volume 0.25 / priority 5 / window 2 / jitter 0.1 (after `:374`), one `gated(Rows::SLIP, None,
  false, false)` (after `:463`) and one `Slip => Id::Slip` arm (after `:504`); change `route.rs:254`
  to a named `Voice::Slip` layer; at `terrain_hazards.rs:174` gate on `on_banana && speed >= 20.0`
  and emit `Sfx::Slip` at 1.0. Add `Sfx::Slip` to the two `coverage.rs` lists (`:190-222`) and one
  test module after `audio.rs:484`. Do not spend an RNG draw or add the peel's `0.6*rng.signed()`
  jitter; that belongs to the larger motion phase.
- Live change: a body moving at 20 px/s or more on a dry banana peel starts one named `slip` layer at
  priority 5, volume 0.25 and jitter 0.1 instead of silence, while a stationary body no longer takes
  a 0.9 stun and a velocity reversal every tick. `Preset::Voice`, emitter magnitude 1, every other
  arm, all RNG draws and all other sim paths stay unchanged. The golden trajectory digest will move
  because the kick no longer fires below the gate; record the new digest in the implementation report.
- Tests: new `src/audio/tests/slip_name_row.rs` drives `Event::Slip.route(Who::NONE, 1.0, 0.0, 0.0)`
  and asserts a named voice, priority 5, gain inside `0.25*[0.85,1.15]` and `Preset::Voice`; a new
  sim test file drives `terrain_hazards::apply` with one body at speed 25 on a dry peel and asserts
  one ring sound whose `kind_name()` is `Slip`, plus a speed-0 control with no sound and no stun.
  Keep `specials_apply_tests.rs:93-96` intact; that file is 190 lines, so the new sim test needs its
  own file under the 200-line cap.
- Fail-on-old: **compiles against `708ff24`.** Tests name no new symbol: use `Event::Slip`,
  `voice.is_some()`, `matches!(key, Key::Voice(_))`, `Voice::preset()` and `kind_name()`. On old code
  the route is unnamed at priority 1 / gain 0.055 and the sim emits no `Slip`, so only the new
  assertions go red; the Cough/Voice control and the existing peel-slip test stay green. Red restores
  the eight production files byte-identically.
- PARITY: wording only at row 28 (`c3:17086-17094` slip-threshold note) and row 58 ("unit-on-peel
  slip pass is already live") to record the sound and the `v = 20` gate. No status, count or bucket
  moves.

### 2. Derive WaterShock's layer count from magnitude (bounded, needs owner approval)

- Bundle `c3:7467-7482`: `t = min(8, 3 + floor(n / 8))` with `n = size`. Port `route/shock.rs:45-58`
  derives 3..=8 from the ring draw that `route.rs:206` passes as `random`.
- Code: `water_shock(size, random)`, count `(3 + (size / 8.0) as usize).clamp(3, 8)`, Park-Miller
  seed from `random`. Rewrite `tests/shock.rs:19-47,53-70`, `tests/shock_emit.rs:78-83`,
  `route/layer.rs:190-196`, `tests/params.rs:136`; fail-on-old drives `Event::route` and asserts count.
- Blocker: `route/shock.rs:15-22` records this as a deliberate deviation because the emitter's 6..40
  magnitude would make almost every pond three layers. It overrides an accepted choice and shares
  `route.rs` with rank 1, so it needs the owner's word and must be serialized.

### 3. Cheapest larger phase: the shared flying-props pool (not a bounded slice)

- `docs/reports/2026-12-16-row58-residuals-feasibility.md` §2-3: blast-flung peels (`c3:11182`,
  module 1075 `:102-118`, reach `radius * 1.2`, speed 420) and the physical flying-hat pool
  (`c3:11284-11312`, `:2556-2609`, `:27135-27193`) need the same missing sim-to-battle effect pool.
- Files: `src/sim/world.rs`, `src/sim/explosion.rs`, a new peel step beside
  `src/sim/terrain_peel.rs`, `src/battle/effects/{pool,draw}.rs`, `src/sim/snapshot_rebuild.rs` and
  editor stroke paths. Estimate 200-300 lines across 6-8 files plus a render channel and a capture;
  it needs its own brief. Other larger leads stay deferred: wall Spark (`kinds.rs:11-26`, no Spark
  kind or draw arm), deflect on 63 `Projectile` literals, a `flinchAt` render consumer, the full
  projectile `alight` bool and arrow kindled arm, and the placement chime (`sfx.rs:36-37` still has
  no emitter, but units are placed in `battle_setup.rs:25-28` with no editor-side sound ring, so this
  is infrastructure, not a literal fix). The Barrel fuse table already landed and is not available:
  `src/sim/barrel_state.rs` exists and `PARITY.md:121` records it.

## 3. Recommendation

Dispatch **rank 1 alone**: one lane, one job, one writer. Ownership: `src/audio/{sfx,catalog,voice,names,route}.rs`
(`route.rs:254`), `src/sim/terrain_hazards.rs:174-177`, `src/audio/tests/coverage.rs`, two new test
files, one `mod` after `src/audio.rs:484`, and two PARITY wording lines. No second writer, no
worktree, no `specials_split.rs`, RNG, preset, bank, capture or `--snap-state`. Line cap: `names.rs`
513 to 521, `voice.rs` 136 to 138, `sfx.rs` 85 to 87, `catalog.rs` 129 to 130, `route.rs` 278 to 279,
`terrain_hazards.rs` 191 to 194, `coverage.rs` 251 to 253, `audio.rs` 484 to 487 (last three already
over), new tests about 45 and 50 lines. Proof: pinned red-then-green with eight files restored
byte-identically, an unpiped gate log from the coordinator, and assertions that a fast body starts
one named `slip` layer at priority 5, a still body none and no stun, other `Preset::Voice` callers
unchanged, no RNG spent, and the new digest recorded.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. HEAD is PR #185's tip; the brief says CI
  is running, so branch from freshly merged `main` after it lands. Never revert the HUD report edit,
  `crops/` or the briefs.
- One lane runs no gate: targeted tests only. The full gate, digest update and CI watch belong to the
  coordinator. Every CI mention carries its run URL.
- Rank 1 changes sim behaviour through a speed gate, so the golden digest must be recomputed and
  recorded, not relaxed. The bundle also breaks after one slipped body per peel and skips peels with
  a positive `cool`; the port models neither, and both stay deferred with the flying-props phase.
- Only rank 1 is dispatch-ready. Rank 2 needs owner approval; rank 3 needs its own brief.
- Do not re-dispatch reports 22-27 or the Barrel fuse table: all landed through PR #179-#185.
- Keep Spark, deflect, duck, full `alight`, placement chime, WaterShock and rows 4/11/28/36/44/58/75/
  78 out of this dispatch. PARITY counts and buckets stay fixed; rank 1 changes wording only.
- No gate, test suite, build or capture was run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-28.md`.
Summary: one bounded slice remains and it is new. Reports 24-27 wrongly called `slip` absent: the
peel-slip path is live (`terrain_hazards.rs:174-177`) while the bundle names `slip` at `c3:7220` and
`:7680`, but no `Sfx` reaches `Event::Slip`, so the event is silent. Add the bridge and the bundle's
`v = 20` speed gate with a fail-on-old test that compiles against `708ff24`. Report 27's rank 1
landed as PR #185; WaterShock stays owner-blocked and the flying-props pool stays the cheapest larger
phase.
