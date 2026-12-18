# Ricochet Spark exact recipe audit

Read-only follow-up to `docs/reports/2026-12-18-next-slice-feasibility-31.md` section 1.1. Pin the exact bundle behavior and production edit recipe for wall ricochet Spark so the implementation lane can execute without another discovery pass.

## Required findings

- Exact bundle code for `Puff::Spark` / kind 5: creation at `c3:11244-11265` (`at`), `st` emit order (Block then spark, oil ignite roll inert), size/angle fields (`d`, 0.8), life/lifetime/fade, colour/rgba and growth, radius 0.22 draw mapping (`c3:27034`, `:27041`), and star geometry/additional lines around kind table `c3:11758`. Verify whether Spark is star geometry vs smoke sprite and quote exact arithmetic.
- Exact production code paths to change: `battle/effects/kinds.rs` (`Puff::ALL`, `life()`, `rgba()` etc.), `battle/effects/draw.rs` `puff_quads` or existing star/shard writer if one exists, `sim/dust.rs` (`DustKind` and request spawn path), `sim/projectile_step.rs:70-80` ricochet branch. Verify current line numbers and whether a reusable primitive already exists (do not assume new helper needed).
- State what the live behavior change is: one Spark request at the wall ricochet impact with angle/size, how the existing effects pool/draw renders it, whether capture is needed and what to check.
- Exact tests (new file <=200 lines): request emitted on ricochet at impact position/angle/size, no spark on non-ricochet controls, draw color/size/life values if testable without GUI, existing tests affected. Fail-on-old compiles against the current committed base (`d4ad9e4`, or `c77cdab` once PR #188 lands) and turns red on new assertions.
- Files/line estimates, PARITY wording rows only (counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37 unchanged), risks/blockers. Note any factual error in feasibility-31.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-ricochet-spark-recipe.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.

## Deliverable

Write `docs/reports/2026-12-18-ricochet-spark-recipe.md` (<=150 lines) with exact bundle citations, production file/function edits, constants, tests/fail-on-old plan, and steps the implementation lane can follow directly. Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
