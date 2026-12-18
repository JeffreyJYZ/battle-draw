# 2026-12-18: flying-props pool decomposition (read-only)

Read-only audit of `docs/briefs/2026-12-18-flying-props-decomposition.md`. HEAD `2945aaf`, base `0feb841`. No production code, tests, PARITY, assets or briefs touched; wrote only this report. No gate/test/build run.

## 0. Bundle citations verified

- Peel fling `c3:11182` calls module 1075 `j` at `:102-118`: reach `radius*1.2` (`O=1.2`), speed `420` (`_`), `fling(o, l, h, _*(1-d/c))`. Damp in `step` `:251-277`: dry `max(0,1-4*dt)=0.933`, afloat `max(0,1-12*dt)=0.8`; spin `angle += (hypot/170)*12*dt` (`:267-268`). Pool at `:145-278` capacity `l=1024` (`:162`, `:212`).
- Hat knock `c3:11284-11312` (`At`): sets `hatless`, emits `HatOff`, spawns into `t.hats` at `:11299-11311`. Pool at `:2556-2609` capacity 256 default (`:2561`), ring buffer (`head`/`count`, `slot`). Draw `writeHats` at `:27135-27197`: gravity `g=900`, life `e>2` skip, 0.3 bounce (`0.3*(g*m-h)`), fade last 0.6 s (`(2-e)/0.6`). All citations check out.

## 1. Existing infra reuse (no new pool if possible)

- `battle/effects/pool.rs` `Pool<T,N>` is generic and reusable, but battle side is presentation-only (`Particles`, `Pops`); the bundle's `t.hats`/`t.peels` are sim-side (`World`) with analytic motion and are published to draw. So a sim-side pool is required; `Pool` can be reused for storage shape.
- `sim/explosion.rs::explode` already calls `terrain::mine_state::chain_arm` after the unit loop (`:198`); hat knock already sets `Unit::hatless` + `HatOff` (`:183-194`) but does not spawn a flying hat. Peel fling (`j`) is never called.
- `battle/effects/headgear.rs` already has hat art (`Gear` shapes, `hatless` gating) reusable for draw.
- `sim/snapshot_rebuild.rs` serializes `hatless` (`:81`); needs hat pool serialization added.
- `sim/terrain_peel.rs` only models float/splash, no velocity/spin state for Banana bodies.
- Conclusion: existing effect infra covers storage/draw patterns, but the flying-prop motion pool itself is new sim state; do not pretend an existing pool suffices.

## 2. Minimal first slice vs full

- Full shared pool (peels + hats): ~200-300 lines over 6-8 files (sim pool + step, explosion spawn, terrain peel velocity, snapshot rebuild, battle draw, editor stroke paths, headgear art reuse). Matches feasibility-31 §1.2.
- Minimal first slice: hat-only, ~120-160 lines over 5 files: sim hat pool (capacity 256) + analytic step, spawn in `explode`'s hat arm, snapshot serialize/deserialize, battle draw `writeHats` equivalent, capture verification. Reuses `hatless`/`HatOff`/headgear art, so smallest blast-radius and deterministic fail-on-old (blast knocks hat -> pool record; old code none). Peel-only is larger because Banana bodies need velocity/spin state. Recommend hat-only first.

## 3. Exact files/functions/line estimates

- `sim/world.rs`: add `hats: HatPool` field + init (~25 lines).
- `sim/explosion.rs`: spawn hat in existing hat arm `:183-194` (~15 lines).
- new `sim/hat_pool.rs` (or `flying_props.rs`): struct + `add`/`step`/`clear` analytic motion (~60 lines).
- `sim/snapshot_rebuild.rs`: serialize hats (~15 lines).
- `battle/effects/draw.rs` + new writer: `writeHats` equivalent (~40 lines).
- Tests: new `sim/hat_pool_tests.rs` or `battle/effects/hat_pool_tests.rs` (~120 lines), fail-on-old compiles against `0feb841` (new pool type) and reds on pool-record assertion.

## 4. Lane split (if parallelized)

- Lane A (sim): world field + hat_pool + step + snapshot.
- Lane B (battle): draw writer + headgear art reuse.
- Lane C (tests + capture verification, coordinator only for GUI).
- Repo rule: only one lane writes at a time (shared tree, `cargo test` compiles whole target); dispatch sequentially or with disjoint files but gate on merged tree. No worktree per lane.

## 5. Capture/render verification

- Capture must show hat arc, gravity, 0.3 bounce, fade last 0.6 s; agent cannot launch GUI, coordinator verifies. Rebuild before snap and check binary mtime (stale binary trap).

## 6. PARITY wording

- Keep 124 rows / 81/36/1/6 and buckets 23/10/4 = 37 unchanged in this audit. Row 58 records flying-hat pool deferred; implementation PR later records the hat arm as match or accepted divergence and updates counts then. No new row needed for this decomposition.

## 7. Risks/blockers/owner gates

- Snapshot/editor reconciliation (editor has no World); analytic motion determinism; shared-tree one-writer; cargo target 27 GiB; capture verification coordinator-only. No owner gate: accepted divergence, no blocked arm. Terrain stroke paths only needed for peel slice, not hat-only.

## 8. Factual errors found

- None in feasibility-31 §1.2 or report 29 §4/§131 beyond verified citations; line counts match. One wording nit: feasibility-31 calls "flying-hat pool `c3:11284-11312`" which is the `At` spawn function, not the pool (pool is `:2556-2609`); pool citation is correct separately. Counts/buckets unchanged.

Report path: `docs/reports/2026-12-18-flying-props-decomposition.md`. Summary: bundle citations verified; hat-only minimal slice (~120-160 lines, 5 files) recommended before full shared pool (~200-300 lines); existing effect infra covers storage/draw patterns but sim-side pool is new state; no factual errors beyond the spawn-vs-pool wording nit.