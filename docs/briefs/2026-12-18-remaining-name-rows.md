# Remaining reachable audio name rows batch

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-18-next-slice-feasibility-24.md` and the remaining reachable `names.rs` own-row gates from its exhaustive 109-name audit where the report supplies exact row values/citations.

## Bundle behavior

- Report rank 1: `cheetah-bite` (`c3:7274` `v(0.25,2,5,0.08)`). `Voice::CheetahBite` is ungated and plays Bite's `0.3/6/2/0.08`; fix is a five-block `names.rs` edit plus one new test.
- Report exhaustive audit says 11 reachable name rows remain (including `cheetah-bite`) plus four routing/key fixes. Read the exact list and values from the report; implement all verified own-name gate rows in this lane if they are the same bounded `names.rs` pattern. Leave the four routing/key fixes for a separate lane unless the report shows they are trivially part of the same verified rows; if any row is uncertain or needs new infrastructure, stop and report the blocker/verified subset.
- Keep all presets, existing gains/rates/delays, emitters, routing and landed slices unchanged.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch will be created from merged #181 base when ready; current source is PR #181 head `5a02ff8`.
- Read `docs/reports/2026-12-18-next-slice-feasibility-24.md` first for exact bundle lines, exhaustive list, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming; `names.rs` is already over 200 lines at HEAD, so keep growth minimal and record exact lines.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-18-next-slice-feasibility-24.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-remaining-name-rows.md`.
- Do not implement routing/key fixes, wall Spark, deflect, `wild`, WaterShock, full alight, or other divergence rows (unless a routing/key fix is explicitly verified trivial within the same rows; otherwise defer).
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production changes adding verified `names.rs` gate rows/arms for `cheetah-bite` and other verified reachable own-name rows from the exhaustive report, with exact citations and no unrelated audio changes.
2. Deterministic tests in existing/new <=200-line test module covering every added row's gate parameters and unaffected controls; keep existing route/audio/sim tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `5a02ff8`: temporarily restore old ungated behavior, run targeted new test(s), capture exact failing output for added rows, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record these landed rows; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-remaining-name-rows.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
