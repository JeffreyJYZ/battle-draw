# HatOff gain fold and delay

Implement the bounded rank-3 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-17.md` after the Steam gain slice lands on `fix/audio-gain-batch`.

## Bundle behavior

- Report finding: `HatOff` gain fold plus `0.08` second delay against bundle behavior; exact bundle lines, gain formula and delay semantics are in `docs/reports/2026-12-17-next-slice-feasibility-17.md`.
- Verify exact bundle lines, current `HatOff` route/emitter path, whether a delay/schedule field already exists or the minimal state needed, and affected tests in feasibility-17 report/source before editing; flag any factual error if the report is wrong.
- Use existing route/emitter/audio infrastructure and follow the report's bounded recipe; keep all other events/Who paths and all landed slices unchanged. Wall Spark, deflect, `wild`, and larger pools stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/audio-gain-batch` on the merged #174 base, with the Steam gain slice added before yours.
- Read `docs/reports/2026-12-17-next-slice-feasibility-17.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; `route.rs` is already over 200 lines, so avoid growing it if possible and record exact minimal lines or unavoidable growth; split new delay helper into its own <=200-line module if needed.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-17.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-17-hatoff-gain-delay.md`.
- Do not implement wall Spark, deflect, `wild`, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix applying the verified `HatOff` gain fold and `0.08` s delay with exact citations and no unrelated audio changes.
2. Deterministic tests in existing/new <=200-line test module covering `HatOff` gain, delay timing, and unaffected event controls; keep existing route/audio/sim tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against the Steam-slice head: temporarily restore old `HatOff` behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed gain/delay; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-hatoff-gain-delay.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap note for `route.rs`, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
