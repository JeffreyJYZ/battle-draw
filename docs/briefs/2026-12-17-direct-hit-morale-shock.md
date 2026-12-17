# Direct-hit morale shock uses morale table hitShock

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-13.md` on merged main `5f94f24`.

## Bundle behavior

- Report finding: direct-hit morale shock reads dead `UnitDef::hit_shock` at `damage.rs:120` instead of the bundle morale-table `hitShock` (`c3:11018`). `unit-stats.json` has no `hitShock` key, so every body reads 0 except the Ant's unsupported 0.25. Correct values already exist in `morale_table.rs` but no production code reads them.
- Zero new state; verify exact bundle lines, current `UnitDef::hit_shock` / `damage.rs` shock path, `morale_table.rs` values/indices, Ant special-case, and tests in feasibility-13 report/source before editing; flag any factual error if the report is wrong.
- Keep bullet hit push/stun, frozen-aquatic/submerged skips, arrow behavior, block sound, Roman block, and all landed slices unchanged. Rank-2 bullet hat knock (`c3:6397`) and rank-3 near-miss suppression stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/direct-hit-morale-shock` at `5f94f24`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-13.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Run `cargo fmt` and `cargo fmt --check`; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-13.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-direct-hit-morale-shock.md`.
- Do not implement rank-2 bullet hat knock, rank-3 near-miss suppression, deflect, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix reading the bundle morale-table `hitShock` for direct-hit morale shock with exact citations, zero new state, and all unrelated behavior unchanged; resolve/record the Ant's 0.25 discrepancy.
2. Deterministic tests in existing/new <=200-line test module covering direct-hit morale shock for a nonzero morale-table unit and zero/control case; keep existing damage/morale tests green without relaxing assertions (re-record any golden only with explicit date/attribution if truly affected).
3. Executed fail-on-old proof compiling against `5f94f24`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed shock fix; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-direct-hit-morale-shock.md` with production summary, bundle lines, targeted test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
