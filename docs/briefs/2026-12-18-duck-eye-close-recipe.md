# Duck eye-close layer exact recipe audit

Read-only follow-up to `docs/reports/2026-12-18-flinch-duck-recipe.md` and `docs/reports/2026-12-18-flinch-duck.md`. Pin the bounded recipe for the remaining duck eye-close pose so the coordinator can decide whether it is a small follow-up or larger render phase.

## Required findings

- Read the actual bundle `docs/research/assets/c3e6031.pretty.js` directly with `read` line ranges (never `sed`/`grep`), around `c3:23763-23800` and `c3:24198-24207` plus the draw pass callers: quote exact `closed`/`shut` formula and inputs (`duck`, `gt`, `vt`, `Et`, melee gate, any constants/colors), what eye/sprite/layer channels change, and how eye close combines with existing eyeDart/blind/pose channels.
- Map to current production renderer (`src/visuals/draw.rs`, `frame.rs`, `motion.rs`, `body.rs`, layer writers/eye drawing, shader-equivalent paths) on merged base `f1c621c`: where eyes/pupils are currently drawn, how blind/eye-shot and any closed-eye path is modeled, whether an eye layer exists or must be added. State exact production files/functions and minimal edit recipe, line estimates, <=200-line splits, and whether new art/shape logic is involved.
- Deterministic tests (new <=200-line module or existing render tests with room): melee in-window flinch changes eye-close output points/layers versus rest, expired/non-melee/ranged controls unchanged, interplay with existing eyeDart/blind controls; fail-on-old compiles against `f1c621c` and reds on assertions. Capture needs (coordinator only, no GUI).
- PARITY rows wording (row 4), counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37; golden digest impact (likely none); risks/blockers. State plainly if eye-close is not bounded.
- Flag any factual errors in flinch/duck reports.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base committed main `f1c621c`.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-duck-eye-close-recipe.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files/bundle ranges, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep loops, no blocked `du`/`find`.
- Scope every `rg`/`fd` to explicit paths under this repo; direct path or `--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell.

## Deliverable

Write `docs/reports/2026-12-18-duck-eye-close-recipe.md` (<=150 lines) with exact bundle citations, production file/function edits, constants, tests/fail-on-old/capture plan, line estimates, blockers. Finish with report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
