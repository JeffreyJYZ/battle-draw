# Name ice-crack and ice-break voices with bundle gate rows

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-18-next-slice-feasibility-30.md`.

## Bundle behavior

- `IceCrack` and `IceBreak` already sound via PR #187 (`src/sim/ice_events.rs`, `src/audio/sfx.rs:89-96`, `catalog.rs:128-129`) but are unnamed: `route.rs:234-241` uses `plays_with(Preset::Splash, ...)` with `Key::Event`/`Key::Preset`.
- Bundle rows: `c3:7304` `ice-crack v(0.2,2,4)`, `c3:7305` `ice-break v(0.4,2,8)`; arms `c3:7485-7488` (IceCrack gain 1.2/0.8 vs 0.9/1.1, IceBreak `min(1.4,0.8+0.2n)` + `R(n)`); bank indices `c3:11635-11636` (33/34). Jitter default 0.08 per report; verify against bundle/source before using.
- Add `Voice::IceCrack`/`IceBreak` (preset Splash, not empty), `Id::IceCrack`/`Id::IceBreak` (COUNT rises by 2), `Rows::ICE_CRACK`/`ICE_BREAK`, gated entries, `Voice::gate()` arms; switch the two `route.rs` arms to named layers preserving existing gain/rate folds and delay/preset behavior. Follow the Slip/Splash/Steam pattern in the repo.
- No sim, RNG, bank, preset family, gain/rate fold change, or digest movement. WaterShock count stays owner-blocked; Spark, deflect, duck, full alight, flying props stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch from freshly merged main after PR #187 lands; current PR #187 head is `162b62c`.
- Read `docs/reports/2026-12-18-next-slice-feasibility-30.md` first for exact lines, files, tests, and fail-on-old recipe; verify every cited line against current tree and flag any factual error in the report.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every new source/test file <=200 lines; avoid unnecessary growth beyond the required entries in pre-existing large files (`names.rs`, `route.rs`), and list exact lines.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-18-next-slice-feasibility-30.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-ice-voice-names.md`.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix naming `IceCrack`/`IceBreak` voices with exact bundle gate rows and preserved folds; no unrelated changes.
2. Deterministic tests in new `src/audio/tests/ice_name_row.rs` (<=200 lines) mirroring `slip_name_row.rs`: route to `Key::Voice(_)`, preset Splash, gain/rate/delay, gate rows (0.2, 4, 2, 0.08) and (0.4, 8, 2, 0.08), `per_second` None, empty false, plus mixer priority/gain if bounded. Keep existing audio tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `162b62c`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) wording only; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-ice-voice-names.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
