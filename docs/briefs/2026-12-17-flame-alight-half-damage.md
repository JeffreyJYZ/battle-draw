# Flame alight damage-halving correctness fix

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-4.md` on merged main `1ab5385`.

## Bundle behavior

- `src/sim/projectile_flame.rs:86` currently zeroes flame damage after the first body; the bundle `c3:1986` sets every flame `p.alight = 1`, and `c3:3661` halves damage after the first hit instead of zeroing it.
- This is a bounded correctness fix (one-line production change plus a deterministic test); it needs no new state, no new pool, no art, and no capture.
- Rank-2 flame alight push predicate (`c3:3644-3655`) is a follow-on in the same file and stays deferred here. Full `alight` field and arrow kindled path remain deferred.
- Verify the exact line, condition, formula, and affected tests in the report/source before editing. If the report's exact one-line claim is wrong, flag it and keep the change bounded to the true bundle behavior.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/flame-alight-half-damage` at `1ab5385`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-4.md` first for bundle lines, code paths, test targets, and corrected facts; flag any factual error you find in it.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-4.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-flame-alight-half-damage.md`.
- Do not implement rank-2 push predicate, arrow kindled path, or unrelated flame/projectile behavior in this slice.

## Deliverable

1. Minimal production fix so multiple bodies hit by a flame take halved subsequent damage per bundle, with comment/citation corrected; keep first-hit damage and other behavior unchanged.
2. Deterministic test(s) in existing/new <=200-line test module covering first body vs subsequent body damage and any relevant `alight` state; keep existing tests green, never relax assertions.
3. Executed fail-on-old proof compiling against `1ab5385`: temporarily restore old zeroing line, run the targeted new test and capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` wording for the affected row/bucket to record this landed correctness fix; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37, open none.
5. Write `docs/reports/2026-12-17-flame-alight-half-damage.md` with production summary, bundle lines, fail-on-old evidence, pin/test results, PARITY wording and scripted counts, performance notes, and gate block.

## Verification

- Run `cargo fmt` and `cargo fmt --check`.
- Run targeted tests; never pipe test output through `tail`/`rg` (redirect to a log and read `test result:` after completion).
- Start the full gate with `scripts/gate.sh > /tmp/bd-flame-alight-half-damage-gate.log 2>&1; echo GATE_EXIT=$?` using `background: true`, wait for its completion notification without polling. Record `GATE_EXIT=0` and all three `test result:` lines. Diagnose/fix any hang or failure rather than reporting early.
- Verify line caps with `wc -l` on changed/new files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
