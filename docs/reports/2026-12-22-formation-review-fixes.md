# Formation review fixes

Branch `fix/perfection-pass`, base `273a562`, on the uncommitted tree the Roman
verify lane left. Findings 1-3 from `docs/reports/2026-12-22-bugfix-diff-review.md`,
plus the formation parts of 7/9. No full gate was run; that is left to the
coordinator.

## Bundle lines
- Pathing gate: `c3e6031.pretty.js:16943` `if ($ >= 0 && 0 === u.pathing[i])` wraps
  the formation force (`:16943-16963`). `pathing` is set by the dodge run
  (`:3964`), nav routing (`:11842`, `:14001`) and cleared before the brain
  (`:6182`).
- Charge release: `:5901-5913`. On `charging[g]`: `contactAge[g] > 3 &&
  0 === inContact[g]` clears charging, then `hasIntel[g] && (front[g] =
  atan2(intelY[g]-cy[g], intelX[g]-cx[g]))`, then `vt(t, g, !1)`.
- Contact state: `contactAge` starts at infinity on create (`:2822`), ages by
  `dt` (`:2917`), is reset by `reportContact` (`:2850-2862`); `inContact[g] =
  contactNow[g] > 0` (`:2920`) where `markEngaged` increments `contactNow`
  (`:2865`, called at `:5633`).
- Charging branch: it `continue`s at `:5913` before the periodic re-layout
  `size < laidOut && tick % 12 == g % 12` at `:5915`.

## Fixes
1. `src/sim/unit.rs`: `Unit.pathing: bool`, the extracted `u.pathing[i]`
   (`:6182`, `:3964`). `src/sim/step_move.rs` clears it at the top of
   `move_by_state` and sets it while the dodge run owns the body.
   `src/sim/flock.rs` now calls `formation_delta` only when `!pathing`. The port
   has no nav routing, so the dodge run is the only production setter today.
2. `src/sim/world.rs`: `Cohort.contact_age: f32` and `in_contact: bool`;
   `join_cohort` starts a new cohort at infinity (`:2822`). `sync_cohorts` now
   takes `dt` and passes it to `sync_cohort_formations`
   (`src/sim/formation_sync.rs`), which ages `contact_age` when no member holds
   a target and resets it when one does, and sets `in_contact` from the existing
   charge-ring check. Release is `contact_age > 3.0 && !in_contact`, and it
   turns `front` to the intel centroid when `has_intel`.
3. `src/sim/formation_sync.rs`: the charging branch returns before the periodic
   re-layout, so slots cannot be overwritten mid-charge.
4. Call sites: `src/sim/battle.rs` passes the tick's `dt`; `src/run_keys.rs` (an
   editor erase outside the battle) and the tests pass `0.0`.

Divergence noted: `in_contact` uses the port's existing `CHARGE_RANGE` ring as
the `markEngaged` analogue, and the `marching`/`wheeling` clears have no fields
here. `reportContact`'s stored-point distance test is not modelled; any member
with a live target resets the age.

## Tests
- `cargo test --lib formation`: 12 passed (6 old + 6 new in
  `src/sim/formation_contact_tests.rs`, registered from `formation_tests.rs`).
- `cargo test --lib flock`: 7 passed.
- `cargo test --lib charge`: 11 passed.
- `cargo test --lib battle`: 389 passed, 7 ignored.
- `cargo test --lib determinism`: 2 passed; golden trajectory digest unchanged at
  `0x1f0ee02892c57583`, so no digest update was needed.
- `cargo fmt --check`: clean.

New tests: `pathing_unit_gets_no_formation_force`,
`charge_release_waits_three_seconds_without_contact`,
`charge_holds_while_a_member_is_engaged`, `release_turns_front_to_the_intel_centroid`,
`relayout_skipped_while_charging_then_runs_on_release`.

## Fail-on-old
Each fix was reverted in place, the targeted test run, and production restored
byte-identically.

1. Pathing gate: `if !w.units[i].pathing {` forced to `if true {` in
   `src/sim/flock.rs`.
   - `sim::formation::tests::contact::pathing_unit_gets_no_formation_force ... FAILED`
   - `assertion `left == right` failed: a pathing unit was pulled in x`
     `  left: 35.0` / ` right: 5.0`
   - `test result: FAILED. 0 passed; 1 failed; 0 ignored; 1790 filtered out`
   - sha256 before/after `8fe71ab8669ed2765f6af9e0f7a989c520bb0f21f657b740d5a0808558885122`.
2. Release condition: `let release = c.contact_age > 3.0 && !c.in_contact;` forced
   to `let release = !c.in_contact;` in `src/sim/formation_sync.rs`.
   - `sim::formation::tests::contact::charge_release_waits_three_seconds_without_contact ... FAILED`
   - `released before 3 s`
   - `test result: FAILED. 0 passed; 1 failed; 0 ignored; 1790 filtered out`
   - sha256 before/after `ba59feff5bf391e7e274a1dca72cbe835bb1e9530e3c135080f888ade225b387`.
3. Relayout gate: the `continue;` after the charging branch removed so the
   periodic re-layout ran while charging.
   - `sim::formation::tests::contact::relayout_skipped_while_charging_then_runs_on_release ... FAILED`
   - the slot assertion failed with the pre-charge tuple still expected:
     ` right: [(0.0, 10.0594), (0.0, -10.0594)]`
   - `test result: FAILED. 0 passed; 1 failed; 0 ignored; 1790 filtered out`
   - sha256 before/after `ba59feff5bf391e7e274a1dca72cbe835bb1e9530e3c135080f888ade225b387`.

After the restores, `cargo test --lib formation` is green again (12 passed).

## File sizes (baseline to after, `wc -l`)
- `src/sim/unit.rs`: 231 to 235 (pre-existing over the 200 cap).
- `src/sim/spawn_unit.rs`: 101 to 102.
- `src/sim/unit_mk.rs`: 95 to 96.
- `src/sim/step_move.rs`: 465 to 470 (pre-existing over the cap).
- `src/sim/flock.rs`: 185 to 188.
- `src/sim/world.rs`: 247 to 256 (pre-existing over the cap).
- `src/sim/formation.rs`: 199, unchanged.
- `src/sim/formation_sync.rs`: 66 to 97.
- `src/sim/formation_tests.rs`: 145 to 148.
- `src/sim/formation_contact_tests.rs`: new, 139.
- `src/sim/battle.rs`: 200, unchanged count.
- `src/run_keys.rs`: 254, unchanged count.

Every new or already-under-cap file stays under 200 lines. The three over-cap
files were already over (231/465/247) and grew by 4/5/9 lines.

## Report accuracy (finding 9, formation parts)
- `docs/reports/2026-12-22-roman-formation-fix.md` is 67 lines and carries no
  stray `EOF`; its counts are already current (`formation.rs` 199, `unit.rs` 231,
  `world.rs` 247), so the verify lane's edits needed no further change.
- `PARITY.md:295` already reads `src/sim/formation.rs (199 lines)`, which is
  still the count after this diff. The script-check numbers are unchanged: 124
  rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
  No PARITY edit was needed.
- The review's cited counts (189/229/300) were stale: the current tree is
  199/231/247.

## Changed files
- `src/sim/unit.rs`, `src/sim/spawn_unit.rs`, `src/sim/unit_mk.rs`
- `src/sim/step_move.rs`, `src/sim/flock.rs`
- `src/sim/world.rs`, `src/sim/formation_sync.rs`
- `src/sim/battle.rs`, `src/run_keys.rs`
- `src/sim/formation_tests.rs`, `src/sim/retreat_cohort_tests.rs`
- `src/sim/formation_contact_tests.rs` (new)
- `docs/reports/2026-12-22-formation-review-fixes.md` (new)
