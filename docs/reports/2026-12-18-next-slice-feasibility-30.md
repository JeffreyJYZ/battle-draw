# 2026-12-18: thirtieth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-30.md`. One tree, no worktree. Static/source analysis only; no production file, test, data, PARITY, asset, brief or existing report edited; no gate, test, build, capture, GUI launch, commit, push, sleep or background shell. `c3` = `docs/research/assets/c3e6031.pretty.js`.

## 0. Factual checks

1. Brief lines 1-3 hold. `git log -1` = `162b62c fix: bridge ice crack and break sounds and drain per-step ice lists` on branch `fix/ice-crack-break-sound`; `git log -1 origin/main` = `971d88a` (#186); `git status --short` shows the HUD report edit and `crops/`, untouched. PR #187 landed the ice bridge and drain (`src/sim/ice_events.rs`, `terrain_ice_field.rs:189-195`, `terrain_hazards.rs:193`), confirming report 29 rank 1.
2. IceCrack/IceBreak are now live `Sfx` (`sfx.rs:89-96`) and routed (`catalog.rs:128-129`, `route.rs:234-241`), but still unnamed: no `Voice` variant, no `Id`, no `Gate`, and the arms use `plays_with(Preset::Splash,...)` (`route.rs:234-241`), so `Key::Event`/`Key::Preset`, not `Key::Voice`. The bundle rows exist and are unreferenced here: `c3:7304` `ice-crack v(0.2,2,4)`, `c3:7305` `ice-break v(0.4,2,8)`; `c3:7485-7488` folds gain/rate. So naming them is the last remaining name-row slice.
3. Brief line 13 leads re-verified: `rg -o 'Projectile \{' src --glob '*.rs' | wc -l` = 63; no `deflect`/`wild`/`flinchAt`; `Puff::ALL` = Dust/Splash/Steam/Trail (`battle/effects/kinds.rs:11-26`), so wall Spark needs a new kind+draw arm; WaterShock count stays the accepted deviation (`route/shock.rs:15-22`); row 28's ice-grip threshold stays separate.
4. PARITY counts hold: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; of the 37 differs-or-missing rows, 23 accepted divergence / 10 accepted by rule / 4 deliberate additions, Open none (`PARITY.md:9-18`).

## 1. Assessment

One bounded, code-reachable slice remains: name the `ice-crack` and `ice-break` voices with their bundle gate rows. It needs no new state, RNG, bank, preset family, gain/rate fold, sim path or digest: the sim already emits both sounds (`sim/ice_events.rs:19,29`), and only the route arms must switch from `plays_with` to `Named::new(Layer::new(Voice::IceCrack/IceBreak))` while preserving the existing gain/rate folds, exactly as Slip/Splash/Steam did. Everything else on the lead list (Spark, deflect, duck, full alight, flying props, WaterShock) is infrastructure or an accepted divergence.

## 2. Ranked next three candidate slices

### 1. Name ice-crack/ice-break voices (recommended)

- Bundle: `c3:7304` `ice-crack v(0.2,2,4)`, `c3:7305` `ice-break v(0.4,2,8)`; arms `c3:7485-7488` (IceCrack gain 1.2/0.8 vs 0.9/1.1, IceBreak `min(1.4,0.8+0.2n)` + `R(n)`); `c3:6529-6538`/`:6540-6560` emit them; `c3:11635-11636` bank indices 33/34.
- Production: `voice.rs` add `IceCrack`, `IceBreak` (preset Splash, not empty); `names.rs` add `Id::IceCrack`, `Id::IceBreak` (COUNT 39 -> 41), `Rows::ICE_CRACK` (0.2,2,4, default jitter 0.08, matching `club` `v(0.3,1,4)`), `Rows::ICE_BREAK` (0.4,2,8, 0.08), two `gated(..., None, false, false)` entries, and `Voice::gate()` arms; `route.rs:234-241` becomes `Named::new(Layer::new(Voice::IceCrack).gain(if size > 1.5 {1.2}else{0.8}).rate(if size > 1.5 {0.9}else{1.1})).route(who)` and `Named::new(Layer::new(Voice::IceBreak).gain((0.8+0.2*size).min(1.4)).rate(size_rate(size))).route(who)`. No sim/RNG/bank/digest change.
- Live change: ice sounds now start on their own gated names with priorities 4 and 8, volumes 0.2 and 0.4, with the bundle's 0.1 s max-window throttle; gain/rate folds, preset, delay, layer counts and sim paths unchanged.
- Tests: new `src/audio/tests/ice_name_row.rs` (~70 lines) mirroring `slip_name_row.rs`: two events, assert audible, 1 layer, `Key::Voice(_)`, preset Splash, gain/rate/delay, gate row (0.2,4,2,0.08) and (0.4,8,2,0.08), per_second None, empty false; plus a mixer test for priority/gain. Add `Voice::IceCrack`/`IceBreak` to nothing in coverage (coverage lists Sfx, already present).
- Fail-on-old: compiles against `162b62c`. On old code the arms are `plays_with`, so `layer.voice` is `None` and `expect` panics -> red; restoring the five production files byte-identically makes green.
- PARITY: wording only at rows 4, 52, 80. No status/count/bucket moves.

### 2. Derive WaterShock layer count from magnitude (bounded, owner-blocked)

- Bundle `c3:7467-7482`: `t = min(8, 3 + floor(n/8))`. Port `route/shock.rs:45-58` derives 3..=8 from the ring draw. Rewrite `water_shock(size, random)` with `(3 + (size/8.0) as usize).clamp(3,8)`, Park-Miller seed from `random`; update `tests/shock.rs:19-47,53-70`, `tests/shock_emit.rs:78-83`, `route/layer.rs:190-196`, `tests/params.rs:136`.
- Fail-on-old: compiles against `162b62c` if tests drive `Event::route(Who::NONE, size, random, 0.0)` and assert layer count. Blocker: overrides an accepted choice and shares `route.rs` with rank 1; needs owner's word.

### 3. Wall ricochet Spark (larger)

- Needs new `Puff` kind + draw arm (Puff::ALL = Dust/Splash/Steam/Trail, `battle/effects/kinds.rs:11-26`), wall ricochet path. New kind, render channel, capture. ~200-300 lines, 6-8 files. Needs its own brief.

## 3. Recommendation

Dispatch rank 1 alone: one lane, one job, one writer. Ownership: `src/audio/voice.rs`, `src/audio/names.rs`, `src/audio/route.rs` (arms 234-241 only), new `src/audio/tests/ice_name_row.rs`. No second writer, no worktree, no sim, no `route.rs` beyond those two arms, no names.rs beyond the ice entries, no RNG/bank/capture. Line caps: `voice.rs` 138 -> 140, `names.rs` 524 -> ~560 (already over the 200 cap; repo allows large files here), `route.rs` 280 -> 282. Proof: pinned red-then-green with the three production files restored byte-identically, an unpiped gate log from the coordinator, and assertions that IceCrack/IceBreak route to `Key::Voice(_)` on their rows, gain/rate/delay folds unchanged, no voice empty, no sim/RNG/digest movement.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. HEAD is PR #187 tip `162b62c`, not yet merged to main (`971d88a`); branch from freshly merged main after #187 lands. Never revert the HUD report edit, `crops/` or briefs.
- One lane runs no gate: targeted tests only; full gate, digest check and CI watch belong to the coordinator. Every CI mention carries its run URL.
- Only rank 1 is dispatch-ready. Rank 2 serializes after rank 1 (shares `route.rs`); rank 3 needs owner's word. Do not parallelize `route.rs` writers.
- Cheapest larger phase if rank 1 is declined: flying-props pool (report 29 section 4): `sim/world.rs`, `sim/explosion.rs`, new peel step beside `sim/terrain_peel.rs`, `battle/effects/{pool,draw}.rs`, `sim/snapshot_rebuild.rs`, editor paths; 200-300 lines over 6-8 files plus a render channel and capture; needs its own brief. Spark, deflect, duck, full alight, live meat ramp, placement chime stay deferred.
- Keep rows 4/11/28/36/44/58/75/78, Spark, deflect, duck, full alight, flying props, WaterShock out of this dispatch. PARITY counts and buckets stay fixed; rank 1 changes wording only. No gate, test, build or capture run in this audit.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-30.md`.
Summary: one bounded slice remains. IceCrack and IceBreak already sound (`sim/ice_events.rs`) but are unnamed: `route.rs:234-241` still uses `plays_with(Preset::Splash,...)` with `Key::Event`/`Key::Preset`, while the bundle gives them own rows `ice-crack v(0.2,2,4)` and `ice-break v(0.4,2,8)` (`c3:7304-7305`). Name them as `Voice::IceCrack`/`IceBreak` (preset Splash) following the Slip pattern, preserving gain/rate folds, with a fail-on-old test compiling against `162b62c`. WaterShock stays owner-blocked and flying-props the cheapest larger phase.