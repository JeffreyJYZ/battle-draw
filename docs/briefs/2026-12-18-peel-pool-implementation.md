# Peel pool implementation

Implement the peel pool slice pinned by `docs/reports/2026-12-18-peel-fling-recipe.md`, `docs/reports/2026-12-18-peel-fling-collision-audit.md`, `docs/reports/2026-12-18-peel-pool-population-audit.md`, `docs/reports/2026-12-18-peel-pool-mapping-audit.md`, and `docs/reports/2026-12-18-peel-pool-paint-integration.md`.

## Critical verification first

- Read the actual bundle `docs/research/assets/c3e6031.pretty.js` directly with `read` line ranges (never `sed`/`grep`): confirm module 1076 pool formulas, paint grid (`paintPeels` `c3:6991-7015, 9577, 9643`), collision caller `c3:46-99`, fling `j` `c3:102-118` + call `c3:11180-11182`, clear `c3:7084`, draw `writePeels` `c3:26945-26963`. Prior reports fixed conflicting constants (`6 + radius`, y=1; deep threshold `0.75`; blast flings only, eraser/clear separate); verify yourself and flag any remaining factual error.
- Production base `f1c621c` (duck eye-close PR may land first; use freshly merged main). Verify `spawn_terrain` stroke data (`spawn.rs:340-363`), `battle_setup::new_normal` order (`spawn_terrain` then `rebuild_water`), terrain_peel afloat/splash overlap, editor/snapshot paths, current composite shape/shader support for a Peel shape (prior audit says none exists; verify visuals shape enum/shader and minimal exact way to draw Peel sprites 16×16 at extrapolated position/angle + afloat extra 20; reusing existing terrain Banana/Peel visual path if one exists is preferable to inventing). Decide and document how to avoid double afloat splash between pool entries and terrain_peel; if a design decision cannot be resolved from bundle/source, stop and report exact blocker rather than guessing.
- Scope is large (~470 lines across many files per paint-integration audit). Keep one job; do all edits in one tree, extract modules/helpers to keep every changed/new source/test file <=200 lines (move test registration into module file or compress without deleting content; report pre-existing over-cap growth accurately). If work must split across turns, stop at a coherent compiling/tested checkpoint and report remaining exact blocker.

## Scope

- New `src/sim/peel_pool.rs` (<=200): capacity 1024, fields x,y,vx,vy,angle,cool,afloat,alive,high,free,count,dropped; `add`/`paint` grid (rows 34.64, cols 40, jitter `0.3*(2*d-1)`, crowded squared <256 radius 16, capacity drop, golden-ratio `dropped` persists across clear)/`erase`/`clear`/`kick`/`fling`/`step` dry damp 0.933 / afloat 0.8, spin `(hypot/170)*12*dt`, clamp bounds, solid stop, speed<5 stop; `apply` collision (skip afloat/cool>0; query units `6 + radius`, speed gate 20, kick cool 0.6 with `0.6*rng.signed()` bundle draw order, stun 0.9, break per peel; gates hp/z/vz/leaping/climb/prop/aquatic verified), afloat transition water depth 0.75 not frozen + splash puff/sound size 0.35 and leaving reset.
- Wiring: `src/sim/mod.rs`, `src/sim/world.rs` field/init, `src/sim/battle_setup.rs` populate from Banana stroke endpoints after `rebuild_water` (or exact verified equivalent), `src/sim/explosion.rs` fling within radius*1.2 speed 420*(1-d/c), `src/sim/terrain_hazards.rs` call pool apply in correct tick order, `src/sim/terrain_peel.rs` avoid double splash as verified, `src/sim/snapshot.rs`/`snapshot_rebuild.rs` SnapPeel roundtrip, `src/battle/effects/state.rs` clone, `src/battle/effects/draw.rs` + new `peels.rs` writer (<=200) with extrapolation/angle/afloat extra 20 and Peel shape support, editor clear/restart if needed.
- Accepted divergences/out of scope: do not implement oil ignite, full alight, WaterShock, editor peel preview if deferred. Existing terrain Banana bodies remain for slip/terrain physics. Do not invent new art; reuse existing Peel/Banana shape if present or add minimal exact shape matching bundle.
- Golden digest: collision kick consumes `rng.signed()`; measure exact deterministic before/after; re-record only with dated attribution/measured need if scenarios trigger it; never relax assertions. Update affected snapshot/existing tests without relaxing.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep`/`find`), `read` for files/bundle line ranges, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep loops, no `agent-desktop`, no GUI launch/probes.
- Run every shell command foreground only; never start a background shell for fmt/check/tests/fail-on-old.
- Scope every `rg`/`fd` to explicit paths; use direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- Run `cargo fmt` and `cargo fmt --check` foreground; clean formatting.
- Do not touch existing reports/briefs, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-peel-pool.md`.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. Coordinator runs gates in main session.

## Deliverable

1. Production fix for pool, paint population, fling, step/apply/collision, afloat splash, snapshot, draw (and shape support), clear/erase; exact citations; no unrelated changes.
2. Deterministic tests (<=200 files) covering paint grid spawn positions/count/cap/crowded/dropped angles, erase/clear/free reuse/dropped persists, dry/afloat damp, spin/clamp/solid stop, blast fling reach/vector/zero-dist, collision thresholds/kick/stun/cooldown/first-hit, afloat entry/leave splash, snapshot roundtrip, draw extrapolation/extra if testable; existing tests green without relaxation.
3. Executed fail-on-old proof against pre-change base: temporarily restore old production behavior, run targeted test(s), capture exact failing output, restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` row 58 wording only; counts script-checked 124 rows, 81/36/1/6, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-peel-pool.md` with production summary, bundle lines, foreground tests, fail-on-old evidence, RNG/golden finding, snapshot/capture note (coordinator only), PARITY counts, exact line caps (`wc -l`), full gate left coordinator. List all changed files.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
