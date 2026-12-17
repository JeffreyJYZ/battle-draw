# Flame alight kindle branch fix

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-5.md` on merged main `ad1572c`.

## Bundle behavior

- Every flame projectile spawns alight (`c3:1986`), but `src/sim/projectile_flame.rs:52-54` runs the non-alight kindle branch. The report says the alight arm (`c3:3644-3655`, around `c3:3645`) calls the kindle helper with `2.5 * flammability` and `1.6 * W.a = 6.4 s` (`W.a = 4`), while the non-alight arm (`c3:3656`) uses `1 * flammability` and `4 s`.
- `B.j` is the kindle helper (module 399 export `j` -> `N`, `c3:11057-11060`), with chance `o * flammability` and duration `n` seconds. Verify exact arguments, formula, RNG use and field names in the report and production source before editing.
- Fix only the rank-1 alight kindle branch/args. Keep damage halving (`c3:3661`) and push-gate predicate (`c3:3644-3655`) unchanged. Rank-2 hp>0 push guard and rank-3 drop extra `blocked` damping remain deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/flame-alight-kindle` at `ad1572c`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-5.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe; flag any factual error you find in it.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-5.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-flame-alight-kindle.md`.
- Do not alter unrelated flame/projectile behavior, hp guard, `blocked` push scaling, or full alight field/arrow kindled path.

## Deliverable

1. Minimal production fix so a flame uses the bundle alight kindle arm/arguments per `c3:3644-3655`, with corrected comments/citations; keep other behavior unchanged.
2. Deterministic tests in existing/new <=200-line test module covering the alight kindle chance/duration and RNG outcome(s), while existing flame tests stay green without relaxing assertions.
3. Executed fail-on-old proof compiling against `ad1572c`: temporarily restore old kindle branch/args, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` wording for the affected row/bucket to record this landed kindle-arm fix; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-flame-alight-kindle.md` with production summary, bundle lines, fail-on-old evidence, pin/test results, PARITY wording and scripted counts, performance notes, and gate block.

## Verification

- Run `cargo fmt` and `cargo fmt --check`.
- Run targeted tests; never pipe test output through `tail`/`rg` (redirect to a log and read `test result:` after completion).
- Start the full gate with `scripts/gate.sh > /tmp/bd-flame-alight-kindle-gate.log 2>&1; echo GATE_EXIT=$?` using `background: true`, wait for its completion notification without polling. Record `GATE_EXIT=0` and all three `test result:` lines. Diagnose/fix any hang or failure rather than reporting early.
- Verify line caps with `wc -l` on changed/new files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
