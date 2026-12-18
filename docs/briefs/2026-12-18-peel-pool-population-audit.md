# Peel pool population and lifecycle audit

Read-only targeted audit while PR #192 flinch/duck CI runs. Pin the missing bundle lifecycle pieces for the peel pool slice before its implementation lane starts.

## Required findings

- Read `docs/research/assets/c3e6031.pretty.js` directly with the `read` tool (gitignored but present; never `sed`/`grep`), around module 1076 (`c3:125-278`) and all call sites of that pool/module. Find exactly how `t.peels` is constructed/initialized and populated: level/map load, terrain paint/stroke, preset maps, clear/level reset, blast erase, paint query, free list reuse, capacity overflow beyond 1024, `dropped` counter lifecycle, `alive`/`high` semantics. Quote exact lines/formulas and call sites.
- Map bundle population/lifecycle to production terrain/state: how painted Banana/peel terrain cells exist in `sim/terrain.rs`/`terrain_*`; whether one peel entity per painted peel cell or multiple units, radius/position source, how production `terrain_peel` currently floats; what initial positions/angles are (golden ratio `dropped` increments), how blast erases peels inside radius, how level clear removes them; any relation to editor strokes and snapshot rebuild/restore. Identify a concrete minimal mapping using existing production terrain data; do not invent.
- Verify exact collision constants and formulas omitted/marked uncertain by earlier audits: collision reach `l.a + unit.radius*y` values (`l.a=6`, `y=1`? or 0.9?), kick/stun/cooldown/first-hit break, RNG order/sign, afloat threshold/frozen check, splash puff/sound, tick ordering in bundle `E`, step damp/spin/clamp/solid stop. Read bundle directly and quote lines.
- Draw art mapping: bundle Peel shape/sprite `writePeels` (`c3:26945-26963`), existing production terrain peel drawing (`battle/terrain*`, `battle/effects/body.rs`, `headgear`?); can pool draw reuse existing Peel art/shape or must it record accepted divergence? What exactly does `extra = angle + (afloat?20:0)` do in bundle vs port shader/draw code? Capture needs.
- Exact production file/line edit list on current merged base after PR #192 (`d3f06f7` or newer) with line estimates, <=200-line splits, tests/fail-on-old against PR #192 base, golden digest/RNG impact, snapshot/editor reconciliation, PARITY rows wording (124 rows, 81/36/1/6, buckets 23/10/4 = 37), blockers.
- Flag any factual error in the peel recipe/collision audit reports.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base on `d3f06f7` (PR #192) or current merged main; do not touch production files. PR #192 may be merging; no other implementation lane should be editing during this read-only audit.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-peel-pool-population-audit.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files and bundle line ranges, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep loops, no blocked `du`/`find`.
- Scope every `rg`/`fd` to explicit paths under this repo; use direct path or `--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell.

## Deliverable

Write `docs/reports/2026-12-18-peel-pool-population-audit.md` (<=150 lines) with exact bundle citations, concrete population/lifecycle mapping, verified constants/collision/draw art findings, production file/line recipe, tests/fail-on-old/golden/capture plan, blockers, and factual errors found. Finish with report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
