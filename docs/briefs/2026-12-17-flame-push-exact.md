# Flame push exact vector and liveness guard

Implement the remaining row-4 flame push correctness fixes recommended as ranks 2 and 3 by `docs/reports/2026-12-17-next-slice-feasibility-5.md` on merged main `2fe560e`.

## Bundle behavior

- Bundle `c3:3644-3655` push arm: rank 2 is the missing `u.hp[n] > 0` liveness guard (`c3:3647`); rank 3 is the extra `* blocked` damping in the port's push vector, which the bundle does not apply (`c3:3653` pushes unscaled).
- Verify exact current production code, bundle lines, push vector formula, units affected, and test paths in the feasibility-5 report and source before editing; flag any factual error if the report is wrong.
- Keep the landed `p.alight[e]` predicate, damage halving, alight kindle arm, and unrelated flame behavior unchanged. Both changes belong to the same `c3:3644-3655` push arm and are one bounded job in `projectile_flame.rs`.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/flame-push-exact` at `2fe560e`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-5.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-5.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-flame-push-exact.md`.
- Do not implement full `alight` field/arrow kindled path, new art/pool, or other divergence rows.

## Deliverable

1. Minimal production fixes: add the `u.hp[n] > 0` push liveness guard and remove the extra `blocked` damping so the bundle push vector is unscaled, with corrected comments/citations.
2. Deterministic tests in existing/new <=200-line test module covering: dead/depleted target not pushed; live target pushed with exact unscaled bundle magnitude; existing burning/alight/flame tests stay green without relaxing assertions.
3. Executed fail-on-old proof compiling against `2fe560e`: temporarily restore old production guard/scaling, run targeted new test(s), capture exact failing output for both behaviors, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` row 4 and bucket wording to record the completed `c3:3644-3655` push arm while remaining deferred pieces stay named; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-flame-push-exact.md` with production summary, bundle lines, fail-on-old evidence, pin/test results, PARITY wording and scripted counts, performance notes, and gate block.

## Verification

- Run `cargo fmt` and `cargo fmt --check`.
- Run targeted tests; never pipe test output through `tail`/`rg` (redirect to a log and read `test result:` after completion).
- Start the full gate with `scripts/gate.sh > /tmp/bd-flame-push-exact-gate.log 2>&1; echo GATE_EXIT=$?` using `background: true`, wait for its completion notification without polling. Record `GATE_EXIT=0` and all three `test result:` lines. Diagnose/fix any hang or failure rather than reporting early.
- Verify line caps with `wc -l` on changed/new files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
