# Barrel chain-arm jitter slice

Implement the bounded Barrel chain-arm jitter recommended by `docs/reports/2026-12-16-next-slice-feasibility-2.md` on merged main `90ef86c`.

## Bundle behavior

- `c3:18220-18223`, `:18249-18254`: chain arm uses `A(0.15)` = 0.09–0.21 s jitter, replacing the current fixed 3.5 s chain arm in `src/sim/barrel_state.rs:83-99`.
- Keep the fixed touch fuse (3.5 s), shot-puncture fuse rules (60% gate, 4.5 s over density 2, 9 s else, arrows always 9 s), and already-armed behavior consistent with the bundle design in the feasibility report.
- Use the existing deterministic RNG stream and fuse table; do not invent new state or drop jitter tests. Keep scanning/pruning O(terrains+fuses), never per-body rescans.
- Verify the exact chain-arm call path in source and bundle before editing; follow the feasibility report's corrected details if any earlier report wording conflicts.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/barrel-chain-jitter` at `90ef86c`.
- Read `docs/reports/2026-12-16-next-slice-feasibility-2.md` first for bundle lines, code paths, test targets, and corrected facts; flag any factual error you find in it.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-16-next-slice-feasibility-2.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-16-barrel-chain-jitter.md`.
- Do not alter `mine_state.rs`, `specials.rs`, or unrelated fuse behavior.

## Deliverable

1. Production implementation of the Barrel chain-arm jitter with exact bundle citations.
2. Tests in existing barrel fuse/shot test modules or a new <=200-line test module covering: chain-arm fuse falls in 0.09–0.21 s with deterministic bounds, chain-arm jitter differs across RNG outcomes, direct touch remains fixed 3.5 s, shot-puncture rules unchanged, chain reach remains 70 px. Keep all existing pins green; do not relax assertions.
3. Executed fail-on-old proof that compiles against HEAD where possible: temporarily restore only old chain-arm production logic, run targeted new tests and capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` row 58 and bucket wording to reflect the landed chain-arm jitter and remaining deferred arms; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-16-barrel-chain-jitter.md` with production summary, bundle lines, fail-on-old evidence, pin/test results, PARITY wording and scripted counts, performance notes, and gate block.

## Verification

- Run `cargo fmt` and `cargo fmt --check`.
- Run targeted tests; never pipe test output through `tail`/`rg` (redirect to a log and read `test result:` after completion).
- Start the full gate with `scripts/gate.sh > /tmp/bd-barrel-chain-jitter-gate.log 2>&1; echo GATE_EXIT=$?` using `background: true`, wait for its completion notification without polling. Record `GATE_EXIT=0` and all three `test result:` lines. Diagnose/fix any hang or failure rather than reporting early.
- Verify line caps with `wc -l` on changed/new files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
