# 2026-12-16 — implement the Mine arming fuse and blast-driven chain-arm (row 58 residual)

## Why

The Barrel/Mine blast fix (`docs/reports/2026-12-16-barrel-mine-blast-fixes.md`) routed Mine and Barrel
through the bundle's one `explosion::explode` applier, closing descriptors, reach, toss, noise, ice,
water, shield and sound. The mine audit (`docs/reports/2026-12-16-barrel-mine-blast-audit.md`, §1.3, §4
larger arm) still recorded the mine arming arm as deferred: the bundle's Mine has an arming state/fuse
and every blast arms nearby mines.

Read these bundle lines first: mine trigger/arm `c3:20037-20090`, `:20104-20108` (`m = 0.4` arm fuse at
`:20037`; MineArm sound; body mass/prop/airborne gates `:20067-20079`; blast-driven arm radius
`radius * 1.25` at `0.15 ± 0.08` s, called at `:11181`), plus any consumer of the mine timer in the step
loop. Quote exact lines in the report.

## What to do

Implement the mine arm state and blast chain-arm to the bundle:

1. Add per-mine runtime state (armed/fuse time) where it lives cleanly in this port — either fields on
   `Terrain` with defaults in every constructor/literal or a small side table in `World` keyed without
   breaking terrain removal/index shifts (choose the smaller clean change; do not break snapshots/tests).
2. Contact/trigger path (`blasts.rs::apply_mines`): read the bundle trigger exactly (body conditions,
   arm vs detonate, `m = 0.4` fuse and MineArm sound timing, what happens while armed, contact with an
   already armed mine, removal timing). Implement arming instead of instant detonation, emit the
   `MineArm` sound event when the bundle does (if `Sfx::MineArm` needs a minimal bridge in
   `src/audio/sfx.rs`, `catalog.rs` and coverage test, add only that; no other audio changes).
3. Blast chain-arm: in `explosion::explode` (after the bundle's own order/point; check `c3:11181`
   placement in `Q`) arm every unarmed mine whose terrain footprint is within `radius * 1.25` of the
   blast centre with the bundle's `0.15 ± 0.08` s delay and RNG draw order. Keep detonation through
   `explosion::explode` with the Mine descriptor already added.
4. Add fail-on-old tests: an unarmed mine is armed (not detonated) on contact, detonates after the fuse
   (MineArm event emitted once), a blast within `radius*1.25` arms a nearby mine at the bundle delay
   and it detonates later, a body outside the gates does not arm/trigger, and chain-arm RNG order.
   Confirm existing mine tests (behaviour_hazards, barrel_mine_blast_tests) with dated attribution if
   their timing changes; never relax assertions.
5. Re-record any affected determinism digest, e2e outcome, fixture, scene or robustness pin only with
   dated 2026-12-16 attribution naming the Mine fuse/chain-arm change; report every pin and any scene
   outcome change or failure (do not fudge). If a capture is possible via an existing snap state show
   it, otherwise say a still cannot settle it.
6. Update PARITY row 58 and bucket 58 text to state the mine arm fuse, MineArm sound and blast chain-arm
   now match, leaving the truly remaining deferred arms (Barrel ram/shot/burn fuses behind the touch
   trigger, peel slip from blasts, flying-hat pool). Status stays `differs` / accepted divergence; no new
   row. Script-check counts remain 124 rows · 81 match / 36 differs / 1 missing / 6 invented · buckets
   23/10/4 = 37 unless something truly changes.

## Proof

- Fail-on-old actually executed (production temporarily reverted via git-show copies/apply -R, tests
  fail, restore byte-identical and verify checksum; never git reset/checkout/stash/clean); tests.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-mine-fuse-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md`; 200-line cap on changed/new files (pre-existing over-cap files
  reported, avoid growing them where possible).

## Rules

- Files you own: `src/sim/terrain.rs` (and terrain consts/fields as needed), `src/sim/blasts.rs`,
  `src/sim/explosion.rs`, `src/sim/world.rs`/constructors/snapshot files only for the new mine state
  plumbing, `src/sim/specials.rs` constants, `src/audio/sfx.rs` + `catalog.rs` + `coverage.rs` only for
  the MineArm bridge, their test modules, pinned tests needing attributed re-records, `PARITY.md` row 58
  + bucket line, the report. Do **not** touch `src/ui/**`, `src/editor/**`, `src/battle/**`,
  `src/visuals/**`, `tools/geom/**`, other audio files.
- No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a
  test run through `tail`; never wait on a background shell with `sleep`; never run bare `true`.

## Report

`docs/reports/2026-12-16-mine-fuse-fixes.md`: bundle lines, state design, each change before/after,
executed fail-on-old failures, pin re-records/attribution, scene outcomes, PARITY edits and scripted
counts, deferred arms, gate lines.
