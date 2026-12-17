# Flame cracks live ice and raises Steam puff

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-8.md` on merged main `0f58b24`.

## Bundle behavior

- Report finding: flame `ct` path cracks live ice and raises a size-0.8 Steam puff (`c3:3587-3595`), but `src/sim/projectile_flame.rs::step` never calls `IceField::harm`.
- Reachable with existing `w.ice`, `w.dust`, `DustKind::Steam`, `w.rng`; verify exact bundle lines, ice-field harm amount/condition, Steam puff position/size, RNG/ordering, and interactions with existing flame behavior in the feasibility-8 report and source before editing; flag any factual error if the report is wrong.
- Note: `src/battle/effects/terrain.rs:52-56` already approximates the same `c3:3595` steam as a periodic render puff; record the duplicate-visual reconciliation in the report and do not alter unrelated render code unless the slice requires it.
- Keep all landed flame and arrow behaviors unchanged (halving, push predicate/hp guard/unscaled vector, reach `radius + j`, kindle args/wander, per-tick multi-hit/single halving, deep-water steam). Ranked follow-ons (arrow submerged predicate, grid-cell hit order) stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/flame-ice-steam` at `0f58b24`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-8.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Run `cargo fmt` and `cargo fmt --check`; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-8.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-flame-ice-steam.md`.
- Do not implement follow-ons or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix for flame cracking live ice and raising the size-0.8 Steam puff per bundle lines/citations, preserving existing flame/arrow behavior and RNG order unless bundle requires otherwise; note terrain.rs visual reconciliation in the report.
2. Deterministic tests in existing/new <=200-line test module covering live-ice crack + Steam puff and dry/no-ice control; keep existing flame/ice tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `0f58b24`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed behavior; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-flame-ice-steam.md` with production summary, bundle lines, targeted test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
