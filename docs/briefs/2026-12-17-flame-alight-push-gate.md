# Flame alight push-gate predicate fix

Implement the bounded rank-2 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-4.md` on merged main `52a3adf`.

## Bundle behavior

- The flame projectile's alight push gate (`c3:3644-3655`) uses the wrong predicate in the port; fix it to match the bundle.
- Verify the exact current predicate, bundle condition, push vector, and affected tests in `docs/reports/2026-12-17-next-slice-feasibility-4.md` and source before editing. Keep the change bounded. If the report's claim is wrong, flag it and implement only the verified bundle behavior.
- This follows PR #152 (damage now halves after first body instead of zeroing). Do not change damage halving, spawn `alight = 1`, or unrelated flame/projectile behavior.
- Full `alight` field + arrow kindled path stays deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/flame-alight-push-gate` at `52a3adf`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-4.md` first for bundle lines, code paths, test targets, and corrected facts; flag any factual error you find in it.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-4.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-flame-alight-push-gate.md`.
- Do not implement unrelated alight field/arrow kindled rewrites or other rows.

## Deliverable

1. Minimal production fix to the alight push predicate matching `c3:3644-3655`, with corrected comments/citations.
2. Deterministic test(s) in existing/new <=200-line test module covering the push gate true/false cases (already alight vs not alight, and whichever bundle condition applies) while keeping existing damage-halving tests and all other tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `52a3adf`: temporarily restore old push predicate, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` wording for the affected row/bucket to record this landed push-gate fix while the full alight field/arrow kindled path remains deferred; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-flame-alight-push-gate.md` with production summary, bundle lines, fail-on-old evidence, pin/test results, PARITY wording and scripted counts, performance notes, and gate block.

## Verification

- Run `cargo fmt` and `cargo fmt --check`.
- Run targeted tests; never pipe test output through `tail`/`rg` (redirect to a log and read `test result:` after completion).
- Start the full gate with `scripts/gate.sh > /tmp/bd-flame-alight-push-gate-gate.log 2>&1; echo GATE_EXIT=$?` using `background: true`, wait for its completion notification without polling. Record `GATE_EXIT=0` and all three `test result:` lines. Diagnose/fix any hang or failure rather than reporting early.
- Verify line caps with `wc -l` on changed/new files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
