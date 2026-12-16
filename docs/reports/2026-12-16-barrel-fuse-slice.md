# 2026-12-16 — bounded Barrel fuse slice and row 58 wording

Implementation of `docs/briefs/2026-12-16-barrel-fuse-slice.md`, using the verdict and
bundle lines in `docs/reports/2026-12-16-row58-residuals-feasibility.md`. Bundle references are
line numbers in `docs/research/assets/c3e6031.pretty.js` (`c3`). No capture, no commits, no
pushes. House rules kept: `rg`, `fd`, `read`, no `python3`, no piped test run, no sleep-and-wait.

## 1. Bundle lines the slice follows

- The Barrel descriptor is `c3:18086-18097`: radius 70, damage 110, minFalloff 0.2, push 260,
  stun 0.6, noiseRadius 480, tossUp 540, tossSpeed 230, tossFrom 0.3, hatChance 0.7.
- It is a **unit** with `maxHp 45`, `radius 9`, `mass 40`, `flammability 0.9`, `prop: true`
  (`:18098-18153`). Our barrel is a terrain with `Terrain::hp = 45` present but unused; the
  bundle unit's hp write path is not ported.
- The fuse arm is `S()` at `:18255-18263`: `prone = 1`, `heading = atan2(n,e)`,
  `vx/vy = 110 * dir`, `aimY = time + 3.5`, plus a Dust puff. **Fixed 3.5 s.** The
  `rng.range(0.6,1.4)` multiplier belongs to `A()` at `:18249-18254` (burn 1.3, lethal damage
  0.15, landing 0.045). `3.5 * range(0.6,1.4) = 2.1-4.9` is never computed by the bundle.
- The four other arms stay deferred: burn (`:18161`), own speed `> 60` (`:18165-18166`), ram
  closing momentum 420 ground / 150 air-stun (`:18178-18190`), lethal damage `A(0.15)`
  (`:18220-18223`), landing `A(0.045)` (`:18245-18247`).
- Shot puncture is `:18235-18244`: `aimY = time + (penetrating ? 4.5 : 9)`, `aimX = 2/1`,
  arrows always arm, shots only when `rng.next() < 0.6`, and only while `aimY <= time`.
  There is no armour-at-impact value in this port, so the exact 4.5/9-at-60% arm is not
  implementable without new state.
- The blast applier `Q` at `:11103-11205` arms mines (`:11181`) and flings peels (`:11182`);
  it has no barrel-to-barrel chain call. The port's 70 px chain is a local approximation of a
  barrel within blast reach being damaged to death and re-armed by `A(0.15)`, so this slice
  keeps the 70 px reach but routes it through the fuse table with the same fixed 3.5 s arm.

## 2. Design and state

- `src/sim/world.rs`: `pub barrel_fuses: Vec<(Vec2, f32)>`, keyed by barrel centre next to
  `mine_fuses`, initialised in `World::new`. Removing one barrel never shifts another's timer.
- `src/sim/barrel_state.rs` (new, 99 lines): a clean clone of the proven `mine_state.rs`
  pattern with `arm` (min rule of `A()`, `:18252-18253`), `forget`, `prune`, `tick_fuses`,
  `chain_arm` and `BARREL_FUSE = 3.5`. It is declared as a module of `blasts.rs`, so no
  `src/sim/mod.rs` change was needed, and `mine_state.rs` was left byte-identical.
- `src/sim/blasts.rs`: `apply_barrels` now prunes, ticks fuses and detonates only expired
  barrels (remove terrain, `barrel_state::forget`, `barrel_state::chain_arm` with 70 px,
  `specials_apply::barrel_death`), then arms a touched barrel with the fixed fuse. The 8 px
  touch gate is unchanged. `apply_barrel_shot` arms the same table instead of calling
  `barrel_death` immediately; both projectile paths (`projectile_step.rs:121` and
  `projectile_arrow.rs:85`) keep their existing call site.
- `src/sim/snapshot_rebuild.rs` was not edited: `Snapshot::rebuild` reads a `&World` and owns
  no sim table, exactly as for `mine_fuses`. `barrel_state::prune` reconciles the table once
  per pass when a stroke or rebuild removes a barrel directly.

### Timing, before and after

| Path | Before | After |
|---|---|---|
| Grounded body within 8 px | barrel terrain removed and `barrel_death` called on that pass | `arm(pos, 3.5)` on that pass; terrain stays, one `Explosion` only on expiry |
| Shot or arrow crossing a barrel | `barrel_death` immediately, barrel removed, 70 px chain detonated in the same call | `arm(pos, 3.5)`; blast only after the fuse runs out |
| 70 px neighbour of a detonating barrel | detonated in the same `while changed` loop | `chain_arm` arms it with the same 3.5 s fuse; it blasts on its own expiry |
| Fuse value | none | `BARREL_FUSE = 3.5`; `SIM_DT = 1/60` f32 means the value reaches zero on the **211th** decrement (210 leaves a positive residue). The mine's 0.4 s similarly expires on its 24th decrement. |

## 3. Executed fail-on-old proof

Method: `cp src/sim/blasts.rs` to a scratch path and record `shasum -a 256`
(`978031163d276a7413a2650f4f456463d52e43e81c1251b826cda7a5d71eb5eb`); overwrite
`src/sim/blasts.rs` with `git show HEAD:src/sim/blasts.rs`
(`59ea565354b370a75cd2b7bc16daa3060137b252bd81bf72002a91cc4dff591b`); add only the
`#[path = "barrel_fuse_tests.rs"] mod barrel_fuse_tests;` declaration to the old file so the
new tests compile against old production; run the tests; restore from the scratch copy and
re-check the checksum. No `git reset`, `checkout`, `stash` or `clean` was used.

Against those old production bytes, `cargo test barrel_fuse_tests` exited 101 with
`test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 1555 filtered out`. The four
failures, each on a pre-existing public entry point, were:

- `touch_arms_the_barrel_without_detonating_on_the_first_pass`: "touch detonated the barrel on
  tick 1".
- `the_fixed_3_5_fuse_detonates_after_211_steps_not_on_touch`: "the 3.5 s fuse expired early".
- `a_shot_arms_the_fuse_and_detonates_only_after_it_expires`: "the shot detonated the barrel on
  its impact tick".
- `the_70px_chain_arms_neighbours_through_the_same_fuse`: "tick 1 detonated a chained barrel".

Restored `src/sim/blasts.rs` from the scratch copy with checksum
`978031163d276a7413a2650f4f456463d52e43e81c1251b826cda7a5d71eb5eb`, byte-identical to the
file before the proof. The proof preceded the section 8 performance fix; the final post-fix
`blasts.rs` hash is `74904c487ed790afd492dd7374e83954942fe39ded2801f4c7082661cf79b909`, and
the four fuse tests were re-run after that fix as part of the final gate.

After restoring byte-identically, `cargo test barrel_fuse_tests` exited 0 with
`test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1556 filtered out`; all four
fail-on-old names passed, plus `test result: ok. 0 passed; ...; 48 filtered out` for the binary
target. The one-test filter count differs from the old run (1556 vs 1555) because the restored
file declares `barrel_state` with its own `barrel_fuse_is_the_fixed_3_5_seconds_of_s` test.

## 4. Pin re-records and attribution

Every re-record below keeps its original assertions and adds only the tick advance the fuse
requires. No threshold, radius, damage or reach was relaxed.

- `src/sim/barrel_shot_tests.rs` (doc comment plus two loops): the shot arms on impact and the
  barrel blasts after 211 `apply_barrels` passes. `a_shot_that_reaches_a_barrel_detonates_it`
  keeps the near/mid/far falloff assertions and the projectile-consumed assertion;
  `a_second_shot_finds_the_barrel_gone` still checks the second shot finds no barrel.
  Attribution: "Re-recorded 2026-12-16 for the fixed-3.5 s Barrel fuse slice".
- `src/sim/battle_tests_water_pace.rs` `barrel_dies_when_stepped_on`: 212
  `terrain_hazards::apply` passes (one arm plus 211 fuse decrements) replace the single pass.
  Same "barrel not consumed" and "blast did no damage" assertions.
- `src/sim/behaviour_hazards_tests.rs` `a_barrel_blasts_its_radius_and_spares_what_is_outside`:
  212 `Battle::tick` calls replace the single tick; bodies are already stunned in place by
  `add`, so the same falloff geometry is measured. Same near/mid/far and damage-cap assertions.
- `src/sim/specials.rs` was reverted to its HEAD bytes (200 lines); the fuse constant lives in
  the new `barrel_state.rs`, so no specials pin moved.

New fail-on-old tests: `src/sim/barrel_fuse_tests.rs` (four tests: touch arms without blast,
3.5 s fuse after 211 decrements, shot arms without impact blast, 70 px chain through the same
table) and `src/sim/barrel_state.rs`'s `barrel_fuse_is_the_fixed_3_5_seconds_of_s`. All read
only pre-existing public entry points except the constant test, which lives in a module the
old file does not declare.

Line caps: `blasts.rs` 188 (after the section 8 fix), `barrel_state.rs` 99, `barrel_fuse_tests.rs` 149, `specials.rs`
200. `world.rs` is a pre-existing 255-line file (251 at HEAD) and grew only by the required
field declaration, its two doc lines and its `World::new` init.

## 5. Scene outcomes

The only scene-level change is timing: a touched or shot Barrel stays on the field for about
3.5 s before its blast instead of vanishing on that tick. `SNAP_STATE_TABLE` in
`src/demo.rs:382-416` has no barrel-timing state (`terrain-field` is an authored static field
and `running-battle` does not pin a barrel detonation), so no capture was taken. The three
re-recorded tests above are the executed scene-level evidence; the `blast_scrum` fixture in
`src/ui/result_reconcile_tiles_tests.rs:55` still reaches its result and its tiles derive from
the kill log, so no pin there moved.

## 6. PARITY edits and scripted counts

- Row 58 (section 2): source list now names `sim/blasts.rs` and `sim/barrel_state.rs` instead
  of the stale `sim/blasts.rs:49-95`. The trailing divergence text now states the live bounded
  fixed-3.5 s touch/shot/70 px chain fuse table, the fixed 3.5 s `S()` versus the never-computed
  2.1-4.9 s roll, the Barrel's bundle `hp 45` unused / `Terrain::hp` present but unused, and the
  deferred self-speed, ram, burn, hp/landing and exact 4.5/9-at-60% shot arms. Peel wording is
  corrected to **blast-flung peels** (`c3:11182`, module 1075 `:102-118`, reach `radius * 1.2`,
  speed 420, no peel velocity/spin state), not "peel slip from blasts"; the unit-on-peel slip
  pass is already live. Status stays `differs`.
- Bucket 58 (section 3): tail now says the ram/shot/burn/hp fuses are deferred beyond the live
  fixed-3.5 s fuse slice, names blast-flung peels with no motion state, and the flying-hat pool
  with only the `hatless` bit live. Status stays `differs` / accepted divergence. No new row.
- Script check (`bun` parsing `PARITY.md` section 2 and section 3 tables):
  section 2 has **124 rows** (121 numeric ids plus `80a`, `80b`, `80c`); statuses
  **81 match / 36 differs / 1 missing / 6 invented** (`81+36+1+6 = 124`). Section 3 has
  **37 buckets** (36 differs + 1 missing) split **23 accepted divergence / 10 accepted by the
  rule / 4 deliberate additions** (`23+10+4 = 37`). Counts are unchanged.

## 7. Still deferred

The full Barrel trigger set remains deferred: self-speed and ram momentum require making a
static terrain body movable (prone, heading, vx/vy), burn and hp/landing fuses need a terrain hp
write path and a burn flag, the shot's 4.5/9 s at 60 % arm needs projectile penetration and
armour-at-impact state, and the oil leak/death/ignite arms need an oil field that does not
exist here. Blast-flung peels need a peel motion layer and a draw path, and the physical
flying-hat pool needs a sim-to-battle effect pool. None of those is claimed as implemented.

## 8. Performance fix found in the gate

The first full gate stalled on `four_thousand_strokes`. Its measurement, localisation and
production fix are in `docs/reports/2026-12-16-barrel-fuse-slice-performance.md`, split out to
keep this report under the 200-line cap. Headline numbers: HEAD 54 s, unoptimized slice >300 s
timeout, optimized slice 37 s, all with no test weakened or fixture changed.

## 9. Gate

`cargo fmt` then `cargo fmt --check` both exited 0 with no output. One unpiped
`scripts/gate.sh > /tmp/bd-barrel-fuse-gate.log 2>&1` produced **GATE_EXIT=0**. All three
`test result:` lines in that log:

- `test result: ok. 1543 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 306.03s`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 50.50s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

No `FAILED`, `error` or panic line appears. `sim::robustness_tests::four_thousand_strokes` and
`random_drawings_stay_finite` both reported `... ok`. Final production checksums
(`shasum -a 256`): `blasts.rs` `74904c487ed790afd492dd7374e83954942fe39ded2801f4c7082661cf79b909`,
`barrel_state.rs` `8d6983419af904e2c75b61863dc08a900a19c2e1d06e0571bb9a5aee95489f60`,
`world.rs` `35028eb68aa2ff31b4b7eb873167b76484b6d4870f7ba8e06b4616c7eea0c4e7`,
`specials.rs` `1dc846ff4b81c92f42b2d8307a2f4ba36c86fa5abac96994c32071300bc8c303` (identical
to HEAD). No commit, no push.
