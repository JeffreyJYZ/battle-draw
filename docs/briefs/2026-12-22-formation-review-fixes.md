# Fix formation review findings

Implement findings 1-3 (and formation docs/tests parts of 7/9) from `docs/reports/2026-12-22-bugfix-diff-review.md` on the current uncommitted tree (do not revert unrelated fixes). First wait/check current tree since Roman verify lane may just have finished; inspect `src/sim/flock.rs`, `formation.rs`, `formation_sync.rs`, `world.rs`, `charge.rs`, `step_move.rs`, `formation_tests.rs`, `PARITY.md`, reports.

## Required fixes (verify bundle via `read` line ranges on `docs/research/assets/c3e6031.pretty.js`)

1. **Pathing gate**: bundle applies formation only when `u.pathing[i] == 0` (`c3:16943`); production `flock.rs:142-145` calls `formation_delta` unconditionally. Find current production pathing state/helper in `step_move.rs`/unit; skip formation force when pathing active. Add test where pathing/routed unit receives zero formation force and normal unit still gets force.
2. **Charge release & intel front**: bundle release requires `contactAge[g] > 3 && inContact[g] == 0` (`c3:5901-5913`), and on release updates `front[g]` from intel when `has_intel[g]`. Add Cohort `contact_age`/`in_contact` (or existing equivalent fields; verify bundle exact types/counters/semantics) updated from production contact bookkeeping, implement release condition, and update front from existing `has_intel`/`intel_x/y` fields. Verify exact bundle lines/units/order. Add deterministic tests for charge-release timing/no-contact timeout and intel front update.
3. **Relayout while charging**: periodic relayout in `formation_sync.rs` must not run while `c.charging` (bundle branching `:5901-5913`); gate it and add test advancing multiple relayout intervals during charge asserting slots unchanged until release.
4. Keep unit/cohort fields/compat/serde/test literal updates honest; add <=200 test modules registered inside owning module (avoid `mod.rs` growth/reorder); every changed/new file <=200 lines as far as possible (pre-existing over-cap growth minimal/report exact baseline). No unrelated mod reorder, Cargo/vendor, other reports/briefs.
5. Report accuracy: update `docs/reports/2026-12-22-roman-formation-fix.md` exact current `wc -l`, remove any stray `EOF`/bad lines; update `PARITY.md` stale line count wording only (counts unchanged 124 rows, 81/36/1/6, buckets 23/10/4 = 37). If you add/change fields that alter sim outcomes, record determinism digest change honestly with dated/attribution; update tests not weaken them. Do not run full gate/background/commits.

## Proof

- Run foreground targeted tests (formation/flock/battle/charge/determinism as relevant), `cargo fmt --check`; execute fail-on-old for at least pathing gate and release/relayout fix (temporarily restore old behavior, targeted test red exact output, restore production byte-identically sha256 before/after); report exact evidence.
- Append `docs/reports/2026-12-22-formation-review-fixes.md` with bundle lines, fixes, tests, fail-on-old, exact `wc -l`, changed files, full gate left coordinator.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
