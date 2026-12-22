# Draw/drag jitter audit (read-only)

User reports: "when i drag cursor to draw the entire thing jitters around and every characters moves around its so dumb idk why". Audit current branch `fix/perfection-pass` (base `273a562`) for editor drag/drawing jitter and any character movement during drag, against `src/editor`, `src/app*`, `src/run*`, `src/battle`, `src/visuals` and bundle behavior (`docs/research/assets/c3e6031.pretty.js` read with `read` line ranges if relevant).

## Required findings

- Trace pointer drag/move/draw paths from input event to brush stroke, terrain redraw, preview/unit rendering, camera/viewport/layout/scroll/zoom, undo/redo snapshots, and frame scheduling in production. Look for camera/pan jitter, layout reflow, hitbox/viewport scaling changes, per-frame PRNG causing idle animation/positions to move, redraw ordering, pointer coordinate conversion mismatch, stroke point jitter/smoothing, re-seeding units on every pointer event, or editor preview regenerating/moving units each redraw.
- Check whether "every characters moves around" means preview units/ghost units/cursors, or unit positions computed from stroke/path/previous transform; inspect any random/jitter/time-driven visuals in editor preview/background (`src/battle/field.rs`, `src/visuals/*`, `widgets`/preview) and whether a drag triggers re-spawn or reflow.
- Check history/undo stack rebuild cost or input state causing drag event storms; any `on_pointer_move` redraw/relayout bug in rune UI code.
- Deliver ranked concrete root causes with file:line, reproduction test plan (headless if possible), expected behavior/bundle reference if applicable, bounded fix estimate, fail-on-old test plan against `273a562`. If root cause cannot be established statically, list exact probes/likely entry points for a writer lane.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base merged main `273a562`.
- Do not modify production code, tests, data, PARITY, assets, briefs, or existing reports; write only `docs/reports/2026-12-22-draw-drag-jitter-audit.md`.
- No commits, pushes, tags, PRs.
- `rg` never `grep`/`find`; `read` for files/bundle; no `python3`, `sed -n`, `tail` piped tests, `|| true`/bare `true`, `echo` separators, sleep loops, blocked `du`/`find`.
- Scope `rg`/`fd` to explicit paths; direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell.
- Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
