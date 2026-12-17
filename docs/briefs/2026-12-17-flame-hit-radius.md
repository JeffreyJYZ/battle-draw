# Flame hit radius without grid query padding

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-6.md` on merged main `676f227`.

## Bundle behavior

- Bundle `c3:3613` uses the `+5` only as grid-window `T`; the flame hit radius is `radius + j` (`c3:3642-3643`), with no query padding.
- The port adds `QUERY_PAD` to flame hit reach (`src/sim/projectile_flame.rs:25,69-70`, `src/sim/projectile_hit.rs:80`), a real 5 px over-reach. Remove `QUERY_PAD` from the hit-reach calculation only; keep any legitimate grid-window/cell query padding that scanning itself needs if present, and verify exact lines before editing.
- Keep damage halving, push predicate/guard/vector, kindle arm, and unrelated projectile behavior unchanged. Rank-2 kindle `wander = facing` and rank-3 per-tick multi-hit flame behavior remain deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/flame-hit-radius` at `676f227`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-6.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe; flag any factual error you find in it.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-6.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-flame-hit-radius.md`.
- Do not alter `QUERY_PAD` usage outside flame hit reach or implement deferred rank-2/rank-3 behavior.

## Deliverable

1. Minimal production fix removing the 5 px `QUERY_PAD` from flame hit reach per `c3:3642-3643`, keeping grid scan behavior intact if still needed; correct comments/citations.
2. Deterministic test(s) in existing/new <=200-line test module proving a target inside the 5 px former over-reach band is not hit while target at/inside `radius + j` is hit; keep all existing tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `676f227`: temporarily restore old padded reach, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` row 4 and bucket wording to record corrected flame reach; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-flame-hit-radius.md` with production summary, bundle lines, fail-on-old evidence, pin/test results, PARITY wording and scripted counts, performance notes, and gate block.

## Verification

- Run `cargo fmt` and `cargo fmt --check`.
- Run targeted tests; never pipe test output through `tail`/`rg` (redirect to a log and read `test result:` after completion).
- Start the full gate with `scripts/gate.sh > /tmp/bd-flame-hit-radius-gate.log 2>&1; echo GATE_EXIT=$?` using `background: true`, wait for its completion notification without polling. Record `GATE_EXIT=0` and all three `test result:` lines. Diagnose/fix any hang or failure rather than reporting early.
- Verify line caps with `wc -l` on changed/new files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
