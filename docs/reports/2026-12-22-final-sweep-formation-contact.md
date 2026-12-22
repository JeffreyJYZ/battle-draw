# Formation contact addendum: bundle-faithful `reportContact`

Branch `fix/final-sweep-formation`. Follow-up to
`docs/reports/2026-12-22-final-sweep-formation.md`, which shipped a ring-only
contact reset as a deliberate divergence. This addendum restores the bundle's
rule. One tree, no worktree, no commit or push; the full gate is the
coordinator's.

## Bundle lines

- `c3e6031.pretty.js:6085-6088`: `reportContact(g, c[C], l[C], t.time)` runs
  when the perception pass gives a member a target `C >= 0`, at any range.
- `:2850-2862`: `reportContact` stores the target point and zeroes
  `contactAge`; while the age is `<= 0.5` it refuses a point farther from the
  centroid than the stored one.
- `:2917`: `contactAge[g] += dt` in `groups.update`; `:2822`: a new cohort
  starts at infinity.
- `:5901-5913`: a charging cohort releases only at `contactAge > 3 &&
  inContact === 0`.
- `:2864-2865`, `:2920`, `:5631-5633`: `inContact` is `markEngaged`'s count,
  which the port still approximates with the 90 px charge ring (recorded in
  `2026-12-22-formation-review-fixes.md`). `markEngaged`'s engagement distance
  is `radii + 14 + 10`; I did not change it, so the ring approximation stays.

## Production change

`src/sim/formation_sync.rs`: the contact point is appended for every alive
member holding a live target, before the charge-ring test, instead of only
inside it. The ring still sets `in_contact`. `reportContact`'s stored-point
guard and the aging rule are unchanged. No other source change.

## Tests

Removed `charge_releases_when_the_target_is_out_of_contact` (the divergence
pin). Added `src/sim/formation_contact_bundle_tests.rs`, registered from
`formation_tests.rs`:

- `distant_held_target_keeps_contact_fresh_and_charge`: a target 300 px away
  keeps `contact_age < 0.5` and `charging` through 10 s.
- `losing_the_target_ages_contact_and_releases`: target cleared, four 1 s
  steps age it past 3 and release.
- `target_death_ages_contact_and_releases`: the same when the target dies.

`cargo test --lib formation`: 27 passed, 0 failed (raw output redirected to a
file). `cargo test --lib determinism`: 2 passed, golden unchanged at
`0x148f_a57c_4e25_376f`. `cargo fmt --check`: clean.

## Fail-on-old

Reverted the trigger to ring-only in `formation_sync.rs`, ran
`cargo test --lib contact_bundle`, then restored the file. sha256 before and
after: `b9de6b3a1bd818f1ab71a39f5e9b9d3574d65658198c6ea9baeadc2af7046ec7`.

Red:

```
test sim::formation::tests::contact_bundle::distant_held_target_keeps_contact_fresh_and_charge ... FAILED
a held target let contact age: inf
test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 1857 filtered out
```

The two release tests pass on the old code by design, since a lost target ages
the contact under either rule; the held-target test is the one that pins the
trigger. After the restore, `cargo test --lib formation` is green again.

## Exact `wc -l`

| file | lines |
| --- | --- |
| `src/sim/formation_sync.rs` | 126 |
| `src/sim/formation_tests.rs` | 185 |
| `src/sim/formation_contact_tests.rs` | 160 |
| `src/sim/formation_contact_bundle_tests.rs` | 78 (new) |

Every file is under 200.

## Changed files

- `src/sim/formation_sync.rs`
- `src/sim/formation_tests.rs`, `src/sim/formation_contact_tests.rs`
- `src/sim/formation_contact_bundle_tests.rs` (new)
- `docs/reports/2026-12-22-final-sweep-formation-contact.md` (this addendum,
  new)

Prior reports and briefs, `crops/`, the HUD report, Cargo files and vendor were
not touched. Full gate not run.
