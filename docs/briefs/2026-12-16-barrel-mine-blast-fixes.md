# 2026-12-16 — fix the Barrel and Mine blast paths (route through `explosion::explode`)

## Why

The read-only Barrel/Mine blast audit (`docs/reports/2026-12-16-barrel-mine-blast-audit.md`) found one
blast applier `Q` in the bundle (`c3:11103-11205`) called by Grenadier, Barrel (`:18233`) and Mine
(`:20065`), while ours has `explosion::explode` (Grenadier/plasma), `specials_blast::blast` (Barrel, only
radius falloff) and a flat damage loop for Mine. Barrel r70/dmg110/floor0.2 match but push 260, stun 0.6,
noise radius 480, toss 540/230/0.3, hat 0.7, deep-water 0.4/toss rewrites, ice harm, blast-centre shield,
`Explosion` sound and +bodyRadius reach are absent; Mine is r9.45(trigger)/flat 110 instead of r46/dmg130/
floor 0.2/push 220/stun 0.5/noise 380/toss 520/150/0.35/hat 0.6, and lacks the same shared arms. Barrel/Mine
hat rolls 0.7/0.6 are currently unreachable. Larger/no-state arms stay deferred: mine arming fuse 0.4 s
and blast-driven mine chain-arm, Barrel ram/shot/burn fuses (touch trigger stands), peel slip, flying-hat
pool.

## What to do

Implement the bounded fix from the audit report §4 ("route both props through `explosion::explode`") and
the three small `Q` follow-ons so both props match the bundle's blast mechanics:

1. **Descriptors** (`src/sim/specials.rs`; adjust existing constants rather than duplicating where they
   exist): Barrel push 260, stun 0.6, noise radius 480, tossUp 540, tossSpeed 230, tossFrom 0.3, hat 0.7;
   Mine blast radius 46, damage 130, minFalloff 0.2, push 220, stun 0.5, noise radius 380, tossUp 520,
   tossSpeed 150, tossFrom 0.35, hat 0.6. Keep `MINE_RADIUS 9.45` as the trigger radius, separate.
2. **Barrel** (`specials_blast.rs`, `specials_apply.rs` re-exports/tests): `barrel_death` builds a `Blast`
   with radius 70, floor 0.2, damage 110, push 260, stun 0.6, noise 480, toss 540/230/0.3, hat 0.7,
   plasma false, owner -1 and calls `explosion::explode(w, pos, &b)`. Remove the old simplified
   `specials_blast::blast` once no production caller remains (keep any test helper only if needed and
   say why).
3. **Mine** (`blasts.rs`): replace the flat `apply_cause` loop at detonation with one
   `explosion::explode` per mine using the Mine `Blast` descriptor; keep the existing contact trigger and
   terrain removal (the arm/fuse/chain remain deferred as recorded).
4. **Shared `Q` follow-ons** (read bundle lines in report/audit):
   - Wet blast rewrites in `explosion.rs`: for non-plasma deep-water blasts multiply tossUp by 1.4,
     tossSpeed by 0.3, set tossFrom 0, and damage/push by 0.4 (`c3:11109-11119`).
   - Emit `Sfx::Explosion` once per `explode` with the bundle's `radius / scale` magnitude (`c3:11120`).
     If `Sfx::Explosion` needs a bridge to the existing `Event::Explosion`, you may add the minimal
     bridge lines in `src/audio/sfx.rs` and `src/audio/catalog.rs` (owned for this lane) plus update the
     audio coverage test; no other `src/audio` file changes.
   - Owner `-1` blast shield multiplier: `explode`/`apply_cause` must apply `1 - shield_block(target,
     blastCentre)` even when owner is -1 (`c3:10996-10998`, `:11138`); thread the blast centre through the
     damage call or add an adjacent helper without breaking existing melee/projectile callers.
5. **Tests (fail-on-old from report §4):** barrel padded reach (Soldier at 70+8.63-1 takes damage,
   velocity, stun), barrel noise + ice harm, barrel tossing victim loses hat + HatOff, mine reaches 46
   not 9.45 with 130 damage/falloff/push/stun at 40 px, wet barrel blow damped 0.4. Add a descriptor pin
   companion test, the shield-multiplier owner -1 test, the Explosion sound test and wet toss-rewrite
   test. No assertion relaxed.
6. **Pins/scenes:** these blasts change sim trajectories broadly (Barrel/Mine props, e2e, scenes,
   robustness). Re-record every affected determinism digest, fixture, e2e result and scene only with a
   dated 2026-12-16 attribution naming the Barrel/Mine blast fix; never relax. Report any scene whose
   outcome changes (do not fudge it) and every pin re-recorded. No capture is required if no snap state
   shows a blast; say so.
7. **PARITY:** update row 58 in the feature table and bucket line 58 per the audit's proposed text, but
   rewritten to state that the bounded blast routing/fields are now fixed and listing only the truly
   remaining deferred arms (mine arm fuse/blast chain-arm, Barrel trigger fuses/touch simplification,
   peel slip, flying-hat pool). Keep row 58 `differs` / accepted divergence; no new row. Script-check
   counts stay 124 rows · 81 match / 36 differs / 1 missing / 6 invented · buckets 23/10/4 = 37.

## Proof

- Fail-on-old per item; production tests; re-record list with attribution; scene outcomes.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-barrel-mine-blast-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md`; 200-line cap for changed/new files (pre-existing over-cap files
  reported not silently grown where avoidable).

## Rules

- Files you own: `src/sim/specials.rs`, `specials_blast.rs`, `specials_apply.rs`, `blasts.rs`,
  `explosion.rs`, `damage.rs`, `terrain_consts.rs` / `terrain.rs` only if constants live there,
  `projectile_expire.rs`, `water_fx.rs` if needed, `src/audio/sfx.rs` + `catalog.rs` + coverage test only
  for Explosion bridge, their test modules, pinned tests needing attributed re-records, `PARITY.md` row
  58 + bucket line, the report. Do **not** touch `src/ui/**`, `src/editor/**`, `src/battle/terrain*`
  rendering, `src/visuals/**`, `tools/geom/**`.
- No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a
  test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-16-barrel-mine-blast-fixes.md`: each change with before/after numbers, fail-on-old
proofs, pinned re-records with attribution, scene outcomes, deferred arms named, PARITY edits and scripted
counts, gate lines.
