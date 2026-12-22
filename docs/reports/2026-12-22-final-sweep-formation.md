# Final sweep: formation wheel, contact reporting, deterministic trig

Branch `fix/final-sweep-formation` (base `origin/main` `eac5270` plus the cavalry
sweep fix `702bc0b`). Findings 1 and 5 of
`docs/reports/2026-12-22-final-defect-sweep-main.md`. One tree, no worktree, no
commit or push. The full gate is left to the coordinator.

## Bundle lines read

- Drilled-formation update `c3e6031.pretty.js:5916-5953`: object choice
  (`contactAge < 5` → contact point, else `hasIntel` → intel centroid, else no
  object), object angle `c = atan2(objY-cy, objX-cx)`, pressure smooth with
  `l = min(1, dt/0.5)` (`:5922-5931`), the `wheeling` hysteresis on
  `|angleDiff(front, toward)|` at `0.35` / `0.04` (`:5936-5945`), the wheel step
  at `0.4*dt` while `inContact` and `0.9*dt` otherwise (`:5947-5948`), and
  `marching` from alignment `< 0.3`, `inContact == 0` and distance squared
  `> 576` (`:5951-5953`).
- Contact reporting `:2850-2862` (`reportContact`), its call site `:6085-6088`,
  `markEngaged` `:2864-2865` and `:5631-5633`, `inContact` `:2920`, aging
  `:2917`, create-time infinity `:2822`.
- Pressure sums `:2887-2901`: `pressureX/Y/Total` are the member
  `threatX/threatY/threat` sums.
- Charging branch `:5901-5913`; layout `:3966-4049` (front choice
  `:4013-4019`); angle helpers of module 376 `:10776-10795` (`c` wrap,
  `b` difference, `e` turn).

## Factual errors flagged

1. **`reportContact` is not "actual contact".** The sweep (and the brief built
   from it) says the bundle resets `contactAge` on real contact. It is called
   whenever a member has a target, at any range (`:6085-6088`, condition
   `C >= 0 && g >= 0 && !T`). A charging cohort whose members keep a target at
   range therefore keeps `contactAge` near zero in the bundle too, and the
   bundle can stay charging for the same reason. What the port did not model was
   the stored contact point and its fresh-age nearest-point guard, not the
   trigger. I implemented the brief's rule (contact reported from the engaged
   ring, so a distant target releases the charge) as a deliberate divergence
   from the bundle and pinned it; the bundle-faithful alternative would reset on
   any target.
2. **Finding 5's line list is incomplete.** It names `formation.rs:47-48`,
   `:50-51`, `:69`, `:72-74`, `:106-107` but not `formation.rs:170-171`
   (`formation_delta`'s `front.cos/sin`) nor `formation_sync.rs:51` (the intel
   `atan2` on release). All 11 sites are converted; `rg` finds no
   `cos()/sin()/atan2()/rem_euclid()` left in `formation.rs`,
   `formation_sync.rs` or `formation_wheel.rs`.
3. **"About 8 lines" for finding 5** undercounts 11 call sites, and the
   `rem_euclid` needs `det_rem_euclid` because `%` lowers to the platform
   `fmod`.
4. **`in_contact` is still the 90 px charge ring**, not `markEngaged`'s
   engagement distance (`radii + 14 + 10`, `:5631-5633`). That is a
   pre-existing approximation recorded in
   `docs/reports/2026-12-22-formation-review-fixes.md`, not a new one; the wheel
   inherits it and reads contact slightly earlier than the bundle.

## Production changes

- `src/sim/world.rs`: `Cohort` gains `contact_x/contact_y`, `obj_x/obj_y`,
  `wheeling`, `marching`, `pressure_x/pressure_y/pressure_total` and
  `calm_pressure_x/calm_pressure_y/calm_pressure_total`. Existing fields and
  semantics untouched.
- `src/sim/formation_sync.rs`:
  - `update_cohort_centroids` now runs before the formation pass, matching
    `groups.update` (`:2911`) so `reportContact` and the wheel read this tick's
    `cx/cy`.
  - Per cohort it sums the member threat vectors, sets `in_contact` from the
    charge ring, reports a contact point for each engaged member through
    `reportContact`, and ages `contact_age` only when no report was accepted.
  - The charging branch clears `marching`/`wheeling` before its release check,
    as `:5901-5903` does.
  - After the periodic re-layout, a drilled, non-empty cohort runs the wheel.
- `src/sim/formation_wheel.rs` (new): `wrap_angle`, `angle_diff`,
  `turn_toward` (module 376 `c`/`b`/`e`), `report_contact` and `wheel`, split out
  to keep both files under the 200-line cap.
- `src/sim/formation.rs`: every `f32` trig call in `layout_cohort` and
  `formation_delta` now goes through `Det` (`det_cos`, `det_sin`, `det_atan2`,
  `det_rem_euclid`), the same math with libm-backed bits.

## Tests

`cargo test --lib formation`: 25 passed. New pins:

- `formation_wheel_tests.rs`: wheel rate `0.9` out of contact and `0.4` in
  contact, intel fallback once contact is stale, no object holds the front,
  `marching` needs alignment/range/no contact, pressure angle overrides the
  object, weak pressure clears `wheeling`, the fresh-age nearest-point guard,
  charging clears the wheel state, and bit-deterministic wheel runs.
- `formation_contact_tests.rs`: non-drilled cohort does not wheel;
  `charge_releases_when_the_target_is_out_of_contact` (the brief's release
  rule).
- `formation_tests.rs`: `layout_front_is_the_deterministic_pca_angle`, a
  five-point fixture chosen because the platform `atan2` and libm disagree in
  its last bit.

Targeted suites, raw output redirected to files, nothing piped:

| filter | result |
| --- | --- |
| `formation` | ok. 25 passed; 0 failed |
| `flock` | ok. 7 passed; 0 failed |
| `charge` | ok. 16 passed; 0 failed |
| `battle` | ok. 389 passed; 0 failed; 7 ignored |
| `determinism` | ok. 2 passed; 0 failed |

`cargo fmt --check`: clean.

## Fail-on-old

Each fix was reverted in place, the targeted test run, and the file restored
byte-identically (sha256 before == after).

1. Wheel call removed (`formation_wheel::wheel(...)` → `let _ = dt;`) in
   `formation_sync.rs`, sha256
   `155935beee6a61fbaf8259943a259922a7db8ee60e1f784f1e8f542215310eee` both sides.
   Red: `test result: FAILED. 17 passed; 7 failed; 0 ignored; 0 measured; 1833
   filtered out`, with `assertion failed: !w.cohorts[0].marching` and the front
   rate assertions.
2. `reportContact` guard disabled (`if c.contact_age <= 0.5` → `if false`) in
   `formation_wheel.rs`, sha256
   `2396448cdc45dc8a8984bd6ec31baa095502fef7f62d03b76504fad5f9a78d1e` both
   sides. Red: `contact_point_keeps_the_nearest_while_fresh ... FAILED`,
   `assertion left == right failed: a farther point was stored`, `left: 50.0`,
   `right: 10.0`.
3. All layout trig back to std (`formation.rs`), sha256
   `0704995a958d19ee349b20b2ba174d622ab0a9a6b54e91fa20faecff673514e4` both
   sides. Red: `layout_front_is_the_deterministic_pca_angle ... FAILED`,
   `left: 1085673148`, `right: 1085673147`.
4. Contact trigger reverted to any live target in `formation_sync.rs`, sha256
   `c5b6735f60e01a6d5d24ba6abfd28fd9124b425d8ea681dfc0e16a4d21b4925d` both
   sides. Red: `charge_releases_when_the_target_is_out_of_contact ... FAILED`,
   `a distant target held the charge`.

After the restores, `cargo test --lib formation` is green again (25 passed).

## Golden / determinism

`cargo test --lib determinism`: 2 passed, golden digest unchanged at
`0x148f_a57c_4e25_376f`. The golden drawing contains no Roman, so the layout and
wheel paths are not in it; no re-record was needed and nothing was relaxed.

## Exact `wc -l`

| file | lines |
| --- | --- |
| `src/sim/formation.rs` | 200 |
| `src/sim/formation_sync.rs` | 125 |
| `src/sim/formation_wheel.rs` | 112 (new) |
| `src/sim/formation_wheel_tests.rs` | 189 (new) |
| `src/sim/formation_tests.rs` | 182 |
| `src/sim/formation_contact_tests.rs` | 180 |
| `src/sim/world.rs` | 278 (was 256, pre-existing over cap) |

Every new file is under 200; `formation.rs` sits exactly at 200; `world.rs` was
already over the cap and grew by the field block only.

## Changed files

- `src/sim/world.rs`, `src/sim/formation.rs`, `src/sim/formation_sync.rs`
- `src/sim/formation_wheel.rs` (new)
- `src/sim/formation_tests.rs`, `src/sim/formation_contact_tests.rs`,
  `src/sim/formation_wheel_tests.rs` (new)
- `docs/reports/2026-12-22-final-sweep-formation.md` (this report, new)

No existing report or brief, HUD report, `crops/`, Cargo file or vendor tree was
touched. Full gate (`scripts/gate.sh`) not run, left to the coordinator.
