# 2026-12-16 — Barrel fuse side table (bounded slice) and row 58 wording corrections

## Why

The row-58 residuals feasibility report (`docs/reports/2026-12-16-row58-residuals-feasibility.md`)
found the full Barrel trigger set large/deferred (Barrel is a movable prop unit in the bundle with
hp 45, momentum, oil, burn and shot penetration), but named one bounded slice cloned from the
proven `mine_fuses` pattern: replace the instant touch trigger with a fixed 3.5 s fuse table (S(),
`c3:18255-18263`, fixed `aimY = time + 3.5`, not 2.1–4.9), keep the 70 px chain, and delay the shot
path through the same table; peel-fling and flying-hat pool remain large. The report also corrects
two wording errors: `c3:11182` flings peels (not unit slip; reach `radius*1.2`, speed 420) and the
barrel fuse is fixed 3.5 s (`3.5 × range(0.6,1.4)` is never computed by the bundle).

## What to do

Read the feasibility report §1 and §5 and the bundle lines before coding.

1. **Bounded Barrel fuse slice** (`src/sim/blasts.rs`, `explosion.rs`/`world.rs` as in report §1):
   - Add `World::barrel_fuses: Vec<(Vec2, f32)>` keyed by barrel centre, init at spawn/clear on
     snapshot rebuild like `mine_fuses`; a small helper table (same shape as `mine_state.rs`; reuse
     or clone cleanly) arms `min(existing, 3.5)` and ticks fuses each pass.
   - `apply_barrels`: replace the instant touch detonation (`any alive !airborne within 8 px`) with
     arming the touched barrel for the fixed 3.5 s fuse; decrement per tick and only on expiry remove
     the terrain and call `specials_apply::barrel_death`; keep the existing 70 px barrel-to-barrel
     chain (chained barrels may arm/detonate through the same path as the bundle permits; check lines).
   - `apply_barrel_shot`: route the shot detonation through the same fuse table instead of an
     immediate call. If the bundle's exact shot arm (4.5 / 9 s at 60% for penetrating shots) can be
     implemented without new penetration/armour state, do it and cite lines; otherwise use the fixed
     3.5 s slice and state the residual precisely in the report/row. Never claim full trigger parity.
   - Add fail-on-first-pass tests: a body touching a barrel leaves it present with a fuse/arms, it
     detonates after 3.5 s (terrain gone, one Barrel Blast sound/damage) not on tick 1; a shot does
     not detonate on impact tick but after the fuse; the 70 px chain still triggers as expected.
   - Re-record any affected terrain/demo/fixture/robustness pins only with dated 2026-12-16
     attribution naming the fuse slice; never relax. Report any scene outcome change; no capture if no
     snap state shows barrel timing.
2. **PARITY wording correction** (row 58 feature table and bucket line 58 in section 3): apply the
   report §5 replacement text, updated to state that the bounded fixed-3.5 s touch/shot fuse slice is
   now live while the full trigger set (self-speed/ram momentum, burn, hp/placeholder, shot 4.5/9 s at
   60%, oil field) stays deferred; fix peel wording to blast-flung peels (no motion state); mention
   Barrel is a bundle unit with hp 45 unused / `Terrain::hp` present unused here. Row stays `differs` /
   accepted divergence; no new row; counts unchanged: 124 rows · 81 match / 36 differs / 1 missing /
   6 invented · buckets 23/10/4 = 37; script-check.

## Proof

- Executed fail-on-old (revert production bytes via git show/patch, tests fail, restore byte-identical
  checksum; never git reset/checkout/stash/clean); production tests; re-record list with attribution.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-barrel-fuse-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md`; 200-line cap on changed/new files (pre-existing over-cap files
  avoid growth).

## Rules

- Files you own: `src/sim/blasts.rs`, `src/sim/explosion.rs`, `src/sim/world.rs`/snapshot rebuild only
  for the fuse table, `src/sim/mine_state.rs` only to share a generic table if clean, `src/sim/
  specials.rs`, their test modules/new tests, pinned tests needing attributed re-records, `PARITY.md`
  row 58 + bucket 58, the report. Do **not** touch `src/ui/**`, `src/editor/**`, `src/audio/**`,
  `src/battle/**`, `src/visuals/**`, `tools/geom/**`.
- No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a
  test run through `tail`; never wait on a background shell with `sleep`; never run bare `true`.

## Report

`docs/reports/2026-12-16-barrel-fuse-slice.md`: bundle lines, design, before/after timings, executed
fail-on-old failures, pin re-records/attribution, scene outcomes, PARITY edits and scripted counts,
what still stays deferred, gate lines.
