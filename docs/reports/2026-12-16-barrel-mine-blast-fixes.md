# 2026-12-16 — Barrel and Mine blast fixes

Implementation of `docs/briefs/2026-12-16-barrel-mine-blast-fixes.md`, from the read-only audit
`docs/reports/2026-12-16-barrel-mine-blast-audit.md`. Bundle lines are `c3e6031.pretty.js` (`c3`).
No commits, no pushes, no captures.

## 1. Changes, before and after

1. **Descriptors** (`src/sim/specials.rs`). Before: Barrel radius 70 / damage 110 only; Mine had
   no blast descriptor, just the 9.45 trigger and a flat 110 in `terrain_consts.rs`. After:
   Barrel push 260, stun 0.6, noise 480, toss 540/230/0.3, hat 0.7 (`c3:18086-18097`); Mine
   blast radius 46, damage 130, floor 0.2, push 220, stun 0.5, noise 380, toss 520/150/0.35,
   hat 0.6 (`c3:20041-20052`). `MINE_RADIUS 9.45` stays the contact trigger.
   `terrain_consts::MINE_DAMAGE` is now an alias of `MINE_BLAST_DAMAGE` (110 → 130), so the one
   number has one home.
2. **Barrel** (`specials_blast.rs`, `specials_apply.rs`). Before: `blast()` looped units with
   `d <= radius`, `fall = max(0.2, 1 - d/radius)`, `apply_cause(base*fall, -1, CAUSE_BLAST)`
   and no reach pad, push, stun, noise, ice, toss, hat or sound. After: `barrel_death` builds
   `Blast { radius 70, floor 0.2, damage 110, push 260, stun 0.6, noise 480, toss 540/230/0.3,
   hat 0.7, plasma false, owner -1 }` and calls `explosion::explode(w, pos, &b)`. The old
   `specials_blast::blast` was deleted with its re-export: no production or test caller remained
   after the routing change, so one applier is left.
3. **Mine** (`blasts.rs`). Before: for every body inside `contains_inflated(pos, MINE_RADIUS)`,
   `apply_cause(110, -1, CAUSE_BLAST)` — flat, 9.45 reach. After: one `explosion::explode` per
   detonating mine with the Mine `Blast` above; the contact trigger and terrain removal are
   unchanged. No arm/fuse or chain state was added.
4. **Shared `Q` arms** (`explosion.rs`, `damage.rs`). Deep-water blasts already cut damage and
   push to 0.4; they now also rewrite `tossUp *= 1.4`, `tossSpeed *= 0.3` and `tossFrom = 0`
   (`c3:11116-11118`). One `Sfx::Explosion` is queued per `explode` at `radius / 60`
   (`c3:11120`, `v.a = 60` at `c3:11646`), before noise, ice and the unit loop.
   `damage::apply_blast` reads `1 - shield_block(target, blastCentre)` even with owner `-1`
   (`c3:10996-10998`, `:11138`); `apply_cause` and all melee/projectile callers keep the old
   attacker-position rule through the shared inner function.
5. **Audio bridge** (`sfx.rs`, `catalog.rs`, `audio/tests/coverage.rs`). `Sfx::Explosion` maps to
   the already-routed `Event::Explosion` (`Preset::Blast`); the two coverage lists include it.

## 2. Fail-on-old proofs

Behavioural tests use bundle literals, not the new constants, so they compile against the old
public entry points and fail there. Executed demonstration below; the HEAD source facts came
from `git show HEAD:<path>` at `8a052e8`.

- `barrel_blast_pushes_and_stuns_within_the_padded_reach`: soldier at `70 + 8.63 - 1 = 77.63 px`.
  Old `if d <= radius` gave 0 HP loss, 0 velocity, 0 stun. Now it takes
  `110 * max(0.2, 1 - 77.63/78.63) ≈ 23.4`, gains velocity and `stun > 0`.
- `barrel_blast_noise_and_ice`: old `blast` had neither `splat_noise` nor `ice.harm`. Now ice
  cells drop and `sample_noise(centre) > 1` at radius 480.
- `a_barrel_tossed_victim_loses_its_hat`: old Barrel never called `explode`, so the 0.7 roll was
  unreachable. Now a seeded first draw under 0.7 sets `hatless` and leaves `HatOff` as the last
  event.
- `mine_blast_reaches_46_not_9_45`: victim 40 px away. Old loop skipped it entirely (outside
  9.45). Now `130 * max(0.2, 1 - 40/(46 + 8.63)) ≈ 34.8`, with nonzero velocity and stun.
- `wet_barrel_blast_is_damped`: old loss was `110 * fall`; now the wet loss is `0.4 * dry loss`.
- `barrel_and_mine_descriptors_match_the_bundle`: companion pin on the new constants; not a
  fail-on-old test by itself, as the audit notes.
- `owner_minus_one_blast_reads_the_shield_at_the_centre`: old `damage.rs:90-93` returned `m = 1`
  whenever `attacker < 0`. Two Romans at the same spot, one facing the centre, now lose
  `0.5 * full` HP.
- `one_explosion_sound_per_blast_at_radius_over_60`: old sim never emitted `Sfx::Explosion`.
  One `explode` now writes exactly one event named `Explosion` at size `70 / 60`.
- `wet_blast_rewrites_the_toss_fields`: old far victim (60 px, fall 0.236 < tossFrom 0.3) got no
  z; now it is tossed. Near victim's `vz` ratio is 1.4 and horizontal velocity ratio 0.3.

All nine new tests pass on the fixed tree (`6 barrel/mine`, `3 shared arms`).

### Executed fail-on-old run

After the green gate, the full working-tree diff was checksummed, the production files were
temporarily replaced with their HEAD bytes via `git show HEAD:<path>` (no `reset`, `checkout`,
`stash` or `clean`), and the new test modules were registered against that old source. The
descriptor-pin companion was temporarily `cfg(any())`-disabled for this run only, because its
constants do not exist on HEAD; it is a pin, not a behavioural fail-on-old test. Real results:

```text
test sim::barrel_mine_blast_tests::barrel_blast_pushes_and_stuns_within_the_padded_reach ... FAILED
  the padded shell took no damage
test sim::barrel_mine_blast_tests::barrel_blast_noise_and_ice ... FAILED
  the blast did not crack the ice
test sim::barrel_mine_blast_tests::a_barrel_tossed_victim_loses_its_hat ... FAILED
  the toss did not knock off the hat
test sim::barrel_mine_blast_tests::mine_blast_reaches_46_not_9_45 ... FAILED
  mine dealt 0 not 34.814205
test sim::barrel_mine_blast_tests::wet_barrel_blast_is_damped ... FAILED
  wet 94.3125 is not 0.4 of dry 94.3125
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 1541 filtered out

test sim::blast_shared_arms_tests::one_explosion_sound_per_blast_at_radius_over_60 ... FAILED
  assertion `left == right` failed: not exactly one blast sound
    left: 0
   right: 1
test sim::blast_shared_arms_tests::owner_minus_one_blast_reads_the_shield_at_the_centre ... FAILED
  shielded 40.0625 vs open 40.0625
test sim::blast_shared_arms_tests::wet_blast_rewrites_the_toss_fields ... FAILED
  the wet far body was not tossed
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 1543 filtered out
```

Every file was then restored byte-for-byte from saved copies. Working-tree diff checksum (git
binary diff plus every untracked file, SHA-256) before and after:

```text
gated    32d261e62e52bac5fd9fc16b4ad1084eadecb231dde9d9f72e48b4336e17c4be
restored 32d261e62e52bac5fd9fc16b4ad1084eadecb231dde9d9f72e48b4336e17c4be
```

`cmp` exit 0, so the gated tree is unchanged and no re-gate was needed.

## 3. Pins re-recorded, with attribution

- `src/sim/behaviour_hazards_tests.rs`: the mine's one-hit assertion changed from flat
  `MINE_DAMAGE` 110 to `MINE_DAMAGE * max(0.2, 1 - 1/(46 + Soldier radius)) ≈ 127.6`, with a
  2026-12-16 comment naming the Barrel/Mine blast fix and `c3:11133-11139`. The mine-consumed
  and no-second-hit assertions are unchanged.
- `src/audio/tests/shock_emit.rs`: both tests had pinned the burst's single ring event as
  `WaterShock`. Every `explode` now writes `Explosion` first and `WaterShock` second, so the
  2026-12-16 re-record reads slot `before + 1` for the shock's magnitude and draw, asserts both
  event names and the two-event count, filters the started voices to `LightningWater` for the
  unchanged level check, and asserts a `Blast` voice from the new event. The WaterShock magnitude
  formula and its level assertion were not relaxed.
- `src/sim/determinism_tests.rs`: `GOLDEN = 0xe232_2324_4623_2e70` is unchanged; the golden
  drawing has no Barrel, Mine or shielded body, so its digest is unaffected. Re-run and passing.
- e2e, fixture, robustness, demo and scene tests: no digest or outcome constant changed; no
  re-record was needed. No assertion was relaxed anywhere.

## 4. Replay slowness investigation

The first full `cargo test --lib` was stopped after 22 min with `deterministic_replay` and
`random_drawings_stay_finite` still running. I stopped only the two processes I had spawned
(shell PID 52963, test PID 52995). A bounded rerun of
`cargo test --lib robustness_tests::deterministic_replay -- --nocapture` under `timeout 180`
spent 2m42 compiling and did not finish in the remaining time. A temporary probe over the same
drawing and seed (`0xdead_0007`, 50 strokes, 150 px reach, 200 ticks), removed before the gate,
measured **60.44 s** on this tree against **61.41 s** on HEAD with the production files restored
from `git show HEAD:<path>` and then put back. Tick-0 units were 11,830 here vs 11,812 on HEAD;
at tick 190, 12,360 vs 12,377 units and 6,563 vs 7,103 alive (the stronger blasts kill more,
which is the intended change). A 5 s sample put the hot time in `ai::threat`'s O(n²) scan over the
~8k bodies, which neither version changes; the extra events are extra `Explosion`/`Hurt` sounds,
not recursion. So the measured evidence contradicts a production regression: the long run was
compile time plus the four heavy robustness tests competing for the same cores. No fixture bound,
tick count or assertion was changed, and no production code was altered for this finding.

## 5. Scene outcomes and captures

No capture was taken; no snap state shows a blast, so none was required. All demo, e2e and scene
tests passed in the gate with their existing outcomes. The headless terrain demo that walks onto
a mine field still asserts only that mines are consumed and damage is positive, which remains
true.

## 6. PARITY and counts

Row 58 and bucket 58 were rewritten: the bounded routing and all blast fields are now fixed
(Barrel 70/110/0.2/260/0.6/480/540/230/0.3/0.7, Mine 46/130/0.2/220/0.5/380/520/150/0.35/0.6,
9.45 kept as trigger), along with the wet rewrites, `Explosion` sound and blast-centre shield
multiplier. Only the real deferred arms remain listed: mine arm fuse and blast chain-arm, Barrel
ram/shot/burn fuses behind the touch trigger, peel slip from blasts, and the flying-hat pool.
Row 58 stays `differs` / accepted divergence; no row was added. Script-check:

```text
rows 124 match 81 differs 36 missing 1 invented 6
total 37
accepted by the rule 10
accepted divergence 23
deliberate addition 4
```

## 7. File caps

Changed/new files are at or under 200 lines except the pre-existing `src/audio/tests/coverage.rs`
(243 → 245): the two added lines are the required `Sfx::Explosion` coverage entries. Others:
`explosion.rs` 200, `damage.rs` 196, `specials.rs` 185, `blasts.rs` 126, `specials_blast.rs` 120,
`shock_emit.rs` 162, `behaviour_hazards_tests.rs` 115, `barrel_mine_blast_tests.rs` 162,
`blast_shared_arms_tests.rs` 122.

## 8. Gate

`cargo fmt`, `cargo fmt --check`, then one unpiped `scripts/gate.sh > /tmp/bd-barrel-mine-blast-gate.log 2>&1`.

```text
GATE_EXIT=0
test result: ok. 1530 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 251.25s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 54.59s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Clippy printed only pre-existing warnings; the release build finished in 28.15 s. No errors.
