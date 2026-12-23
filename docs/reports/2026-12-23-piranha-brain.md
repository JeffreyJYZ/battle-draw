# Piranha brain: stranded drain and hop, water target search, bite and school arms

Branch `fix/piranha-brain`, one tree, no worktree, no commit. Source bundle
`docs/research/assets/c3e6031.pretty.js`, read line by line.

## Bundle lines verified

- Piranha def and `init`/`brain`: `:5180-5435`. `init` `:5251-5254`, `brain`
  `:5255-5434`.
- Constants: `Fe = 260`, `Ge = 0.6`, `Be = Float32Array(2)`, `De =
  Int32Array(24)`, `Ue = 0.5`, `Ve = 0.6`, `ze` is the Piranha def itself
  (`:5175-5179`, `:5512-5513`).
- Helpers: school pair `Ye` `:5437-5477`, shore steer `Ke` `:5479-5508`, clamp
  `Xe` `:5509-5511`.
- Called helpers: `B.h` damage `T` (`:10990-11027`), `B.y` toss `Ot`
  (`:11325-11351`), `B.B` perch resolve `St` (`:11313-11318`), `E.d` length,
  `_t.b` state write (`:11554-11556`), `X.d.Strike`/`Splash`,
  `water.wetAt` (`:12250-12256`), `nearestWet` (`:12264-12300`), `pondAt`
  (`:12218-12224`), `queryRadius` (`:3434-3464`).

## Factual errors in the brief and the audit report

- Both say the Piranha brain has a **Flee arm**. It has none: `:5255-5434` never
  tests `Flee` and writes only `Idle`, `Engage`, `Charge` and `Advance`. A
  Piranha whose morale sets Flee has its state overwritten by the next brain
  tick. The port now does the same, and `a_fleeing_piranha_still_runs_its_brain_and_leaves_flee`
  pins it.
- The brief's step 3 omits the **frozen-prey arm** (`:5377-5407`), which is a
  real target source: with ice on the map and no wet prey, it looks for a
  living, grounded, frozen enemy on its own pond within 220.
- The brief lists "`q` splash/toss helpers". `q` is `qe`, the two-element
  scratch the school helper writes (`:5436`); it has nothing to do with the
  splash or the toss.
- The audit's "Ported: splash bite, 0.5 chance and 0.6 size
  (`src/sim/attack.rs:118-139`)" described the generic attack path. That path
  is now unreachable for a Piranha (its brain owns the bite) and the duplicate
  block was removed from `attack.rs`; the splash lives in `piranha_bite.rs`.

## Implementation

- `src/sim/piranha.rs`: `Piranha { last_victim, aim_gen, heading }`, its
  `Default` (`last_victim = -1`), `init`, `brain` dispatch and the stun hook.
  `init` stamps the spawn heading, draws `wander = rng.next()*TAU` and clears
  the victim lock. It is appended after the Alligator init pass in
  `battle_setup.rs`, so no other brush's stream moves.
- `src/sim/piranha_brain.rs`: the wet brain. A retained victim is kept while
  alive, wet and the same generation unless `(tick + i) % 6 == 0`; otherwise a
  grid scan over the hostile mask (cap 24, radius 260, wet and alive only,
  full-HP gate 170) takes the nearest. It then runs Engage and the bite at
  `radius + radius + 3`, Charge with school and shore steering, the frozen-prey
  Advance, or the wandering Advance with school alignment/cohesion and the
  heading fallback.
- `src/sim/piranha_stranded.rs`: dry drain `maxHp/7*dt`, the `0.6 *
  range(0.3,1)` timer seed, the `0.6 * range(0.6,1.5)` reset, nearest wet within
  40 else a random angle, and the toss `45 * range(0.6,1.2)` / `110 *
  range(0.7,1.2)`.
- `src/sim/piranha_helpers.rs`: the capped grid query in the bundle's
  `queryRadius` order, the school helper `Ye`, and re-exports.
- `src/sim/piranha_shore.rs`: `Ke` and `Xe`, split out to keep every file under
  200 lines.
- `src/sim/piranha_bite.rs`: `6 + 2*signed()` damage at the victim's snout
  origin, Strike, the 50 % Splash puff and sound, the attack pose and the
  `0.35 * range(0.8,1.2)` cooldown.
- `src/sim/step.rs`: Piranha dispatched at the brain point after the Alligator,
  plus a stun hook. `src/sim/unit.rs`, `unit_mk.rs`, `spawn_unit.rs`: one
  `piranha` field. `src/sim/terrain_mask_field.rs` and
  `terrain_mask_field_query.rs`: the bundle's pond labelling and `pondAt`,
  needed by the frozen-prey arm.

## Represented, not byte-identical

- The bundle keeps `face` and `heading` apart; this port has one drawn angle
  (`facing`). The Piranha's `heading` is stored in its own state at init, which
  is exact because this brain never writes it. The bite's snout origin uses the
  victim's `facing` as its heading, the same stand-in the Alligator bite uses.
- `B.B` resolves a perched body to its tree. Trees are terrain here, so the
  victim resolves to itself.
- The stun arm runs from the port's stun block, which sits before the reaction
  gate for every brush, while the bundle's reaction pause precedes the brain.
  The hook skips a rising body, matching the bundle's airborne skip.
- Pond ids are arbitrary labels; only equality between two points is read,
  which is what the bundle uses.

## Tests

Added `piranha_tests.rs` (8) and `piranha_hook_tests.rs` (5): init draw order,
heading stamp and the Soldier control; stranded drain; hop timer, toss speeds
and direction (nearest water and random); bite damage, splash position and
cooldown over both splash branches; victim retention and the 6-tick rescan; the
HP gate and nearest pick; Charge and Engage goals; the wander goal; the frozen
prey; the absent Flee arm; and a non-Piranha control.

- `cargo test --lib piranha`: 17 matched, 17 passed (13 new).
- `cargo test --lib water`: 106 passed, 1 ignored.
- `cargo test --lib attack`: 73 passed.
- `cargo test --lib battle`: 402 passed, 7 ignored.
- `cargo test --lib demo`: 31 passed.
- `cargo test --lib app_view`: 3 passed.
- `cargo test --lib golden_trajectory`: passed, digest unchanged. The golden
  drawing has no Piranha, so the init draw and the brain dispatch do not move
  it.
- `cargo fmt --check`: clean. `cargo clippy --all-targets`: no warnings.

## Fail-on-old

Sequential, with the Piranha dispatch removed from `step.rs` and every other
file untouched:

- `step.rs` sha256 before: `1f5faad699c7c06e4980430bf2faf1b3b30c518eeefb0e0d0a3b125f05d8c8cf`.
- `cargo test --lib piranha`: `6 passed; 11 failed`.
- `step.rs` sha256 after restoring the saved copy:
  `1f5faad699c7c06e4980430bf2faf1b3b30c518eeefb0e0d0a3b125f05d8c8cf` (byte-identical).
- The 11 failures are the four stranded/bite hook tests and the retention,
  Charge, Engage, wander, Flee, HP-gate and frozen-prey brain tests; the init,
  Soldier-control and three unrelated piranha-named tests still pass.
