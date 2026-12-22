# Final sweep: snapshot/world index mismatch for hit flash and squash

Fix finding 3 of `docs/reports/2026-12-22-final-defect-sweep-main.md` on branch `fix/final-sweep-snapshot-index`, cut from current main content after formation/cavalry sweep fixes (one tree, no worktree). Verify the current source yourself: `src/sim/snapshot_rebuild.rs:26-46`, `src/sim/hill.rs:56-75`, `src/battle/effects/spawn.rs:171-178`, `src/battle/field.rs:140,146,155`, `src/battle/view.rs:112-121`, and squash update path. Flag factual errors in the sweep report/brief.

## Required fix

`Snapshot::rebuild` skips props, so `Snapshot::units` rows are a subset of `World::units`; hit flash and body squash presentation arrays are written by world index (`w.units[i]`) but read by snapshot index (`i` from depth order over `snap.units`), so once a prop (AntHill) exists before a unit, flash/squash land on the wrong drawn body and the intended unit never flashes. Publish an explicit world index (or stable mapping) on the snapshot unit/motion rows and read effects by it, or maintain the exact snapshot-row-to-world-index map; do not use one index space for both. Preserve all existing behavior for prop-free snapshots and other snapshot consumers; update any serialization/snapshot tests that depend on the shape; keep `motion.get(i)` etc consistent with the chosen fix. Keep every changed/new source/test file <=200 lines (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, crops, Cargo/vendor, existing reports/briefs, formation/cavalry/animation/editor files unless strictly required (report why).

## Proof

- New deterministic tests in <=200 module: world with a prop (hill) inserted before live units, snapshot rows exclude prop, rebuild presentation effects for a unit that took damage/flash and squash; drawn effect lookup for that unit uses the right world index (no flash on earlier row, intended unit flashes/squashes). Also prop-free control unchanged. Test the production path, not a re-implementation.
- Execute fail-on-old sequentially with byte-identical restore sha256 before/after; capture exact red test output.
- Foreground targeted tests (`snapshot`, `field`, `effects`, `view`, `determinism` if schema/sim affected) raw output (never pipe a test run through any filter), `cargo fmt --check`. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may change only if snapshot schema affects digest; run determinism, re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-22-final-sweep-snapshot-index.md` with production summary, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
