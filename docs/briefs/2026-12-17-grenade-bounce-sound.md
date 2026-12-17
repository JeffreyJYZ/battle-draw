# Grenade bounce sound

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-15.md` on merged main `f0d44a2`.

## Bundle behavior

- Report finding: grenade wall/ground bounces emit no `Bounce` sound (`c3:3715-3720`, `c3:3781-3786`, bank `c3:7497-7498`). `Event::Bounce` is already routed (`src/audio/route.rs:163`); only the `Sfx` bridge, two bounce emit sites, and a sim-visible test are needed.
- Verify exact bundle lines, current grenade bounce paths, audio magnitude/pitch semantics, existing `Sfx`/`Event`/route/coverage patterns, and affected tests in feasibility-15 report/source before editing; flag any factual error if the report is wrong.
- Keep all landed slices (including Roman block, arrow block/submerged, bullet skip/push/hat/near-miss/shock, flame behaviors) unchanged. Rank-2 wall Spark (new DustKind/capture) and rank-3 deflect (`wild` field) stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/grenade-bounce-sound` at `f0d44a2`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-15.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Run `cargo fmt` and `cargo fmt --check`; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-15.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-grenade-bounce-sound.md`.
- Do not implement wall Spark, deflect, `wild`, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix: add the `Sfx` bridge and emit `Bounce` at both grenade wall/ground bounce sites per bundle lines/citations, preserving all unrelated audio and motion behavior.
2. Deterministic tests in existing/new <=200-line test module covering wall bounce, ground bounce, and non-bounce control; keep existing audio coverage/route/projectile tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `f0d44a2`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed bounce sound; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-grenade-bounce-sound.md` with production summary, bundle lines, targeted test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
