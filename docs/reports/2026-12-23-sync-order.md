# 2026-12-23 cohort phase ordering (`groups.update`, `formation`, perception contact, brain marks)

Branch: `fix/sync-order`, cut from `df66354` (contact reaction wiring PR) with the
previous lane's uncommitted edits continued in place. No commits or pushes.
Bundle authority: `docs/research/assets/c3e6031.pretty.js` (all line numbers
below are from that file). No full gate (`scripts/gate.sh`) was run; the
coordinator owns the full gate.

## Bundle sequence evidence

`step()` (`:6829-6845`) increments `tick` and `time`, snapshots previous
transforms, rebuilds the grid (`:6839`), calls `groups.update(u, dt)` (`:6841`),
then runs the registered systems in `un` order (`:6843`), then `fields.decay`
(`:6844`).

Registered system order (`un`): `strategy` (`:5821`), `navigation` (`:5873`),
`formation` (`:5894`), `conceal` (`:5958`), `perception` (`:6008`), `morale`
(`:6098`), `brain` (`:6148`), `steering` (`:6189`), `domino` (`:6190`).
So `strategy` runs before `formation`, and `formation` runs before perception,
morale and brain.

- `groups.update` (`:2871-2922`): clears sums, sizes and pressure for every
  group (`:2874-2888`), sums live members with `group >= 0` (`:2889-2902`),
  computes `cx/cy` (`:2911`), variance radius (`:2912-2914`), `offX/offY`
  (`:2915-2916`), `contactAge += dt` (`:2917`), decays `alert` (`:2918-2919`),
  sets `inContact = contactNow > 0` from the previous brain's `markEngaged`
  (`:2920`), then clears `contactNow = 0` (`:2921`). An empty group is freed
  and skips aging, `inContact` and `contactNow` (`:2906-2908`); its pressure
  was already zeroed at `:2888`.
- `strategy` (`:5821-5870`): only on `tick % 15 == 0` and not holding
  (`:5823`); scans enemy group centroids from this tick's `groups.update`
  (`:5847-5868`) and stamps `intelSince` on the 0 to 1 edge (`:5868`).
- `formation` (`:5894-5954`): skips `alive == 0 || drilled == 0 || size == 0`
  (`:5899-5900`). Charging branch (`:5901-5913`) clears `marching`/`wheeling`
  and releases only when `contactAge > 3 && inContact == 0`, turning `front`
  to the intel centroid and laying out via `vt`. Otherwise periodic relayout
  runs on `size < laidOut && tick % 12 == g % 12` (`:5915`); the wheel picks
  the contact point while `contactAge < 5`, else the intel centroid
  (`:5916-5921`), smooths pressure (`:5926-5931`), turns at rate 0.4 in
  contact or 0.9 otherwise (`:5947-5948`), and sets `marching` (`:5951-5953`).
- Perception (`:6008-6096`) scans only units with `nextThink <= tick`
  (`:6040`), clears targets while holding (`:6044`), sets `T = 1 === blind`
  (`:6056`), and calls `reportContact(g, c[C], l[C], time)` when `C >= 0`,
  `g >= 0` and `!T` (`:6085-6088`). `reportContact` is therefore perception's,
  not the brain's.
- `reportContact` (`:2850-2862`): stamps `contactSince` when `contactAge > 2`
  (`:2851`), refuses a farther point while `contactAge <= 0.5`
  (`:2852-2859`), then stores the point and zeroes `contactAge` (`:2860-2862`).
- Morale (`:6098-6145`) and brain (`:6148-6187`): brain skips dead, holding,
  airborne/leap and reaction-pause units (`:6154-6180`). The Roman brain
  (`:5599-5654`) returns on stun (`:5606`) and Flee (`:5610`); for a target it
  emits `Charge` when drilled, `d < 90` and not charging, at `e.cx[g]`
  (`:5620-5630`), then enters Engage and calls `markEngaged(g)` when
  `d <= radius[i] + radius[n] + 14 + 10` (`:5631-5633`). `markEngaged`
  increments `contactNow[g]` up to 65535 (`:2864-2866`).
- `layout_cohort` (`src/sim/formation.rs:11-151`) writes member `slot_x`/
  `slot_y` and cohort `laid_out`, `cx/cy` and (initial only) `front/files`.
  It never writes unit positions.

## Production changes

- `src/sim/battle.rs`: tick order is now `w.update_cohorts(dt)` (groups.update),
  `cohort_intel::pass` (strategy), `w.shape_cohorts(dt)` (formation), field
  decay, perception acquisition plus `report_target_contact`, then the unit
  loop `step::step`. The old end-of-lifecycle `w.sync_cohorts(dt)` is removed.
- `src/sim/formation_sync.rs`: split into `update_cohort_state` (recount sizes,
  centroids/off, pressure sums, `contact_age += dt`, alert decay, `in_contact`
  from `contact_now`, clear `contact_now`; empty groups keep zeroed pressure
  and skip aging/marks), `report_contact` (perception call), `mark_engaged`
  (drilled only, stun/Flee guard, inclusive `radius + radius + 24` ring,
  saturating `u16` mark), `report_target_contact` (blind skip `!T`),
  `mark_target_engaged`, and `sync_cohort_formations` (charging branch,
  periodic relayout, wheel, march stamp).
- `src/sim/step.rs`: `charge::drilled` and `mark_target_engaged` now run inside
  the brain path after the stun/Flee/reaction gates and state write, before
  movement; they are no longer called from the battle loop after `step::step`.
- `src/sim/charge.rs`: `Charge` uses the current-tick `groups.cx` stored by
  `groups.update` (`:5626`) rather than recomputing a live centroid mid-loop.
- `src/sim/world.rs`: `Cohort` gains `contact_now: u16`; `sync_cohorts` and
  `decay_cohort_alerts` are replaced by `recount_cohort_sizes`,
  `update_cohorts` and `shape_cohorts`.
- `src/run_keys.rs`: `erase_field` recounts cohort sizes after freeing units.
- Tests: `formation_contact_tests`, `formation_wheel_tests`,
  `formation_contact_bundle_tests`, `stamp_at_tests`, `formation_tests` and
  `retreat_cohort_tests` use the split phases; `formation_contact_bundle_tests`
  now drives `groups.update`, formation, then perception reports in bundle
  order and owns `contact_point_keeps_the_nearest_while_fresh` (moved from
  `formation_wheel_tests` to keep that file at 190 lines).
  `determinism_tests.rs` re-records the golden digest for the phase split.
  New `src/sim/cohort_order_tests.rs` pins six behaviors:
  `groups_update_runs_before_unit_movement`,
  `contact_is_reported_in_perception_before_movement`,
  `wheel_reads_the_previous_contact_not_this_ticks_report`,
  `charge_release_reads_the_previous_contact_age_and_in_contact`,
  `engagement_marks_are_consumed_by_the_next_tick`, and
  `formation_relayout_mutates_slots_before_movement`.

## Factual corrections to prior records and the brief

- `docs/reports/2026-12-23-remaining-divergences.md` section 2d says
  `reportContact` runs inside the brain at `:6088`. The call is in the
  `perception` system (`:6008-6096`, call at `:6085-6088`); `brain` starts at
  `:6148`. Only `markEngaged` and the Roman `Charge` emit are brain-side.
- The same section says `layout_cohort` mutates slots and positions (`:87`,
  `:94`). It writes member slots and cohort `front/files/cx/cy/laid_out`
  fields, never unit positions.
- The brief's wording that `reportContact` is brain-side repeats the first
  error. Its question about formation before morale is answered above:
  formation is before perception, morale and brain.
- `groups.update` does compute `inContact` from the previous brain's
  `markEngaged` marks via `contactNow`, then clears them (`:2920-2921`).

## Tests and gates run

Foreground only; raw cargo output read directly.

- `cargo test formation`: 36 passed, 0 failed (includes the 6 new order tests).
- `cargo test flock`: 7 passed.
- `cargo test charge`: 17 passed.
- `cargo test cohort`: 32 passed.
- `cargo test hold_alert`: 5 passed.
- `cargo test ai`: 347 passed, 4 ignored (lib) and 11 passed (bin); cargo's
  substring filter also matched unrelated test names.
- `cargo test state`: 46 passed (lib) and 5 passed (bin).
- `cargo test step_move`: 14 passed (lib).
- `cargo test battle`: 394 passed, 7 ignored (lib) and 10 passed (bin).
- `cargo test determinism`: 2 passed; printed golden
  `ee3634710035aa4f` · 40 units · 1200 ticks · done=false · winner=None ·
  macos aarch64.
- `cargo fmt --check`: exit 0, no output.
- `cargo clippy --all-targets`: zero warnings.
- Full gate (`scripts/gate.sh`) not run, left to the coordinator.

## Fail-on-old evidence

Each behavior was run sequentially against a temporary old-order variant of
`src/sim/battle.rs`, then restored from a byte-identical backup. Variant A
moves `update_cohorts` and `shape_cohorts` after `projectile_hits` (old
end-of-tick cohort pass); variant B keeps the early phases but moves
`report_target_contact` to the end of the tick; variant C keeps
`update_cohorts` early and moves only `shape_cohorts` after `projectile_hits`.
SHA-256 of `src/sim/battle.rs` before and after every restore:
`0d5b77fc16cac81d3de2030c47806c0c2cd031544587f1b0109b6556d5d94bfd`
(`FAIL_ON_OLD_SHA_MATCH yes` each time).

- `groups_update_runs_before_unit_movement` (variant A): panicked at
  `src/sim/cohort_order_tests.rs:54:5`:
  `assertion left == right failed: the centroid came from the moved position, so groups.update ran late` (`left: 101.0 right: 100.0`).
- `contact_is_reported_in_perception_before_movement` (variant B): panicked at
  `src/sim/cohort_order_tests.rs:71:5`:
  `assertion left == right failed: contact was reported after the target moved, so it ran outside perception` (`left: 151.0 right: 150.0`).
- `wheel_reads_the_previous_contact_not_this_ticks_report` (variant C):
  panicked at `src/sim/cohort_order_tests.rs:90:5`:
  `assertion left == right failed: the wheel saw this tick's contact, so formation ran after perception` (`left: 150.0 right: 10.0`).
- `charge_release_reads_the_previous_contact_age_and_in_contact` (variant C):
  panicked at `src/sim/cohort_order_tests.rs:106:5`:
  `the release saw the fresh report, so formation ran after perception`.
- `engagement_marks_are_consumed_by_the_next_tick` (variant A): panicked at
  `src/sim/cohort_order_tests.rs:122:5`:
  `assertion left == right failed: the brain did not mark` (`left: 0 right: 1`);
  the old same-tick pass consumed the mark before it could be observed.
- `formation_relayout_mutates_slots_before_movement` (variant C): panicked at
  `src/sim/cohort_order_tests.rs:163:5`: `the roman did not march this tick`.

## Golden result

Golden moved from `0x4b4e_a293_97e8_e066` to `0xee36_3471_0035_aa4f`
(`src/sim/determinism_tests.rs`, printed by `determinism_1000`), attributed to
the cohort phase split. Drawing, seed, 1200 ticks, 40 units, `done=false` and
`winner=None` are unchanged; no assertion was relaxed. The later blind guard
and centroid refinements did not move the digest again.

## Exact `wc -l` of changed/new source and test files

```
199 src/sim/battle.rs
 56 src/sim/charge.rs
177 src/sim/cohort_order_tests.rs
194 src/sim/determinism_tests.rs
183 src/sim/formation_contact_bundle_tests.rs
177 src/sim/formation_contact_tests.rs
190 src/sim/formation_sync.rs
189 src/sim/formation_tests.rs
190 src/sim/formation_wheel_tests.rs
 95 src/sim/retreat_cohort_tests.rs
126 src/sim/stamp_at_tests.rs
311 src/sim/step.rs
303 src/sim/world.rs
254 src/run_keys.rs
```

Every new or changed file that was under the 200-line cap stays under it.
`src/sim/step.rs` (existing 306 lines), `src/sim/world.rs` (existing over-cap)
and `src/run_keys.rs` (existing 254 lines) received only minimal edits.

## Changed files

`PARITY.md`, `src/run_keys.rs`, `src/sim/battle.rs`, `src/sim/charge.rs`,
`src/sim/cohort_order_tests.rs` (new), `src/sim/determinism_tests.rs`,
`src/sim/formation_contact_bundle_tests.rs`,
`src/sim/formation_contact_tests.rs`, `src/sim/formation_sync.rs`,
`src/sim/formation_tests.rs`, `src/sim/formation_wheel_tests.rs`,
`src/sim/retreat_cohort_tests.rs`, `src/sim/stamp_at_tests.rs`,
`src/sim/step.rs`, `src/sim/world.rs`, and this new report.
Pre-existing dirty files left untouched: `docs/reports/2026-12-14-hud-pass.md`
(modified), `crops/` (untracked), and `docs/briefs/2026-12-23-sync-order.md`
(untracked).

## Remaining blockers and approximations

- `cohort_intel::pass` still runs every tick; bundle `strategy` runs only on
  `tick % 15 == 0` and skips while holding (`:5823`). Pre-existing divergence,
  not changed by this ordering work.
- `sync_cohort_formations` still runs its periodic relayout and march-stamp
  bookkeeping for non-drilled or empty cohorts, while bundle formation skips
  `alive == 0 || drilled == 0 || size == 0` (`:5899-5900`); the wheel itself
  remains guarded to drilled non-empty cohorts. Preserved to avoid changing
  unrelated layout behavior.
- Production combines morale and brain per unit inside `step::step`; the
  bundle runs a morale system over all units (`:6098`) before the brain system
  (`:6148`). Pre-existing.
- `records.fear.decay` runs before perception; bundle `fields.decay` runs after
  all systems (`:6844`). Pre-existing.
- `groups.update` does not track the bundle's cohort variance radius
  (`:2912-2914`); the port has no cohort radius field or consumer. Centroids,
  offsets and pressure are updated.
- Perception target choice still uses the port's `step::acquire` rather than
  the bundle's full `Ft` boss/steam/lurk selection; `reportContact` runs on
  the same acquisition think ticks and now skips blind bodies (`!T`).
- `markEngaged` runs inside `step::step` after stun, airborne, giant, dragon
  and reaction-pause returns, guarded to drilled non-Flee units; it is still
  called before the later `hold_alert`/ant/necromancer branches, which do not
  apply to the Roman, the only drilled brush.
- `charge::drilled` direct callers outside a tick read the cohort's stored
  `cx` (default 0 if `groups.update` never ran); production battle ticks
  always update it first.
