# Peel pool finish: cleanups, draw, integration tests, fail-on-old

Take over the uncommitted peel pool work in `/Users/jyz/dev/apps/battle-draw` (branch `fix/peel-pool`, base `f1c621c`; files already on disk: `src/sim/peel_pool*.rs`, `src/battle/effects/peels.rs`, wiring). Prior lane left defects; fix them without reverting good work.

## Required work

1. **Restore `src/sim/mod.rs` scope**: current diff reorders ~20 unrelated test modules (114-line diff). Reset mod.rs to HEAD content and add only the three peel module declarations (`pub mod peel_pool; pub mod peel_pool_consts; pub mod peel_pool_runtime;`, 3 lines -> 200). Register `peel_pool_tests` inside `src/sim/peel_pool.rs` via `#[cfg(test)] #[path = "peel_pool_tests.rs"] mod tests;` (peel_pool.rs 194 -> ~197 <=200). Keep no unrelated edits.
2. **Fix draw writer** `src/battle/effects/peels.rs` (<=200) against bundle `docs/research/assets/c3e6031.pretty.js` `writePeels` (`c3:26945-26963`) read directly with `read` tool: extrapolate `x + vx*H*e`, `y + vy*H*e` using existing renderer frame fraction/time fields if present (verify how other effects extrapolate; if no such state exists, record exact accepted divergence in report + PARITY, don't invent wrong fields); angle normalized mod 2π; bundle shape Peel 16×16 colour white, `extra = angle + (afloat ? 20 : 0)` in correct units (verify shader/shape convention; current `20.0.to_radians()` is likely wrong) ; iterate live peels correctly (ring `count`/slot order, not dead slots). Minimal quad/polygon geometry is an accepted divergence if exact shape 49 absent; record honestly. Keep `draw.rs` call intact.
3. **Tests** (new/extended <=200 modules, register without growing mod.rs): cover production behavior end-to-end not just pool struct: paint grid/stroke multi-point positions/count/radius/crowded/capacity/dropped angle persistence/clear high reset/free reuse/erase; step dry/afloat damp, spin, clamp, solid stop, speed<5 stop; collision apply kick cool 0.6 + `0.6*rng.signed()` exact draw/sign + stun 0.9 + first-hit break + afloat/cool/speed/airborne/prop gates; afloat entry/leave splash size 0.35 + sound; blast fling reach radius*1.2 + velocity 420*(1-d/c); snapshot SnapPeel roundtrip; draw extrapolation/extra/white colour if testable. Use production functions (`peel_pool_entry`, `explosion::explode`, `terrain_hazards`, `battle_setup` paint path if callable).
4. **Fail-on-old proof**: temporarily disable production peel behavior (e.g. remove `apply` call in `terrain_hazards.rs` and/or `fling_all` in `explosion.rs`), run targeted new integration test(s), capture exact failing output, restore production byte-identically with checksum before/after. Write exact evidence in report.
5. **Golden/determinism**: run foreground `cargo test --lib determinism`; measure digest before/after if kick RNG enters scenarios; if moved, re-record with dated attribution/measured need in determinism test + report, never relax assertions. State exact observed digest/test result.
6. **Report**: update `docs/reports/2026-12-18-peel-pool.md` with exact `wc -l` for every changed/new file, exact test names/count/results, fail-on-old evidence, golden result, draw divergence, exhaustive changed-files list (remove stale `peels.rs 31`). Note `world.rs` pre-existing over-cap 255 -> 259 (minimal field/init) and any other pre-existing over-cap growth; all other changed/new <=200.

## Rules

- Foreground only; no background shell, no full gate/`scripts/gate.sh`, no commits/pushes/tags/PRs, one tree no worktree.
- `rg` not `grep`/`find`, `read` for files/bundle line ranges (never `sed -n`), no `python3`, no `|| true`/bare `true`, no `echo` separators, no sleep loops, no GUI launch/probes.
- Scope `rg`/`fd` to explicit paths; use direct path/`--no-ignore` for gitignored `docs/research/`; never modify it.
- `cargo fmt` + `cargo fmt --check` foreground.
- Do not touch existing reports/briefs, HUD report, or crops.
- Finish with exact summary and changed-file list.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
