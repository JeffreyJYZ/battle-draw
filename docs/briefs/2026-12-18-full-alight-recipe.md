# Full alight exact recipe audit

Read-only follow-up to `docs/reports/2026-12-18-next-slice-feasibility-31.md` section 1.5. Pin exact bundle behavior and minimal production edit recipe for full alight (projectile alight + unit kindled) so the coordinator can decide whether it is bounded or needs deferral after deflect/flying hats.

## Required findings

- Verify exact bundle evidence and behavior: `c3:1986` sets projectile `alight = 1` on Flamethrower flame; `c3:22397` copies `u.kindled` on Archer arrow; consumers push/ignite/damage-halving (`c3:3644-3661`), arrow ignite (`c3:3863`), oil ignite (`c3:3913`), stuck-arrow flame (`c3:28130`); `kindled` unit byte (`c3:11069`, `:21957`). Read surrounding functions/call sites; quote exact conditions, what kindles a unit, duration/state reset, projectile path, damage halving/push, oil ignite (port oil field? inert?), stuck-arrow draw/flame, and any sound/particle.
- Exact current production paths: `sim/projectile.rs` fields/literals, `sim/projectile_flame.rs` or spawn path, `sim/projectile_arrow.rs`, `sim/unit.rs` kindled field, `sim/damage.rs`/`projectile_hit.rs` consumers, arrow stuck draw/render (`battle/effects/...`), serde/snapshot, tests. Check whether port already has partial equivalent (`burning`, flame, arrow kindled). Verify all line numbers; state how many `Projectile` literals/hits are affected, and whether `send`/serde defaults or snapshot tests move.
- Bound the slice honestly: can projectile `alight` be implemented without unit `kindled`/render, or vice versa? Is there a minimal bounded first slice (e.g. only projectile alight flag consumers that already exist) or is it truly cross-cutting? Estimate files/lines/tests/capture and rank sub-slices if splittable.
- Exact tests (new <=200-line module): kindle conditions, consumers, controls; fail-on-old compiles against current merged base `c29ae1b` and reds on new assertions; golden digest/RNG order impact. PARITY rows affected (wording-only; counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37), risks/blockers/owner gates, capture need. Flag any factual error in feasibility-31 section 1.5.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Deflect may be mid-edit in other files; do not touch or report transient state there; base assessment on committed main `c29ae1b` or untouched files.
- Do not modify production code, tests, data, PARITY, assets, briefs, or any existing report; write only `docs/reports/2026-12-18-full-alight-recipe.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piping a test run, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no blocked `du`/`find`; use `dust`/`fd` where needed.
- Scope every `rg`/`fd` to an explicit path under this repo; never scan from `/`, `~`, or repo root broadly.
- Read `docs/research/` only if needed; never modify or commit it.
- Never launch a GUI app or probe; static/source analysis only.
- Do not run any gate, test, build, or background shell; leave gates to the main session.

## Deliverable

Write `docs/reports/2026-12-18-full-alight-recipe.md` (<=150 lines) with exact bundle citations, behavior, production file/function edits, constants, minimal slice recommendation, tests/fail-on-old/golden/capture plan. Finish with the report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
