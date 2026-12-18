# Dragon/Giant deflect exact recipe audit

Read-only follow-up to `docs/reports/2026-12-18-next-slice-feasibility-31.md` section 1.3. Pin exact bundle behavior and production edit recipe for Dragon/Giant projectile deflection (`deflects: true`), so the coordinator can dispatch it after the flying-hats slice if bounded.

## Required findings

- Verify exact bundle evidence and behavior for `deflects` (`c3:1448`, `:21361` `deflects: true`) and `c3:3501` `at` (returns whether a bullet is deflected; skip hit when deflects). Read the full `at`/`st` bodies and all call sites; quote exact conditions, outcome (bounce? ricochet? sound? morale? damage? projectile death?), which units get `deflects` (Dragon/Giant only?), and how the port currently handles dragon/giant projectile hits.
- Exact production paths to change: current `sim/defs.rs` / unit definitions (where Dragon/Giant stats live), `sim/unit.rs` fields, `sim/projectile_hit.rs` (or actual hit path), any tests/golden scenarios. Verify whether current code has any related flag (e.g. shield/armor) or partial behavior; do not invent a new field if an existing hook exists.
- Does it change deterministic outcome for existing AI/projectile paths in golden scenarios, RNG draws, or snapshot serialization? If RNG/outcome changes, state exact golden digest expectation and fail-on-old/test plan.
- Minimal bounded slice line estimate (~60-120 lines per feasibility-31, verify), files, new <=200-line tests, fail-on-old compiles against current merged base (`0feb841` or newer), PARITY rows affected (likely row 28 etc.; verify), counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37 unchanged or explicit wording-only note.
- Flag any factual error in feasibility-31 section 1.3 or its estimate.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Flying-hats work may be mid-edit in other files; do not touch or report transient state there; base assessment on committed main `0feb841` or untouched files.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-deflect-recipe.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.

## Deliverable

Write `docs/reports/2026-12-18-deflect-recipe.md` (<=150 lines) with exact bundle citations, behavior, production file/function edits, constants, tests/fail-on-old/golden plan, and steps the implementation lane can follow directly. Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
