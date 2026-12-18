# flinchAt / duck exact recipe audit

Read-only follow-up to `docs/reports/2026-12-18-next-slice-feasibility-31.md` section 1.4. Pin exact bundle behavior and production edit recipe for `flinchAt` / morale flinch and duck animation so the coordinator can dispatch it after deflect/flying hats if bounded.

## Required findings

- Verify exact bundle evidence and behavior: `c3:11234` sets `flinchAt = time` on morale suppression (`tt`), consumer `c3:24201-24203` (0.61 s window) plus duck animation. Read full relevant function bodies and call sites; quote exact condition (what triggers flinchAt, which units/events/morale), all consumers (0.61 s window formula, render/duck goal, pose/animation offsets, sound/UI if any), and how it interacts with existing port morale/shock/draw/pose code. Verify whether the port has any partial equivalent.
- Exact production paths to change: `sim/unit.rs` (flinchAt field, serde defaults if Unit serialized), morale/damage/hit suppression path where bundle sets it, `sim/step_move.rs` duck goal or current movement/pose code, render/draw consumer for duck/scale/offset, snapshot/serde tests, any editor path. Verify all current line numbers; do not invent new fields if an existing state hook suffices.
- State whether the scope is truly ~80-140 lines or larger once render/serde/test costs are included. If bounded, give minimal slice; if not, say so and rank a cheaper subset if one exists.
- Exact tests (new <=200-line module): suppression sets flinchAt at bundle time, decays/expires after 0.61 s window, duck goal/value matches bundle formula, controls unchanged. Fail-on-old compiles against current merged base `c29ae1b` and reds on new assertions. List existing tests affected and golden digest impact (deterministic scenarios with morale suppression?).
- Files/line estimates, PARITY rows affected (wording-only; counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37), risks/blockers/owner gates, capture need. Flag any factual error in feasibility-31 section 1.4.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Deflect may be mid-edit in other files; do not touch or report transient state there; base assessment on committed main `c29ae1b` or untouched files.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-flinch-duck-recipe.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.

## Deliverable

Write `docs/reports/2026-12-18-flinch-duck-recipe.md` (<=150 lines) with exact bundle citations, behavior, production file/function edits, constants, tests/fail-on-old/golden/capture plan, and steps the implementation lane can follow directly. Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
