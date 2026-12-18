# Ice crack and break sound bridge plus named rows

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-18-next-slice-feasibility-29.md`, plus the rank-2 named voice rows when the report gives exact verified values and they share the same bounded audio/sim files.

## Bundle behavior

- Report rank 1: `IceField::harm` collects cracked/broken cells at `src/sim/terrain_ice_field.rs:28-31,95-104` with no production consumer and never clears them. Bundle emits `IceCrack`/`IceBreak` from those same lists at `c3:6529-6560`. Port already has the `Event`s and route arms (`catalog.rs:25-26`, `route.rs:234-241`) but no `Sfx` bridge; both banks are non-empty, so the events are audible once bridged.
- Bridge the two `Sfx` variants, drain/clear the cracked and broken lists per tick, and emit at exact bundle magnitudes/order. Verify drain site/lifetime, event routing, magnitudes, repeat behavior, and affected tests in feasibility-29 report/source before editing; flag any factual error if the report is wrong.
- Rank 2: name the `IceCrack`/`IceBreak` voices with gate rows if the report provides exact bundle values/citations and they fit the same bounded path; implement only verified rows and report any blocker otherwise.
- Keep all other audio/terrain/ice behavior and landed slices unchanged. WaterShock count is owner-blocked; flying props, wall Spark, deflect, `wild`, full alight stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch will be created from merged #186 base when ready; current source is PR #186 head `04c888c`.
- Read `docs/reports/2026-12-18-next-slice-feasibility-29.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming; `route.rs`/`audio.rs`/`names.rs`/`terrain_hazards.rs` are near/over 200 lines at HEAD, so keep growth minimal or use new helpers and record exact lines.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-18-next-slice-feasibility-29.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-ice-crack-break-sound.md`.
- Do not implement WaterShock, flying props, wall Spark, deflect, `wild`, full alight, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix adding the two `Sfx` bridges, draining/clearing ice cracked/broken lists, and emitting `IceCrack`/`IceBreak` at verified bundle magnitudes/order, plus verified rank-2 named rows if bounded; exact citations and no unrelated changes.
2. Deterministic tests in existing/new <=200-line test module covering crack/break emission, list drain/no-repeat behavior, thresholds/magnitudes, and unaffected controls; re-record golden only with dated attribution if truly changed; keep existing route/audio/sim tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `04c888c`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed bridge/rows; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-ice-crack-break-sound.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
