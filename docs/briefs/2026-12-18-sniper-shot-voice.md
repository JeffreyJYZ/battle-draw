# Sniper Shot voice uses shot-sniper row

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-18-next-slice-feasibility-20.md` on merged main after PR #177 lands.

## Bundle behavior

- Report finding: Sniper `Shot` ignores the bundle's `shot-sniper` row (`c3:7206-7207`, `:7453-7454`); `src/audio/route.rs:162` always uses the rifle preset.
- Verify exact bundle lines, current `Shot` routing/voice mapping, how Sniper shots are distinguished from other shots, voice/preset/names wiring, and affected tests in feasibility-20 report/source before editing; flag any factual error if the report is wrong.
- Follow the report's bounded file ownership (`route.rs`, `voice.rs`, `names.rs`, one new test, PARITY wording). Keep all other shots/voices/presets and landed slices unchanged. Gain folds, WaterShock accepted choice, wall Spark, deflect, flinch and full alight stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch will be created from merged #177 base when ready; current source is PR #177 head `1399e99`.
- Read `docs/reports/2026-12-18-next-slice-feasibility-20.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming; avoid growing over-cap files if possible and record exact minimal lines or unavoidable growth.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-18-next-slice-feasibility-20.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-sniper-shot-voice.md`.
- Do not implement WaterShock count change, gain folds, wall Spark, deflect, `wild`, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix implementing the verified Sniper Shot `shot-sniper` voice/preset mapping with exact citations and no unrelated audio changes.
2. Deterministic tests in existing/new <=200-line test module covering Sniper shot voice selection and non-Sniper shot control; if possible compile fail-on-old against `1399e99` by not naming a new Voice variant in the test. Keep existing route/audio/sim tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `1399e99`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed Sniper voice mapping; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-sniper-shot-voice.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
