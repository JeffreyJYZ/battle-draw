# 2026-12-18: thirty-first residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-31.md`. One tree, no worktree. Static/source analysis only; no production file, test, data, PARITY, asset, brief or existing report edited; no gate, test, build, capture, GUI launch, commit, push, sleep or background shell. `c3` = `docs/research/assets/c3e6031.pretty.js`. HEAD `55a89b0` (docs) over working tree with PR #188 (ice voice names) mid-edit: `src/audio.rs`, `names.rs`, `route.rs`, `voice.rs`, `src/audio/tests/ice_name_row.rs` modified/untracked; base on committed main `d4ad9e4`.

## 0. Factual checks

1. Brief lines 1-4 hold. `git status --short` shows PR #188's audio edits plus the HUD report edit and `crops/`; none touched by this audit.
2. Ice voice names is landing now: `names.rs` COUNT already 41 with `Id::IceCrack`/`Id::IceBreak` (`names.rs:54,98-99,541-542`), `voice.rs` has `IceCrack`/`IceBreak` (verified via grep), `route.rs` arms at 234-241 still `plays_with` pending switch to `Named::new`. So the one bounded slice from report 30 is in flight, not remaining.
3. Brief audit of bounded slices beyond ice names: `rg -o 'Projectile \{' src --glob '*.rs'` = 63; no `deflect`/`wild`/`flinchAt` field in `src`; `Puff::ALL` = Dust/Splash/Steam/Trail (`battle/effects/kinds.rs:11-26`); WaterShock count stays accepted deviation (`route/shock.rs:15-22`); row 28 ice-grip threshold separate. No other single-field/bool/gate-row slice found. Confirmed: no bounded slice remains beyond ice voice names.
4. PARITY counts hold: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; of 37 differs-or-missing, 23 accepted divergence / 10 accepted by rule / 4 deliberate additions, Open none (`PARITY.md:9-18`).
5. Minor drift vs feasibility-30 wording: `names.rs` is 546 lines (report said 524), `route.rs` 284 (said 280), `voice.rs` 141 (said 138). No impact; line cites in report 30 (54, 234-241, 524->560) otherwise match.

## 1. Ranked larger phases

### 1. Wall ricochet Spark (recommended cheapest)
- Bundle: `c3:11244-11265` `at` adds one `Puff::Spark` at the wall-ricochet impact point (angle `d`, size 0.8) plus oil ignite roll; `st` emits `Block` sound then the spark. Kind table `c3:11758` Spark = 5; draw pass `c3:27034` maps Spark to r = 0.22 (`c3:27041`). Spark is a star, not the Smoke sprite.
- Production: `battle/effects/kinds.rs` add `Spark` variant + `life()` (bundle 0.22? verify) + `rgba()` (yellow); `puff_quads` match arm in `battle/effects/draw.rs:82-106` needs a star writer; `sim/dust.rs` `DustKind` needs `Spark` (or a new request); `sim/projectile_step.rs:70-80` ricochet branch emits the request at `to`. No new pool; reuses the existing Dust ring + effects spawn. ~120-160 lines over 5-6 files.
- Tests: new `battle/effects/spark_tests.rs` or `puff_tests.rs` case: ricochet raises one Spark request at impact x/y with angle; old code raises none. Fail-on-old compiles against `d4ad9e4` because request kind is new; red on the new assertion.
- Render/capture: needs a capture to confirm star shape and colour; agent cannot launch GUI, so coordinator verifies.
- Risks: star geometry primitive may need a new helper; oil ignite arm is inert (no oil field) and stays deferred. No owner gate.

### 2. Shared flying-props pool (peels + hats)
- Bundle: blast-flung peels `c3:11182`, module 1075 `j` at `:102-118` (reach `radius*1.2`, speed 420, damp 0.933 dry / 0.8 afloat, spin `speed/170*12`); pool `:160-277` capacity 1024; flying-hat pool `c3:11284-11312`, pool `:2556-2609` capacity 256, draw `:27135-27193` (gravity 900, 2 s life, 0.3 bounce, fade last 0.6 s). Both share one missing infra: a sim effect pool published to a battle-side draw with analytic motion.
- Production: `sim/world.rs` or new pool, `sim/explosion.rs` fling call after `chain_arm`, new peel step beside `terrain_peel.rs`, `battle/effects/{pool,draw,spawn,state}.rs`, `sim/snapshot_rebuild.rs`, editor stroke paths, `battle/effects/headgear.rs` art reuse. ~200-300 lines over 6-8 files plus render channel and capture. Needs its own brief.
- Tests: fail-on-old needs a pool record assertion; old code creates none.
- Risks: largest surface; snapshot/editor reconciliation; capture mandatory. No owner gate (accepted divergence).

### 3. Dragon/Giant deflect
- Bundle: `c3:1448`, `:21361` `deflects: true`; `c3:3501` `at` returns whether a bullet is deflected (skip hit when deflects). Port has no `deflect` field anywhere in `src`.
- Production: `sim/defs.rs`/`unit.rs` add `deflects` bool for Dragon/Giant; `projectile_hit.rs` skip/ricochet path. Size unknown; needs bundle read of `at` and `st` full bodies. Likely ~60-120 lines. No owner gate.

### 4. flinchAt / duck
- Bundle: `c3:11234` sets `flinchAt = time` on morale suppression (`tt`); consumer `c3:24201-24203` (0.61 s window) plus duck animation. Port has no `flinchAt` field.
- Production: `sim/unit.rs` add `flinchAt: f32`; `morale.rs`/`damage.rs` set it; `step_move.rs` duck goal. Plus render. ~80-140 lines. No owner gate.

### 5. Full alight (projectile alight + unit kindled)
- Bundle: `c3:1986` sets projectile `alight = 1` on Flamethrower flame; `c3:22397` copies `u.kindled` on Archer arrow; consumers push/ignite/damage-halving (`:3644-3661`), arrow ignite (`:3863`), oil ignite (`:3913`), stuck-arrow flame (`:28130`); `kindled` unit byte (`:11069`, `:21957`).
- Production: `sim/projectile.rs` add `alight: bool` (~8 literals, easy) AND `sim/unit.rs` add `kindled: bool` distinct from `burning`, plus renderer stuck-arrow flame. Cross-cutting; ~120-200 lines. No owner gate but accepted divergence.

### 6. WaterShock layer count from magnitude (owner-blocked)
- Bundle: `c3:7467-7482` `t = min(8, 3 + floor(n/8))`. Port `route/shock.rs:45-58` derives 3..=8 from ring draw; `route/shock.rs:15-22` records deviation. Overriding an accepted choice needs owner's word; shares `route.rs` with audio work. ~30 lines + tests.

## 2. Recommendation

Dispatch wall ricochet Spark next (cheapest larger phase, single emit site, no new pool, no owner gate): one lane, disjoint files `battle/effects/kinds.rs`, `battle/effects/draw.rs` (or a new star writer), `sim/dust.rs`, `sim/projectile_step.rs` ricochet branch, plus a test file. Line cap ~120-160. Proof: ricochet raises one Spark request at impact with angle d; old code raises none; capture confirms star shape/colour. If spark star geometry proves too large, fall back to flying-props pool as the next, which needs its own brief and a render channel.

## 3. Facts coordinator must know

- No bounded slice remains after PR #188; every remaining item is infrastructure or an accepted divergence. Do not expect another one-line slice.
- WaterShock stays owner-blocked; do not dispatch without explicit word.
- Full alight, Dragon/Giant deflect and flinchAt/duck need bundle reads before sizing; estimates above are rough.
- Wall Spark needs a capture (coordinator only; agents must not launch GUI).
- Flying-props pool and wall Spark share no files, so they could run in parallel only if both dispatched; but spark first is cheaper and lower risk.
- PARITY stays 81/36/1/6 and buckets 23/10/4; all candidates are wording-only there.

## 4. Factual error found in feasibility-30

feasibility-30's section 2 ranks flying-props pool as "cheapest larger phase" and omits wall ricochet Spark, which is smaller in code (~120-160 vs 200-300 lines) and has a single emit site. Spark should rank first. Otherwise feasibility-30's facts hold (ice bridge landed, counts, WaterShock owner-blocked). Minor line-count drift noted in 0.5 above.
