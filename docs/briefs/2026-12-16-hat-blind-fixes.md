# 2026-12-16 — implement the two bounded deferred arms: hat knock-off (row 58) and eye-shot blind (row 4)

## Why

The deferred-arms feasibility audit (`docs/reports/2026-12-16-deferred-arms-feasibility.md`) found two
bounded bundle arms behind the remaining deferred gaps: hat knock-off (row 58, `hatChance` 0.6 at
`c3:11160-11163`, `:11284-11312`) and arrow eye-shot blindness (row 4, `c3:3885-3894`, `:6056-6059`,
`:21612-21621`, `:16992`, `:21847-21853`). The other deferred arms (meat ramp, perch redirect, stuck
arrow, oil, alight flag) are large/no-state and stay recorded. Implement the two bounded arms to the
bundle, keeping the remaining residuals recorded honestly.

## What to do

Read the feasibility report sections 1 and 4 and the bundle lines first.

1. **Hat knock-off (row 58)**
   - Add `Unit::hatless: bool` (init false in both unit constructors/mk paths).
   - In `sim/explosion.rs` after the toss/knockback arm, replicate the bundle's hat roll for a body that
     was tossed or is a corpse: `(tossed || !alive) && rng.next_f32() < b.hat_chance`, set
     `hatless = true`, emit `Sfx::HatOff` at the unit through `w.sounds.emit_source`. Keep the RNG call
     order as the bundle (`c3:11160-11163`); the existing `Blast` descriptor already carries
     `hat_chance` (0.6 for Grenadier; check plasma/barrel/mine descriptors if wired through the same
     blast path and apply their bundle values 0.2/0.7/0.6 where bounded, else report).
   - Publish through `SnapMotion` → `battle/field.rs` → `visuals::Motion::hatless`; in
     `visuals/draw.rs` skip `PartKind::Hat`/`HatCone` layers when hatless; pass `hatless || burning > 0`
     to `effects/headgear.rs` / `effects/draw.rs` for a hatted corpse. The physical flying-hat pool
     (`t.hats`) has no counterpart: name that residual in the report/row rather than faking art.
   - Fail-on-old test: a Soldier inside a tossing `Blast { hat_chance: 1.0 }` ends with `hatless` true,
     last sound `Sfx::HatOff`, and draw layers contain no Hat/HatCone while body/eye layers remain.
   - Update row 58 text/bucket to say the roll, state, hatless drawing, corpse headgear and sound now
     match, with the flying-hat pool as the remaining accepted divergence (status stays `differs`).
2. **Eye-shot blind (row 4)**
   - Add `Unit::blind: bool` (init false; reset only on constructors/slot reuse as the bundle's
     `resettable` array does, never by time/treatment).
   - In `sim/projectile_arrow.rs` set `blind = true` on the eye-shot branch and replace the
     `target.is_none()` stand-in gate with `!blind` (`c3:3885-3894`); keep the +60 damage, target clear,
     hits increment and projectile removal.
   - Wire consumers: `sim/ai.rs` sight is 55 px when blind ahead of alert/climb (`c3:6056-6059`);
     no-target blind bodies wander/charge along `Unit::wander` at the bundle's run/walk-cap law with
     `wander += 0.9*rng.signed()*2` on a `0.02` tick (`c3:21612-21621`) using the existing wander
     field and bundle RNG order; disable away-from-fire avoidance while blind (`c3:16992`); on damage
     while blind and idle re-aim wander at the attacker and set the timer (`c3:21847-21853`). Read
     these bundle lines for exact formulas and skip any sub-rule whose prerequisite state truly does
     not exist, naming it with lines.
   - Fail-on-old tests: a `blind` Giant sees 55 px where the old code returns its declared alert range;
     an eye-shot arrow from behind at a Giant with a live target sets `blind = true` (old gate refuses);
     plus one test per wired consumer (wander/no-target at run/walk cap, avoidance off, on-damage
     re-aim).
   - Update row 4 text/bucket: blind status now matches; the arrow perch redirect, stuck-arrow decal,
     oil ignition and projectile alight flag remain deferred (row stays `differs`, accepted divergence).
3. **Pins and PARITY** — re-record affected determinism/e2e/fixture pins only with dated 2026-12-16
   attribution naming the hat/blind change; never relax. Report every pin and any scene outcome change.
   Update PARITY rows 4/58 (and matching section 3/summary text if any wording changes). Counts stay
   124 rows · 81 match / 36 differs / 1 missing / 6 invented · buckets 23/10/4 = 37 unless a row status
   changes (report honestly and script-check). Capture a hatless unit and blind? only if a snap state
   can show them without GUI launch; otherwise say a still cannot settle it and rely on tests.

## Proof

- Fail-on-old per item; production tests; re-record list with attribution; capture if bounded.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-hat-blind-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md`.

## Rules

- Files you own: `src/sim/unit.rs`, `unit_mk.rs`, `spawn_unit.rs`, `explosion.rs`, `specials.rs` /
  `specials_blast.rs` if blast descriptors need hat chance wiring, `snapshot_motion.rs`,
  `snapshot_rebuild.rs`, `battle/field.rs`, `visuals/motion.rs`, `visuals/draw.rs`,
  `battle/effects/headgear.rs`, `effects/draw.rs`, `projectile_arrow.rs`, `projectile_expire.rs`,
  `ai.rs`, `step.rs`, `step_move.rs`, `state.rs`, `snapshot*.rs` as needed for blind, their test
  modules, pinned tests requiring attributed re-records, `PARITY.md` rows 4/58 and matching summary/
  section 3 lines, the report. Do **not** touch `src/audio/**`, `src/ui/**`, `src/editor/**`,
  `src/battle/terrain*`, `tools/geom/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read`
  not `sed -n`, no python3. Never pipe a test run through `tail`; never wait on a background shell
  with `sleep`.

## Report

`docs/reports/2026-12-16-hat-blind-fixes.md`: both implementations with bundle lines, fail-on-old
proofs, pinned re-records with attribution, scene outcomes, remaining deferred arms named, row edits
and scripted counts, gate lines.
