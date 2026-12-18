# Peel pool population concrete mapping audit

Read-only follow-up to `docs/reports/2026-12-18-peel-pool-population-audit.md` section 3/7. Decide whether the peel pool implementation has a concrete deterministic production population mapping now, or is blocked on missing stroke history.

## Required findings

- Inspect production terrain storage/painting on merged base `f1c621c`: `sim/terrain.rs`, `sim/terrain_cells.rs`, `sim/terrain_*.rs`, stroke/paint paths, Banana brush handling (`TerrainKind::Banana`), terrain contour/edge points, editor save/load and snapshot/rebuild. Determine exactly what Banana data production retains today (cells with coordinates/kind/float/edges, etc.) and whether bundle `paint(t,e,n,o,r,l)` grid points can be reconstructed deterministically from it at map load and editor paint time.
- Read bundle `docs/research/assets/c3e6031.pretty.js` directly with `read` line ranges around all `paint` call sites (terrain brush 26 Banana and editor/level load/clear/erase) to map exact invocation inputs (`t,e,n,o,r,l`) and semantics of `crowded`/`l(pos)` predicate; verify coordinates/grid formula/capacity and how brush stroke sampling produces candidate points. Identify whether production terrain cells preserve stroke capsule/segment geometry or only raster cells; if only cells, state exactly what information is lost and whether a deterministic equivalent can still be derived (e.g. cells' centers as paint candidates, or store new stroke history at paint time).
- If a concrete mapping exists, give exact file/function edits, data structures (new stroke list? pool populated at paint/load?), snapshot/editor reconciliation, line estimates, tests/fail-on-old against `f1c621c`, golden digest/RNG impact, and pull comparison against bundle outputs. If no exact mapping exists without capturing new stroke data, say so plainly and rank minimal acceptable design choices with owner-gate notes (do not invent silent divergence).
- Also verify untouched questions from population audit: `afloat` deep water threshold mapping `m.d=1.5` vs production `DEEP_LEVEL=0.75`, draw Peel shape art path in production, blast erase call site `c3:6992-7017` (what is erased/when), level clear `c3:7084`, pool integration with existing terrain_peel afloat/splash to avoid double splash; list blockers/factual errors in reports.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base committed main `f1c621c`.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-peel-pool-mapping-audit.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files/bundle ranges, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep loops, no blocked `du`/`find`.
- Scope every `rg`/`fd` to explicit paths under this repo; direct path or `--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell.

## Deliverable

Write `docs/reports/2026-12-18-peel-pool-mapping-audit.md` (<=150 lines) with exact bundle/production citations, concrete mapping or plain blocker, edit recipe if bounded, tests/fail-on-old/golden/capture plan, design choices/owner gates. Finish with report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
