# Flame per-tick multi-hit and single halving

Implement the bounded rank-3 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-6.md` on merged main `4039294`.

## Bundle behavior

- Report finding: apply every in-reach flame hit per tick before halving once. Current port applies a flame hit and halves early / stops differently; verify exact bundle loop and current production logic in the feasibility-6 report and source before editing.
- This slice is marked highest RNG risk in the feasibility report: preserve deterministic RNG draw order/count for flame firing and test through production `step` with fixed seeds; do not add/remove RNG draws unless the verified bundle requires it.
- Keep landed damage halving law (`c3:3661`), push predicate `p.alight[e]`, hp>0 guard, unscaled push vector, reach `radius + j`, kindle args and non-prop wander rule intact.
- Full `alight` field + arrow kindled path stays deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/flame-multi-hit` at `4039294`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-6.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe; flag any factual error or stale line citation you find.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-6.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-flame-multi-hit.md`.
- Do not implement full alight field/arrow kindled path or other divergence rows.

## Deliverable

1. Minimal production fix so all in-reach flame hits are applied per tick and halving happens once per verified bundle behavior, with corrected comments/citations; keep firing RNG deterministic and unchanged unless bundle requires.
2. Deterministic tests in existing/new <=200-line test module covering multiple in-reach targets in one tick, first vs subsequent tick damage halving, and no unintended RNG shift; keep all existing flame tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `4039294`: temporarily restore old production logic, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` row 4 and bucket wording to record the landed multi-hit behavior; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-flame-multi-hit.md` with production summary, bundle lines, fail-on-old evidence, pin/test results, PARITY wording and scripted counts, performance notes, and gate block.

## Verification

- Run `cargo fmt` and `cargo fmt --check`.
- Run targeted tests; never pipe test output through `tail`/`rg` (redirect to a log and read `test result:` after completion).
- Start the full gate with `scripts/gate.sh > /tmp/bd-flame-multi-hit-gate.log 2>&1; echo GATE_EXIT=$?` using `background: true`, wait for its completion notification without polling. Record `GATE_EXIT=0` and all three `test result:` lines. Diagnose/fix any hang or failure rather than reporting early.
- Verify line caps with `wc -l` on changed/new files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
