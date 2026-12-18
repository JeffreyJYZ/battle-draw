# Remaining audio routing and key fixes

Implement the bounded slice recommended by `docs/reports/2026-12-18-next-slice-feasibility-25.md`: the four audio routing/key fixes from the exhaustive audit, starting with `flop`.

## Bundle behavior

- Report cheapest: `flop` (`c3:7283` `v(0.18,1,1,0.15)`) currently plays unnamed Thud `0.20/3/4/0.10` at `route.rs:229`. Verify exact bundle lines, current route/voice/key/preset mapping and reachable emitter before editing.
- Report says the remaining audio routing/key fixes total four. Read the complete list with exact bundle lines and production files in the feasibility-25 report; implement all verified bounded fixes in this lane if they share the same bounded audio files and no new infrastructure. If any requires new state/asset/infrastructure, stop and report the blocker and implement the verified subset.
- Note feasibility-25 correction: only the `e<0` Ricochet arm (`c3:7461`) of `hit-solid` is reachable; `T(e)` is false for `Who::NONE`. Keep all existing names, presets, gains, delays, layer counts, RNG and landed slices unchanged.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch will be created from merged #182 base when ready; current source is PR #182 head `4f8c132`.
- Read `docs/reports/2026-12-18-next-slice-feasibility-25.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no `echo` separators, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Run every shell command foreground only; never start a background shell for fmt, check, tests, or fail-on-old.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming; `route.rs`/`names.rs` are already over 200 lines at HEAD, so keep growth minimal and record exact lines.
- Run `cargo fmt` and `cargo fmt --check` foreground; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-18-next-slice-feasibility-25.md`, prior reports/briefs, unrelated source files, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-audio-routing-key-fixes.md`.
- Do not implement wall Spark, deflect, `wild`, WaterShock, full alight, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production changes adding verified `flop` row/voice/routing and other verified bounded routing/key fixes from the report, with exact citations and no unrelated audio changes.
2. Deterministic tests in existing/new <=200-line test module covering flop and each added fix plus unaffected controls; keep existing route/audio/sim tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against merged #182 base (source tree equals `4f8c132`): temporarily restore old production mapping, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record these landed fixes; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-audio-routing-key-fixes.md` with production summary, bundle lines, foreground test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, line-cap notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
