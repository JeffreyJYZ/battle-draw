# Flame kindle sets prop wander to facing

Implement the bounded rank-2 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-6.md` on merged main `ad3fd55`.

## Bundle behavior

- Report finding: on first ignition, kindle sets `wander = facing` for prop bodies (`UnitKind::is_prop` gate), consumed by `src/sim/step_move.rs:252-277`.
- Verify exact bundle lines, current production kindle path, `wander`/facing fields, `UnitKind::is_prop` semantics, and consumer behavior in the feasibility-6 report and source before editing; flag any factual error if the report is wrong.
- Apply only this rank-2 behavior: first ignition sets prop `wander` to `facing`. Do not change kindle chance/duration (`2.5 * flammability`, `6.4 s`), damage halving, push predicate/guard/vector, hit reach, or already-burning behavior unless the verified bundle says first ignition specifically.
- Rank-3 per-tick multi-hit flame behavior and full alight field/arrow kindled path remain deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/flame-kindle-wander` at `ad3fd55`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-6.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-6.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-flame-kindle-wander.md`.
- Do not implement rank-3 multi-hit behavior or full alight field/arrow kindled path.

## Deliverable

1. Minimal production fix so first ignition applies the verified prop-gated `wander = facing` rule with correct citations/comments, using existing state fields and movement consumer.
2. Deterministic tests in existing/new <=200-line test module covering first ignition prop wander=facing, already-burning or non-prop cases per verified bundle, and consumer `step_move` effect; keep all existing tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `ad3fd55`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` row 4 and bucket wording to record the landed kindle-wander rule; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-flame-kindle-wander.md` with production summary, bundle lines, fail-on-old evidence, pin/test results, PARITY wording and scripted counts, performance notes, and gate block.

## Verification

- Run `cargo fmt` and `cargo fmt --check`.
- Run targeted tests; never pipe test output through `tail`/`rg` (redirect to a log and read `test result:` after completion).
- Start the full gate with `scripts/gate.sh > /tmp/bd-flame-kindle-wander-gate.log 2>&1; echo GATE_EXIT=$?` using `background: true`, wait for its completion notification without polling. Record `GATE_EXIT=0` and all three `test result:` lines. Diagnose/fix any hang or failure rather than reporting early.
- Verify line caps with `wc -l` on changed/new files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
