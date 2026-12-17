# Row 28 per-def iceGrip phase 1

Implement the bounded row 28 per-def `iceGrip` phase recommended by `docs/reports/2026-12-17-large-slice-decomposition.md` on merged main `8a0d1cd`.

## Bundle behavior

- Per-definition `iceGrip` literals: Dragon 1 (`c3:1446`), Cavalry 0.05 (`:15614`), Ape 1 (`:17248`), Giant 1 (`:21359`), Cheetah 0.6 (`:23146`).
- Ice grip law at `c3:17005-17010`: `(max(g, 0.35), g)` — verify exact application in the report and source before editing.
- Phase 1 scope from report: optional `ice_grip` field in `defs.rs` and the five JSON rows; move `grip_for` out of the 200-line `motion.rs` into new `motion_grip.rs`; add deterministic tests driving `motion::apply` on a live ice sheet. Roughly 140 changed lines total.
- Keep non-ice movement and all existing motion behavior unchanged. Later row 28 phases (`c3:6523`, `:23891`) stay deferred and recorded. No art, no capture, no new pool.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/ice-grip-per-def` at `8a0d1cd`.
- Read `docs/reports/2026-12-17-large-slice-decomposition.md` first for exact bundle lines, code paths, test targets, and design; flag any factual error you find in it.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-17-large-slice-decomposition.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-ice-grip-per-def.md`.
- Do not alter unrelated movement, flame, projectile, or oil behavior.

## Deliverable

1. Production implementation of per-definition `ice_grip` and the bundle ice grip law, with `motion_grip.rs` split to keep files <=200 lines.
2. Data updates: optional field in `defs.rs` and five JSON rows matching exact bundle values; verify loader/deserializer and existing data tests.
3. Tests covering: each of the five per-def values on live ice; the `(max(g, 0.35), g)` law; non-ice movement unchanged; any default/fallback behavior. Keep existing tests green and never relax assertions.
4. Executed fail-on-old proof compiling against `8a0d1cd`: temporarily restore old production logic, run the targeted new test(s), capture exact failing output (first per-def velocity assertion), then restore production byte-identically with checksum before/after. Never leave reverted production.
5. Update `PARITY.md` row 28 and relevant bucket wording to record this landed phase and the remaining deferred row 28 pieces; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
6. Write `docs/reports/2026-12-17-ice-grip-per-def.md` with production summary, bundle lines, fail-on-old evidence, pin/test results, PARITY wording and scripted counts, performance notes, and gate block.

## Verification

- Run `cargo fmt` and `cargo fmt --check`.
- Run targeted tests; never pipe test output through `tail`/`rg` (redirect to a log and read `test result:` after completion).
- Start the full gate with `scripts/gate.sh > /tmp/bd-ice-grip-per-def-gate.log 2>&1; echo GATE_EXIT=$?` using `background: true`, wait for its completion notification without polling. Record `GATE_EXIT=0` and all three `test result:` lines. Diagnose/fix any hang or failure rather than reporting early.
- Verify line caps with `wc -l` on changed/new files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
