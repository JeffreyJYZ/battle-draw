# Boar-control fixture fix in the Cavalry contact-brake test

Addendum to `docs/reports/2026-12-23-boar-brain.md`, branch `fix/boar-brain`,
one tree with no worktree. Follows `docs/briefs/2026-12-23-boar-test-fixture-fix.md`.

## Cause

`sim::cavalry::engage_exact_tests::the_contact_brake_is_cavalry_wet_engage_only`
used a Boar as its second control, asserting that a non-Cavalry Engage still
walks in. The exact Boar brain now dispatches before the generic state write
(`src/sim/boar.rs`), so a Boar in Engage does not walk in on that fixture and
the control no longer proved the generic Engage path. Production Boar and
Cavalry code is unchanged.

## Change

Only the control fixture in `src/sim/cavalry_engage_exact_tests.rs` changed:

- The control brush is now `Rat`, which has no custom brain, with a dated
  comment (2026-12-23) explaining why the Boar cannot be the control.
- The dry Cavalry Charge arm, both `vel.x > 0.0` assertions and their positions
  are intact. The second assertion's failure text now says "generic Engage"
  instead of naming the Boar, since the control is no longer a Boar.
- Foe, positions, `no_pause`, `ENGAGE` state and `DT` step are unchanged.

An in-tree edit from another session had already swapped the Boar for a
`Soldier` without a dated comment. That variant was run first and failed:
`the wet brake leaked onto a Soldier: vel.x -10.426301`. It was replaced with
`Rat`, which passes. The modified `docs/reports/2026-12-14-hud-pass.md` in the
tree is that other session's work and was not touched.

## Verification

All commands ran raw in the foreground, never piped through a filter.

| Command | Result |
| --- | --- |
| `cargo test --lib the_contact_brake_is_cavalry_wet_engage_only` | ok, 1 passed |
| `cargo test --lib cavalry` | ok, 39 passed |
| `cargo test --lib boar` | ok, 36 passed |
| `cargo fmt --check` | clean, exit 0 |
| `cargo clippy --all-targets` | clean, zero warnings |

The full gate was not run, per the brief. No commits or pushes were made.
