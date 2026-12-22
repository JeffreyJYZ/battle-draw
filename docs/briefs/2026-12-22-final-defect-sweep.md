# Final app-wide defect sweep (read-only)

Run a final concrete defect/bad-behavior sweep on the current tree after the user bug fixes and Rune upgrade, checking for anything still visibly broken. Work in `/Users/jyz/dev/apps/battle-draw`, one tree; read-only, write only `docs/reports/2026-12-22-final-defect-sweep.md`.

## Scope

- Check current tree/build status via reports/tests if available; inspect `git diff`/recent commits (main merged fixes + Rune latest pin) and reports under `docs/reports/2026-12-22-*` for unresolved defects, false claims, or skipped required items.
- Hunt concrete bugs/bad behaviours across: Cavalry movement/trample/charge, Roman/coalition formation, editor drag/sweep/history/canvas, unit visuals/animation (stride/limp/attack/aim/mood/plague), Rune latest API migration/runtime, simulation edge cases (panics/NaN/stale state/ordering), audio/records/UI/snapshot/editor paths. Check actual current source and bundle/reference where needed; distinguish accepted divergences/approximations from true defects.
- Verify no test assertions were weakened to pass new code; check all new tests are real/fail-on-old plausible.
- Report ranked concrete findings with file:line, exact evidence, fix estimate; if none, state verified areas plainly. Flag factual errors in prior reports; no code/build/gate/GUI. Use `rg`/`fd`/`read`, never `sed`/`grep`/`find`. Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
