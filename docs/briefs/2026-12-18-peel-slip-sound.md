# Live Peel slip sound and speed gate

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-18-next-slice-feasibility-28.md` on merged main after PR #185 lands.

## Bundle behavior

- Report finding: peel slip is live at `src/sim/terrain_hazards.rs:174-177`, calling `src/sim/specials_split.rs:111-115`. Bundle names `slip` at `c3:7220` `v(0.25,2,5,0.1)` and `c3:7679-7680`. `Event::Slip` routes at `route.rs:254`, but no `Sfx` maps to it, so the live event is silent.
- Fix: add the `Sfx` bridge to already-routed `Event::Slip`, plus the bundle's `v = 20` speed gate (`c3:38`, `:88-95`). Verify exact bundle lines, current slip emitter path, Event::Slip route/coverage, speed units/gate placement, and affected tests in feasibility-28 report/source before editing; flag any factual error if the report is wrong.
- Report says golden digest moves with no RNG spent; reproduce/measure and re-record golden only with dated attribution if truly affected, never relax assertions. Keep all other audio/sim behavior and landed slices unchanged. WaterShock count is owner-blocked; flying-props pool stays deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch will be created from merged #185 base when ready; current source is PR #185 head `708ff24`.
- Read `docs/reports/2026-12-18-next-slice-feasibility-28.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming; `route.rs`/`audio.rs` are already over 200 lines at HEAD, so keep growth minimal and record exact lines.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-18-next-slice-feasibility-28.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-peel-slip-sound.md`.
- Do not implement WaterShock count, flying props, wall Spark, deflect, `wild`, full alight, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix adding the `Sfx` bridge for already-routed `Event::Slip` and the verified bundle `v = 20` speed gate with exact citations; no new RNG and unrelated behavior unchanged.
2. Deterministic tests in existing/new <=200-line test module covering live slip emitting Slip sound above speed gate, silent below threshold / control, and audio coverage; keep existing route/audio/sim tests green without relaxing assertions; re-record golden only with dated attribution if measured change requires it.
3. Executed fail-on-old proof compiling against `708ff24`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed slip sound/gate; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-peel-slip-sound.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
