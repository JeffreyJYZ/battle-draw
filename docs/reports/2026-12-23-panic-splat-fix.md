# 2026-12-23 panic splat fear-weight fix

Follow-up to `docs/reports/2026-12-23-sync-order-followups.md` item "Pre-existing panic splat amount". One tree, no worktree; no commits or pushes; no full gate (`scripts/gate.sh`) run, left to the coordinator. Bundle authority is `docs/research/assets/c3e6031.pretty.js`; all `c3` line numbers are from that file.

## Bundle lines verified

- Morale break splat (`c3:6123-6139`): the break guard calls `n.splat(Object(k.c)(u.faction[i]), u.x[i], u.y[i], c.panicFear, 70)` at `c3:6133-6138`, with `c.panicFear` on `:6137`. The morale break splats panic fear over 70 px.
- Death splat (`c3:6613-6619`): `t.fields.splat(Object(k.c)(u.faction[i]), u.x[i], u.y[i], O.c[c].morale.deathFear, 90)` uses `morale.deathFear` on `:6617` over 90 px.
- Soldier morale block (`c3:12391-12407` and `module466.txt:68-84`): `panicFear: 0.5` (`c3:12405`, `module466.txt:82`) and `deathFear: 1` (`c3:12406`, `module466.txt:83`).
- Production tuple: `src/sim/morale_table.rs:161-167` `fear_weights` returns `(m.death_fear, m.panic_fear)` for breakable units, scaled by `SCALE = 0.3` (`src/sim/fear.rs:47`) through `m` at `src/sim/morale_table.rs:88-89`. For Soldier that is `(0.3, 0.15)`, and `src/sim/damage.rs:141` correctly reads the first element as `death_fear`.

## Production fix

- `src/sim/step.rs:162-173` previously bound the first tuple element as `panic`, so a breaking Soldier splatted `death_fear` (`0.3`) instead of `panic_fear` (`0.15`). It now destructures `let (_, panic_fear) = super::morale_table::fear_weights(...)` and passes `panic_fear` to `FearField::splat` with `PANIC_RADIUS`. The comment names `c.panicFear` at `:6137` and the `(death_fear, panic_fear)` tuple order.
- `src/sim/damage.rs:141-144` already used the first tuple element with `DEATH_RADIUS`; no change needed.
- New `src/sim/fear_splat_tests.rs` (52 lines), attached from `src/sim/fear.rs` as `splat_tests`, places a Soldier on a field cell centre so bilinear sampling reads the splat amount with falloff exactly 1:
  - `a_breaking_soldier_splats_its_panic_fear` drives production `step::step`, asserts the Soldier enters `FLEE`, and asserts the sampled splat equals `0.5 * SCALE = 0.15`, with the death value `SCALE = 0.3` named in the failure message.
  - `a_dying_soldier_splats_its_death_fear` drives production `damage::apply` with a lethal hit, asserts death, and asserts the sampled splat equals `SCALE = 0.3`, with the panic value `0.5 * SCALE = 0.15` named in the failure message.

## Tests run

Foreground only; raw cargo output read directly; no test run was piped through a filter.

- `cargo test --lib splats_its_`: 2 passed, 0 failed (final tree).
- `cargo test morale`: 24 passed, 0 failed (lib); 0 passed, 0 failed (bin, 48 filtered).
- `cargo test battle`: 394 passed, 0 failed, 7 ignored (lib); 10 passed, 0 failed (bin, 38 filtered).
- `cargo test determinism`: 2 passed, 0 failed (lib); 0 passed (bin).
- `cargo test --lib golden_trajectory_is_the_same_on_every_platform -- --nocapture`: 1 passed, 0 failed; printed `golden trajectory digest ee3634710035aa4f · 40 units · 1200 ticks · done=false · winner=None · macos aarch64`.
- `cargo fmt --check`: exit 0, no output.
- `cargo clippy --all-targets`: exit 0, zero warnings.

## Fail-on-old evidence

The fixed `src/sim/step.rs` was backed up to a private temporary directory, replaced with `git show HEAD:src/sim/step.rs` (the unfixed variant), the panic test was run raw, then the fixed file was restored with `cp` and compared by sha256. No other source file changed during the run.

- Backup and post-restore fixed `src/sim/step.rs` sha256: `62bceab27b8a6f80e497b11c0df683255c5d6eea585b63abbdf56455e66537ac` before and after restore (byte-identical; pre-`cargo fmt` formatting).
- Old HEAD variant sha256: `37971a8c55f8185561ceae278d8ad5abb94b36cc54ca0b805ca66a47494c6898`.
- `cargo test --lib a_breaking_soldier_splats_its_panic_fear -- --nocapture` failed: `thread 'sim::fear::splat_tests::a_breaking_soldier_splats_its_panic_fear' panicked at src/sim/fear_splat_tests.rs:35:5: panic splat used 0.3, want panicFear 0.15 (deathFear is 0.3)`; result `0 passed; 1 failed`.
- After restore, `cargo fmt` reformatted the new `let` binding onto one line, producing the final `src/sim/step.rs` sha256 `446c96b9587ae52522504e99a8f18aa845537315fb39f5894a34d7759d1e5c10`; the formatted final tree re-ran `cargo test --lib splats_its_` green.
- The death splat path was already correct before the fix, so it has no fail-on-old failure; `a_dying_soldier_splats_its_death_fear` pins its value alongside the panic regression test.

## Golden result

Golden unchanged at `0xee36_3471_0035_aa4f` (`src/sim/determinism_tests.rs`), printing `ee3634710035aa4f · 40 units · 1200 ticks · done=false · winner=None · macos aarch64`. The panic splat amplitude change does not alter the golden trajectory.

## Exact `wc -l`

```
312 src/sim/step.rs
187 src/sim/fear.rs
52 src/sim/fear_splat_tests.rs
```

`src/sim/step.rs` was 311 lines before this follow-up and gained one comment line; `src/sim/fear.rs` gained the four-line test module declaration; the new test file is 52 lines.

## Changed files

`src/sim/step.rs`, `src/sim/fear.rs`, `src/sim/fear_splat_tests.rs` (new), and this new report `docs/reports/2026-12-23-panic-splat-fix.md`. Pre-existing dirty files and untracked material left untouched: `PARITY.md`, `docs/reports/2026-12-14-hud-pass.md`, `src/sim/battle.rs`, `src/sim/cohort_intel.rs`, `src/sim/cohort_intel_tests.rs`, `src/sim/formation_sync.rs`, `src/sim/formation_tests.rs`, `src/sim/fear_order_tests.rs`, `src/sim/formation_guard_tests.rs`, `crops/`, `docs/briefs/2026-12-23-sync-order-followups.md`, and `docs/reports/2026-12-23-sync-order-followups.md`. No prior report was edited.

## Remaining blockers and observations

- **Full gate**: `scripts/gate.sh` was not run per the brief; the coordinator owns it.
- **Morale-before-brain**: remains per-unit combined in `step::step`, unchanged from the prior report.
