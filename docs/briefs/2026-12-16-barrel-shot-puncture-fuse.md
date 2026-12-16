# Barrel shot-puncture fuse slice

Implement the bounded Barrel shot-puncture fuse arm recommended by `docs/reports/2026-12-16-next-slice-feasibility.md` on merged main `74eff67`.

## Bundle behavior

- Shot impact on a barrel arms the existing fuse table instead of detonating on impact.
- `c3:18235-18244`: shot impact arms only on the 60% gate; fuse is 4.5 s when `penetration > 2`, otherwise 9 s; arrows always arm 9 s.
- Barrel density is 2 at `c3:18109`; the port already computes penetration-vs-threshold comparison at `src/sim/projectile_step.rs:151-155` (`p.pen > tt`), so the earlier claim that this arm needs missing armour-at-impact state is wrong. Use existing `Projectile::penetration` and density data; do not invent new armour state.
- Reuse `World::barrel_fuses`, `World::barrel_heat`/`barrel_state` helpers where appropriate, and keep fuse scanning/pruning O(terrains+fuses), never per-body rescans (see `docs/reports/2026-12-16-barrel-fuse-slice-performance.md`).
- Keep touch fuse (fixed 3.5 s), 70 px chain arm, and non-shot behavior unchanged.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/barrel-shot-puncture` at `74eff67`.
- Read `docs/reports/2026-12-16-next-slice-feasibility.md` first for bundle lines, code paths, and test targets; flag any factual error you find in it.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Do not touch `docs/reports/2026-12-16-next-slice-feasibility.md`, other existing reports, or unrelated source files. New deliverable report path: `docs/reports/2026-12-16-barrel-shot-puncture-fuse.md`.
- Do not alter `mine_state.rs`, `specials.rs`, or unrelated fuse behavior.

## Deliverable

1. Production implementation of the shot-puncture barrel fuse arm with exact bundle citations in comments/report where useful.
2. Tests in existing barrel fuse/shot test modules covering: 60% arm gate, penetration > 2 gives 4.5 s, penetration <= 2 gives 9 s, arrows always 9 s, already-armed fuse not reset/changed by later shot, and shot no longer detonates instantly. Keep all existing tests green and do not relax pins.
3. Executed fail-on-old proof for the new behavior: temporarily restore only old production logic, run the targeted new tests and capture the exact failing output, then restore production logic byte-identically (record checksum before/after). Never leave reverted production.
4. Update `PARITY.md` row 58 and bucket wording to reflect the landed shot-puncture arm and remaining deferred arms; counts must remain script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-16-barrel-shot-puncture-fuse.md` with production summary, bundle lines, fail-on-old evidence, pin/test results, PARITY wording and scripted counts, performance notes, and gate block.

## Verification

- Run `cargo fmt` and `cargo fmt --check`.
- Run targeted tests; never pipe test output through `tail`/`rg` (redirect to a log and read `test result:` after completion).
- Run `cargo test --lib --no-run` then relevant tests as needed for fail-on-old proof.
- Start the full gate with `scripts/gate.sh > /tmp/bd-barrel-shot-puncture-gate.log 2>&1; echo GATE_EXIT=$?` using `background: true`, and wait for its completion notification without polling. Record `GATE_EXIT=0` and all three `test result:` lines in the report. If the gate hangs or fails, diagnose and fix the production issue; do not report success early.
- Verify line caps with `wc -l` on changed/new files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
