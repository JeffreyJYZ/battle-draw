# Flying-props pool decomposition audit

Read-only decomposition follow-up to `docs/reports/2026-12-18-next-slice-feasibility-31.md` section 1.2 (and report 29 section 4), while wall ricochet Spark is being implemented in other files. Do not touch or report transient Sim/effect state as defects; read committed main `0feb841` or untouched files.

## Scope

Pin an executable implementation plan for the shared flying-props pool (peels + hats) so the coordinator can decide whether to dispatch it next. Verify exact bundle and production paths, capacities, physics, draw, lifecycle, snapshot/editor integration, and split into disjoint lanes/file ownership if parallelizable.

## Required findings

- Exact bundle modules/lines: blast-flung peels `c3:11182`, module 1075 `j` `:102-118` (reach radius*1.2, speed 420, damp 0.933 dry/0.8 afloat, spin speed/170*12), pool `:160-277` capacity 1024; flying-hat pool `c3:11284-11312`, pool `:2556-2609` capacity 256, draw `:27135-27193` (gravity 900, 2 s life, 0.3 bounce, fade last 0.6 s). Verify each citation.
- Current production: `sim/world.rs`, `sim/explosion.rs` (`chain_arm`), `sim/terrain_peel.rs`, `battle/effects/{pool,draw,spawn,state}.rs`, `battle/effects/headgear.rs`, `sim/snapshot_rebuild.rs`, editor stroke paths. Identify exact files/functions and whether any existing pool/ring can be reused or extended; do not assume a new pool if existing infra suffices.
- Minimal first slice vs full: is there a bounded slice that implements one prop (peel or hat) or shared pool subset with deterministic tests and capture, or does it truly need 6-8 files/200-300 lines? State plainly.
- Exact tests (<=200 lines each), fail-on-old plan compiling against `0feb841`, line-cap impact, render/capture verification needed, PARRITY rows wording (124 rows, 81/36/1/6, buckets 23/10/4 = 37 unchanged), risks/blockers/owner gates.
- Flag any factual errors in feasibility-31 section 1.2 or report 29 section 4.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-flying-props-decomposition.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.

## Deliverable

Write `docs/reports/2026-12-18-flying-props-decomposition.md` (<=150 lines) with bundle citations, existing infra reuse findings, minimal first slice or full plan with exact files/functions/line estimates, lane split if parallelizable, tests/fail-on-old/capture plan, PARITY wording, blockers. Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
