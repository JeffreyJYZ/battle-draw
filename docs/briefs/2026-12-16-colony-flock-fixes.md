# 2026-12-16 — fix the four unrecorded mismatches the rows 11–21 audit found

## Why

The read-only audit of PARITY rows 11–21 (`docs/reports/2026-12-16-colony-flock-audit.md`) confirmed rows 12,
14, 15, 16, 17, 18 and 19 clean, and found four unrecorded mismatches in rows that claimed a match:

1. **Row 11, flock steering** (`c3:16713-16945`, our `sim/flock.rs:25-97`):
   - Separation reach: bundle `personalSpace * (ownRadius + neighbourRadius)` (`:16863-16865`, `:16779`); ours
     `max(separation, personalSpace*2r, 2r)` (`flock.rs:38-41`), e.g. Soldier 38 px vs bundle 21.58 px.
   - Separation scope: bundle gates only alignment/cohesion on type+cohort; separation still feels other types
     and factions subject to its filters (dead/leaping/climbing, different-faction underfoot + radius ratio >
     `T=6`, low-lying vs ordinary except props, same-colony hill/indoors). Ours drops different-def and
     different-cohort neighbours for everything (`flock.rs:54-59`).
   - Alignment baseline: bundle subtracts the **post-separation** accumulator `qt` (`:16931` runs before
     `:16939`); ours subtracts the entry goal (`flock.rs:90-91`), up to 17.1 px/s off for a Soldier.
   - `idleSpread`: bundle divides alignment and cohesion by `le^2` where `le = idleSpread` in `Idle`
     (`:16935`, `:16938`, `:16940`), declarations at `c3:1481`, `:13873`, `:17280`, `:21393`, `:22508`,
     `:23156`; ours hardcodes 1.0 (`flock.rs:16,88`). Latent today because `IDLE` never calls `steer`, but
     implement it faithfully.
   - The existing test `ai_flock_tests.rs::flock_ignores_a_different_unit_type` pins the old wrong behaviour.
2. **Row 13, water armour** (`c3:10990-11004`, `:12250-12256`, our `sim/damage.rs:69-74,110-115`): the bundle
   gate is `wetAt` (no grid / `z>0` / `climb!=0` -> false; aquatic uses `depthUnder`, others `depthAt`; both
   need `>= 0.05`). Ours is a Water-terrain footprint test with no airborne, climb or depth gate, so an
   airborne Alligator hit by a blast takes half damage here and full damage in the bundle.
3. **Row 20, alarm pour** (`c3:4639-4659`, `:4710-4733`, our `sim/colony_pour.rs:60-85`): the bundle's alarm
   arm checks only `indoors > 0`; `Qt < 15` is in the forage and corpse arms (`:4665`, `:4670`), and the pour
   helper `le` has no cap. Ours breaks at `LIVE_CAP 15` (`:73-75`), so a colony with reserve above 15 stops
   defending early.
4. **Row 21, alarm foe record** (`m527:356-371`, our `damage.rs:191-198`): the bundle's ant `onDamaged` hook
   arms the alarm and records the attacker when the ant is within `M + L = 170` px of the colony centre or is
   already defending. Ours routes ant damage only to `ant::retreat_on_damage`, so a hill-sparing hit on an ant
   raises neither alarm nor foe record.

## What to do

Implement all four to the bundle's rules, driving production paths, in this order. Before writing code read
the bundle ranges cited above and the audit report's per-row details; where the bundle has a filter whose
state this port lacks (e.g. no lurking/blind concept), implement what has a real counterpart and name any
filter you could not map with lines rather than inventing state.

1. **Flock steering** (`sim/flock.rs`, defs, unit-stats if `idleSpread` is absent): separation reach
   `personalSpace*(own+neighbour radius)`; type/cohort gate only for alignment/cohesion; other bundle filters
   as far as the sim's state supports; alignment baseline post-separation; `idleSpread^2` divisor with every
   bundle declaration transcribed. Rewrite the wrong test and add fail-on-old proofs: Soldier with a same-type
   neighbour 30 px away gets no separation (today ~8 px/s); an Ape 5 px from a Soldier bends the Soldier's
   steer (today zero); alignment uses post-separation baseline.
2. **Water armour** (`sim/damage.rs` and any helper it shares; check `fire.rs`/`stance.rs` callers of
   `damage::wet`): make `wet` follow `wetAt` exactly (reuse existing depth helpers; do not duplicate math).
   Fail-on-old: an airborne Alligator over water hit by a blast loses full damage, not half; a grounded
   Alligator at depth >= 0.05 still halves; a unit off-water / climbing gets no reduction.
3. **Alarm pour** (`sim/colony_pour.rs`): remove the `LIVE_CAP` break from the alarm arm only (keep the cap
   wherever the bundle has it in forage/corpse if this port uses it there). Fail-on-old: a colony with 20
   reserve and 15 live poured one tick past `next_pour` rises to 16.
4. **Ant damage foe record** (`sim/colony_defend.rs`, `colony.rs`, `ant.rs`/`damage.rs`): on ant damage, when
   the attacker is within 170 px of the colony centre or the ant is already defending, arm `alarm_until` 5 s
   and set `colony.foe` to the valid attacker (and still run `retreat_on_damage`). Fail-on-old: a settled
   colony's ant within 170 px damaged by a known attacker while the hill is untouched ends with
   `colony.foe == Some(attacker)` and `alarm_until == time + 5`.

**Pinned behaviour:** these four change sim trajectories. Re-record determinism digest(s), e2e outcomes,
scene results, robustness seeds and fixtures only with a dated comment attributing the change (2026-12-16
flock steering / wetAt / alarm pour / ant foe record), never relax an assertion; report every pin re-recorded.
If a scene's outcome changes and its own doc no longer holds, report the broken scene with lines rather than
fudging its numbers.

**PARITY:** update rows 11, 13, 20 and 21 in both tables with the audit-confirmed text and what is now fixed
and verified; if all four now match the bundle, they stay `match` and the section 3 buckets and summary
counts are unchanged — script-check: 124 rows, match 93 / differs 24 / missing 1 / invented 6, buckets
14/7/4 = 25 = differs + missing. If any item stays divergent, record it precisely and update counts honestly.

## Proof

- Per item: the fail-on-old demonstration (revert line, show failure, restore), the production tests.
- Re-record list with each attribution comment quoted; scene outcomes checked.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-colony-flock-fixes-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md` after the row edits.

## Rules

- Files you own: `src/sim/flock.rs`, `src/sim/ai_flock_tests.rs`, `src/sim/defs.rs`, `src/sim/defs_table.rs`,
  `assets/data/unit-stats.json`, `src/sim/damage.rs`, `src/sim/colony_pour.rs`, `src/sim/colony_defend.rs`,
  `src/sim/colony.rs`, `src/sim/ant.rs`, `src/sim/hill.rs`, `src/sim/step_move.rs` if needed, their test
  modules, tests that must be re-recorded with attribution, and `PARITY.md` rows 11/13/20/21 (and matching
  section-3 lines if a row status changes). Do **not** touch `src/ui/**`, `src/audio/**`,
  `src/battle/terrain*`, `tools/geom/**`, `src/editor/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not
  `sed -n`, no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-16-colony-flock-fixes.md`: each fix with before/after numbers, fail-on-old proofs,
re-recorded pins with attribution, scene outcomes, any deferred filter with lines, row edits and counts.
