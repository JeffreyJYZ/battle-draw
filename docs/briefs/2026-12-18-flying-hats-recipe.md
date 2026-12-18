# Flying hats exact recipe audit

Read-only follow-up to `docs/reports/2026-12-18-flying-props-decomposition.md` section 2. Pin the exact bundle formulas and production edit recipe for the minimal hat-only flying-prop slice so the implementation lane can execute without another discovery pass.

## Required findings

- Exact bundle code for `At` (`c3:11284-11312`): when a hat is knocked, `hatless` set, `HatOff` sound, and what exactly is added to `t.hats` (position, inherited velocity/knock direction, initial spin/angle, flags/owner, time). Quote exact arithmetic and field semantics from the bundle, and verify citations.
- Exact pool behavior `c3:2556-2609`: capacity 256, ring buffer `head`/`count`/`slot` semantics, ordering, clear/life, step update per tick (gravity 900, 2 s life, 0.3 bounce, fade last 0.6 s, any restitution/floor test, angle/spin integration, which fields move vs draw-only). Verify every citation.
- Exact draw `writeHats` `c3:27135-27197`: coordinates, angle, scale, opacity/fade, sprite/hat art mapping to production `battle/effects/headgear.rs` (`Gear` shapes, `hatless` gating); state whether existing headgear art reuse is exact or needs mapping, and whether a capture is required.
- Exact production edits with current line numbers: `sim/world.rs` field/init, new `sim/hat_pool.rs` struct/add/step/clear, `sim/explosion.rs` hat arm `:183-194`, `sim/snapshot_rebuild.rs`, `battle/effects/draw.rs` + writer, tests. Account for sim determinism/RNG (does hat spawn consume RNG? if so exact draw order) and snapshot/editor reconciliation.
- Exact tests (new <=200-line module): blast knocks hat spawns one pool record with expected position/velocity/angle, step gravity/bounce/life/fade behavior, capacity/ring behavior if bounded, draw path values if testable; fail-on-old compiles against `0feb841` (or current merged base) and reds on new assertions. List existing tests affected.
- Files/line estimates, PARITY row 58/other wording only (124 rows, 81/36/1/6, buckets 23/10/4 = 37 unchanged), risks/blockers/owner gates. Flag any factual error in the flying-props decomposition report or recipe assumptions.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Wall ricochet Spark is being implemented in other files; do not touch or report transient Sim/effect state as defects; base assessment on committed main `0feb841` or untouched files.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-flying-hats-recipe.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.

## Deliverable

Write `docs/reports/2026-12-18-flying-hats-recipe.md` (<=150 lines) with exact bundle citations, formulas, production file/function edits, constants, tests/fail-on-old/capture plan, and steps the implementation lane can follow directly. Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
