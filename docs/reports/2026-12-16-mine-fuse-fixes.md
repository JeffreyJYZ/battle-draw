# 2026-12-16 — Mine arming fuse and blast-driven chain-arm

Implementation of `docs/briefs/2026-12-16-mine-fuse-fixes.md`, following the read-only
`docs/reports/2026-12-16-barrel-mine-blast-audit.md` (§1.3, §4 larger arm) and the bounded fix in
`docs/reports/2026-12-16-barrel-mine-blast-fixes.md`. Bundle lines are
`docs/research/assets/c3e6031.pretty.js` (`c3`). No commits, no pushes, no GUI launch, no capture.

## 1. Bundle lines read

- `c3:20036-20054`: `f = 0.7` (mass), `m = 0.4` (arm fuse), `v = 1.25` (chain radius), `y = 0.15`,
  `w = 0.08` (chain jitter); mine descriptor `x` is radius 46 / damage 130 / floor 0.2 / push 220 /
  stun 0.5 / noise 380 / toss 520,150,0.35 / hat 0.6.
- `c3:20059-20066` (`M`, the mine step): `if (e.armed > 0) for (let n = 0; n < e.high; n++) { if
  (0 === e.alive[n] || e.fuse[n] < 0) continue; if (((e.fuse[n] -= r.a), e.fuse[n] > 0)) continue;
  const c = e.x[n], l = e.y[n]; (e.remove(n), Object(o.i)(t, c, l, x, -1)); }`. Removal precedes the
  shared applier call; owner is `-1`.
- `c3:20067-20079`: body scan requires `alive`, `hp > 0`, `z <= 0`, `vz <= 0`, `!leaping`,
  `climb === 0`, `mass >= 0.7`, not the `d.b` case, not a prop, then `E(t, u.x[i], u.y[i],
  u.radius[i], u.type[i])`.
- `c3:20080-20087` (`E`): `h.nearest(e, n, o + c.b, !0)`; on a hit `h.arm(d, m)` and
  `t.sounds.emit(l.d.MineArm, h.x[d], h.y[d], 1, r)`. It arms the **nearest unarmed** mine, one per
  qualifying body, and sounds at magnitude 1.
- `c3:20104-20108` (`T`): `r.within(e, n, o * v, S); for (const e of S) r.arm(e, y + t.rng.signed() *
  w)`. No sound. `c3:14499-14519` (`within`) skips mines with `fuse >= 0`, so armed mines keep their
  earlier fuse; `c3:14467-14470` (`arm`) takes `min(existing, new)` and only increments `armed` once.
- `c3:11181`: `t.mines.count > 0 && Object(x.b)(t, e, n, l.radius)`, after the unit loop and walls,
  before the noise splat and water FX. Module 615 export `b` is `T` (`c3:20027-20029`); the same
  `Q` is module 399's `i` (`c3:10904-10906`), called by Mine's fuse expiry (`c3:20065`).
- `c3:10858`: `r.a = 1 / 60`, the fuse decrement per tick. `c3:14370-14371`: `c.b = 9.45 + 4 =
  13.45`, the nearest-mine pad (`:526` export `b`). No port state corresponds to `d.b` (`:20076`),
  a driven/vehicle-grounded case in module 569's `$` (`:17079`); it is not approximated.

## 2. State design

`Terrain` gained **no** field, so the ~25 literals in `editor/`, `battle/`, sim tests and `SnapTerrain`
were untouched. Instead `World` carries `mine_fuses: Vec<(Vec2, f32)>` (`src/sim/world.rs`), a side
table keyed by the mine terrain's centre, not its `terrains` index: removing or erasing one mine
never shifts another's fuse. An absent entry is the bundle's unarmed `fuse < 0`. `src/sim/mine_state.rs`
owns `arm` (min semantics), `forget`, `fuse`, `prune`, `tick_fuses` (terrain order, one `1/60`
decrement), `nearest_unarmed` and `chain_arm` (one `rng.signed()` draw per mine in terrain order).
`prune` reconciles entries for mines removed by editor strokes or snap rebuilds, whose port paths edit
`terrains` directly rather than going through `M`. Snapshots are unchanged: an authored mine starts
unarmed, which is the state every drawing is saved in.

## 3. Changes, before and after

1. **`specials.rs`**. Before: only the blast descriptor 46/130/0.2/220/0.5/380/520/150/0.35/0.6 and
   the 9.45 trigger. After: `MINE_ARM_FUSE 0.4`, `MINE_ARM_PAD 13.45`, `MINE_MASS_GATE 0.7`,
   `MINE_CHAIN_RADIUS_MUL 1.25`, `MINE_CHAIN_DELAY 0.15`, `MINE_CHAIN_JITTER 0.08`, pinned by
   assertions in the file's test module.
2. **`blasts.rs::apply_mines`**. Before: any alive body with `z <= 0` inside the inflated 9.45
   footprint detonated every covered mine on that tick. After: expired fuses detonate first (terrain
   removed before `explosion::explode`, owner `-1`); then each eligible body arms its nearest unarmed
   mine within `body radius + 13.45` with a 0.4 s fuse and one `MineArm` event at magnitude 1. Gates:
   alive, `hp > 0`, `z <= 0`, `vz <= 0`, not slime-leaping, `climb == 0`, not a prop, `mass >= 0.7`.
   An already armed mine is skipped by `nearest_unarmed`, so contact neither re-arms nor re-sounds it.
3. **`explosion.rs::explode`**. Before: no mine chain. After: at the applier's `:11181` point (after
   the unit loop), `chain_arm(w, center, b.radius)` arms every unarmed mine whose centre is within
   `radius * 1.25`, drawing `rng.signed()` once per mine in terrain order and arming at
   `0.15 + signed * 0.08`. No sound is emitted there, matching `T`. Terrain index order is the port's
   stand-in for the bundle's spatial-grid cell order; both are deterministic for a fixed drawing.
4. **Audio bridge** (`sfx.rs`, `catalog.rs`, `audio/tests/coverage.rs`). `Sfx::MineArm` maps to the
   already-routed `Event::MineArm` (`Preset::Mine`, `route.rs:195`) and joins the two coverage lists.
   No other audio file was touched.
5. **Tests** (`mine_test_util.rs`, `mine_fuse_tests.rs`, `mine_chain_tests.rs`, registered in
   `blasts.rs`). Eight behavioural tests: contact arms without detonating; the fuse detonates after
   24 fuse ticks with exactly one `MineArm`; a blast arms a mine at 80 px (inside `70 * 1.25`) which
   detonates later and is silent on arming; a mine at 95 px is only contact-armed; a Rat (mass 0.3)
   and a soldier with `vz > 0` do not arm; the 22.08 px contact reach arms but 23 px does not; two
   mines take the short and long `signed()` draws in terrain order; and near-boundary jitter delays
   detonate in the expected tick window. All eight pass on the fixed tree.

## 4. Executed fail-on-old

With all targeted tests green, the working-tree diff plus every untracked file was checksummed, the
production files were replaced with `git show HEAD:<path>` bytes (no `reset`, `checkout`, `stash` or
`clean`), and only the three new test modules were registered against that old source. HEAD is
`f788f55`, the Barrel/Mine blast fix without this arm. Real results:

```text
test sim::blasts::mine_fuse_tests::contact_arms_the_mine_instead_of_detonating_it ... FAILED
  contact consumed the mine on that tick
test sim::blasts::mine_fuse_tests::the_0_4_fuse_detonates_after_24_fuse_ticks_and_sounds_the_arm_once ... FAILED
  the arm sounded more than once (left 0, right 1)
test sim::blasts::mine_fuse_tests::light_and_rising_bodies_cannot_press_a_plate ... FAILED
  a Rat armed the mine
test sim::blasts::mine_fuse_tests::contact_reach_uses_the_body_radius_plus_the_4_px_pad ... FAILED
  8.63 + 13.45 px of reach did not arm the mine (left 0, right 1)
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 1551 filtered out; finished in 0.00s

test sim::blasts::mine_chain_tests::chain_arm_rng_order_follows_terrain_order ... FAILED
  the first mine did not take the short draw
test sim::blasts::mine_chain_tests::chain_arm_delay_uses_the_signed_jitter ... FAILED
  the -0.95 jitter never detonated
test sim::blasts::mine_chain_tests::a_mine_beyond_the_chain_radius_is_only_armed_by_contact ... FAILED
  a mine outside the chain radius was consumed
test sim::blasts::mine_chain_tests::a_blast_arms_a_mine_within_radius_times_1_25_and_it_detonates_later ... FAILED
  the chain-armed mine detonated in one tick
test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured; 1551 filtered out; finished in 0.00s
```

All production and test files were then restored byte-for-byte from saved copies. Diff-plus-untracked
SHA-256 before and after:

```text
before 9869b88ee3067e2d8603a6fcf10e544e46be33b5b5834a0dade6d1644a64d9ef
after  9869b88ee3067e2d8603a6fcf10e544e46be33b5b5834a0dade6d1644a64d9ef
```

`cmp` exit 0, so the fail-on-old experiment left the tree byte-identical; the full gate afterwards
exposed the two stale terrain pins re-recorded in §5.

## 5. Pins re-recorded, with attribution

- `src/sim/behaviour_hazards_tests.rs::a_body_that_steps_on_a_mine_takes_the_damage_once`: the
  2026-12-16 comment now records that tick 1 arms after the fuse pass and the 24 fuse ticks finish on
  tick 25; the loop changed from 1 tick to 25 ticks. The damage formula
  `130 * max(0.2, 1 - 1/(46 + Soldier radius))`, the once-only assertion and the mine-consumed
  assertion are unchanged.
- `src/sim/barrel_mine_blast_tests.rs::mine_blast_reaches_46_not_9_45`: 2026-12-16 comment names the
  mine fuse change and `c3:20037`; it now asserts the mine is still present and the victim takes no
  damage after contact, then runs 24 further passes (25 total) before the unchanged damage 34.8,
  push, stun and consumption assertions.
- `src/sim/battle_tests_terrain.rs::a_unit_walks_onto_mines_and_takes_damage`: re-recorded 2026-12-16
  with a comment naming the Mine fuse change and `c3:20037`; one `terrain_hazards::apply` became 25
  passes (tick 1 arms, 24 fuse ticks finish on pass 25). The positive-damage and terrain-removed
  assertions are unchanged.
- `src/sim/battle_tests_terrain.rs::a_body_starting_a_hop_on_a_mine_still_triggers_it`: corrected
  2026-12-16, not relaxed. Its old pin cited the stale `c3:1679` guard and expected a rising body
  (`z = 0`, `vz = 100`) to detonate a mine on contact. The bundle's `M` gate excludes `vz > 0`
  (`c3:20072`), so the pin is renamed `a_body_starting_a_hop_does_not_arm_a_mine` and now asserts
  unchanged HP, a still-present mine and zero `MineArm` events after 25 passes. This is stronger, not
  weaker: it rules out both the instant blast and an armed fuse.
- `src/sim/determinism_tests.rs`: `GOLDEN = 0xe232_2324_4623_2e70` unchanged; the drawing has no
  Barrel, Mine or shielded body, so the fuse and chain RNG draws are not reached. Re-run in the gate.
- e2e, fixture, robustness and shock-audio pins: no constant or assertion changed. Drawings that do
  paint mines now consume chain-arm RNG draws, but `random_drawings_stay_finite` asserts finiteness
  and `deterministic_replay` compares two identical runs, so neither pins a digest that this change
  moves. The `shock_emit` drawing has no mines, so its event slots are unchanged. No assertion was
  relaxed anywhere.

## 6. Scene outcomes and captures

No snap state photographs a mine arming: `src/demo.rs`'s terrain demo only pins that some mines are
consumed and damage is positive, which still holds after a 25-tick fuse. No scene or e2e outcome
constant changed. A still cannot settle the arm timing, so none was taken and no GUI app was launched;
the executed proof is the eight sim tests above.

## 7. PARITY and counts

Row 58 and bucket 58 were rewritten in place: the mine's contact arm (0.4 s fuse, mass / prop /
airborne / climb / leap gates, nearest-unarmed 13.45 pad), one `MineArm` sound, and every blast's
chain-arm within `radius * 1.25` at `0.15 + rng.signed() * 0.08` in terrain order now match. Row 58
stays `differs` / accepted divergence; no row was added. The genuinely deferred arms listed are the
Barrel ram / shot / burn fuses behind the touch trigger, peel slip from blasts and the flying-hat
pool. Script-check on `PARITY.md`:

```text
rows 124 {"match":81,"differs":36,"invented":6,"missing":1}
buckets 37 {"accepted divergence":23,"accepted by the rule":10,"deliberate addition":4}
```

## 8. File caps

New files `mine_state.rs` 119, `mine_test_util.rs` 38, `mine_fuse_tests.rs` 116 and
`mine_chain_tests.rs` 158 are under 200. Changed files: `blasts.rs` 168, `explosion.rs` 199,
`specials.rs` 200, `terrain.rs` 171, `behaviour_hazards_tests.rs` 122,
`barrel_mine_blast_tests.rs` 174, `sfx.rs` 76, `catalog.rs` 126. Pre-existing over-cap files grew at
the minimum: `world.rs` 246 → 251 (field, constructor entry and comments) and
`audio/tests/coverage.rs` 245 → 247 (the two `Sfx::MineArm` entries). No other file was grown past
the cap.

## 9. Gate

`cargo fmt`, `cargo fmt --check`, then one unpiped `scripts/gate.sh > /tmp/bd-mine-fuse-gate.log 2>&1`.
The first gate exited 101 on the two §5 terrain pins; both were re-recorded, the targeted module passed,
and a second unpiped gate replaced the log. Final result:

```text
test result: ok. 1538 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 245.60s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 49.72s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
GATE_EXIT=0
```

Clippy printed only seven pre-existing unused-import/variable warnings in `chrome_controls_tests.rs`, `e2e_hover_tests.rs`, `visuals/tests/arm_layer.rs` and `terrain_ice_stroke_tests.rs`; the release build took 25.20 s.

Final source checksum, SHA-256 over the contents of the 17 source/PARITY files in this change,
excluding this report (which records the number):

```text
7989f21b13af12d4d2b44e1ead8ad179de98095f10502593d01a766e6d5a7136
```

This lane made no commit or push; during the final gate another session committed these source files as `86bd19b`, so the gate and checksum above cover the committed source.

## 10. Notes on method

The first fail-on-old shell attempt used an unquoted zsh variable as a file list; `cp` reported `No such file or directory`, nothing was modified, and the command was re-issued with an explicit list. One targeted coverage test run was piped through `rg` while checking names, contrary to the house rule against piping test output; it altered no files, and both full gates ran unpiped.
