# 2026-12-23 sync-order follow-ups: strategy cadence, formation skip, fear decay phase, cohort radius

Branch `fix/sync-order-followups` at `504c60b` plus uncommitted edits; one tree, no worktree; no commits or pushes; no full gate (`scripts/gate.sh`) run, left to the coordinator. Bundle authority is `docs/research/assets/c3e6031.pretty.js`; all `c3` line numbers below are from that file.

## Bundle lines verified

- `step()` (`c3:6829-6845`) increments `tick` and advances `time` first (`:6830`), snapshots transforms, rebuilds the grid (`:6839`), calls `groups.update(u, w.a)` (`:6841`), runs the registered systems in order (`:6843`), then calls `fields.decay(w.a)` (`:6844`).
- `strategy` (`c3:5821-5870`) returns unless `tick % 15 == 0 && !holding` (`:5823`). On a run it clears each group's `hasIntel` (`:5845`), scans enemy group centroids inside `huntRange` (`:5847-5866`), and stamps `intelSince[g] = time` only on the zero-to-one edge (`:5868`). Off-cadence ticks return before clearing, so `hasIntel` persists 15 ticks.
- `formation` (`c3:5894-5954`) skips a group when `alive == 0 || drilled == 0 || size == 0` (`:5899-5900`). The charging branch (`:5901-5913`) clears `marching`/`wheeling`, releases only when `contactAge > 3 && inContact == 0`, turns `front` to the intel centroid when present, and re-lays out. Otherwise periodic re-layout runs at `size < laidOut && tick % 12 == g % 12` (`:5915`), the wheel updates continuously (`:5916-5953`), and `marching` is stamped (`:5951-5953`). The animation system separately loops every group and updates its own `marching`/`stampAt` copy (`:23836-23846`).
- `groups.update` (`c3:2871-2922`) accumulates `l[g] += x*x + y*y` (`:2897`), sets `cx/cy` (`:2911`), computes variance radius `radius[g] = 1.5 * sqrt(max(0, l[g]/n - cx^2 - cy^2))` (`:2912-2914`). The only reader is the Boar Advance brain at `:22635` (`x = n.radius[o] + 90`, with `n = t.groups` at `:22618` and target cohort `o = u.group[e]` at `:22625`). `rg -n "\.radius\[" docs/research/assets/c3e6031.pretty.js | rg -v "u\.radius\[|this\.radius\[|units\.radius\["` returns only `:22635`, plus unrelated blast/steam radii at `:27871`, `:27984`, `:28024`; `rg -n "radius" ... | awk '$1>=2700 && $1<=2935'` shows only the property declaration `:2723`, allocation `:2769` and assignment `:2914`.
- `fields.decay(dt)` (`c3:6844`) runs after all registered systems (`strategy`, `navigation`, `formation`, `conceal`, `perception`, `morale`, `brain`, `steering`, `domino`, `mines`, `peels`, `ballistics`, `fire`, `plague`, `water`, `lifecycle`, and the other entries registered in `un`).
- `morale` (`c3:6098-6146`) is a whole-unit pass over units whose `lastThink == tick`, before the whole-unit `brain` pass (`c3:6148-6187`); `perception` is its own earlier whole-unit pass (`c3:6008-6096`).
- Factual corrections: the prior sync-order report called `sync_cohort_formations` running march-stamp bookkeeping for non-drilled or empty cohorts a divergence, but the bundle's animation system is a separate all-groups pass (`c3:23836-23846`), so production keeping `track_stamp` outside the formation guard is exact; the prior report's "no cohort radius field or consumer" is incomplete because the bundle has one reader (`c3:22635`), though production has no reachable counterpart because its Boar lacks the bundle Advance sub-brain. Brief item 1's `strategy` gate and production holding equivalence are confirmed below; brief item 3's decay phase is confirmed and corrected here.

## Production changes

- **Item 1, strategy cadence/holding**: `src/sim/cohort_intel.rs:20-38` now returns immediately unless `w.tick.is_multiple_of(15)`. Production tick numbering matches the bundle because `Battle::tick` increments `w.tick` and `w.time` before `update_cohorts`, `cohort_intel::pass` and `shape_cohorts` (`src/sim/battle.rs:51-57`), so the first pass runs at tick 15 (`tick % 15 == 0`). Production holds a round through `Battle.started == false` (`src/sim/battle_setup.rs:115-117`), and `Battle::tick` returns before incrementing the tick or running any phase (`src/sim/battle.rs:43-48`), which is the equivalent of the bundle's `t.holding` gate at `:5823`; the only production caller of `pass` is `Battle::tick`. Off-cadence ticks leave `has_intel` untouched, and the existing `!had` edge stamp for `intel_since` is unchanged. New tests in `src/sim/cohort_intel_tests.rs`: `strategy_runs_only_on_fifteenth_ticks` (ticks 1..14 no intel, tick 15 scan, tick 16 keeps stale intel when foe dies, tick 30 rescans and clears) and `holding_skips_the_strategy_pass` (15 held ticks leave tick 0, `has_intel`, and `intel_since` unchanged).
- **Item 2, formation early skip**: `src/sim/formation_sync.rs:127-162` computes `members`, `drilled`, and `size`; when `members == 0 || !drilled || size == 0` it runs only `track_stamp` (the separate animation copy) and skips the charging release, periodic re-layout, and wheel. Drilled non-empty cohorts keep the exact charging branch, relayout, wheel, and stamp order, including calling `track_stamp` while the old `charging` value is still set. New `src/sim/formation_guard_tests.rs` (5 tests, attached from `src/sim/formation_tests.rs`) pins empty skip, non-drilled charging/wheel skip, non-drilled relayout skip, drilled non-empty relayout still runs, and empty-cohort animation stamp still runs.
- **Item 3, fear decay order**: `src/sim/battle.rs` removes `w.records.fear.decay(dt)` before perception and runs `self.world.records.fear.decay(dt)` after `self.lifecycle(dt)`, immediately before `self.sample(dt)` (`src/sim/battle.rs:140-142`), matching `fields.decay` after all systems at `c3:6844`. New `src/sim/fear_order_tests.rs` attached from `src/sim/fear.rs` runs the same one-unit panic tick at `dt = 0` to capture the raw tick splat, clones that field and decays it by `dt = 1`, then asserts the `dt = 1` battle field equals it; the test is independent of the splat amount.
- **Item 4, cohort variance radius**: no source change. Production `Cohort` (`src/sim/world.rs:67-147`) has no radius field; the bundle's only consumer is the Boar Advance brain (`c3:22635`), and production's Boar has only the `state::boar_alert` noise snap (`src/sim/state.rs:182-195`, called from `src/sim/step.rs:187-205`), with no Boar Advance sub-brain, so the field has no reachable production consumer and is documented in `PARITY.md` and below.
- **Item 5, morale-before-brain**: no source change. Production computes each unit's sight value, fear/noise samples, threat vector, morale target, break/panic splat, state write and movement inside one `step::step` call (`src/sim/step.rs:100-173`), called per unit sequentially from `src/sim/battle.rs:90-111`. An exact split to the bundle's whole-unit morale pass (`c3:6098-6146`) before the brain pass (`c3:6148-6187`) would require lifting perception, fear, threat and decision data for every unit before any movement, plus preserving every early-return branch in `step::step`; this is too broad for this bounded follow-up and existing state/morale behavior is left unchanged, with all targeted morale/battle tests green.
- **Item 6, PARITY**: appended one dated paragraph to `PARITY.md` recording the landed cadence, formation guard, decay phase, unreachable cohort-radius consumer, unchanged morale/brain coupling, and the pre-existing panic-splat amount observation; no row status, count or bucket moved.

## Tests run

Foreground only; raw cargo output read directly; no test run was piped through a filter.

- `cargo test cohort`: 39 passed, 0 failed (lib); 0 passed, 0 failed (bin, 48 filtered).
- `cargo test formation`: 41 passed, 0 failed (lib); 0 passed (bin).
- `cargo test flock`: 7 passed, 0 failed (lib); 0 passed (bin).
- `cargo test charge`: 17 passed, 0 failed (lib); 0 passed (bin).
- `cargo test morale`: 24 passed, 0 failed (lib); 0 passed (bin).
- `cargo test battle`: 394 passed, 0 failed, 7 ignored (lib); 10 passed, 0 failed (bin, 38 filtered).
- `cargo test determinism`: 2 passed, 0 failed; printed `golden trajectory digest ee3634710035aa4f · 40 units · 1200 ticks · done=false · winner=None · macos aarch64`.
- `cargo fmt --check`: exit 0, no output.
- `cargo clippy --all-targets`: exit 0, zero warnings.

## Fail-on-old evidence

Each behavior was tested sequentially against a temporary old variant of its source file: the working file was backed up to a private temporary directory, replaced with `git show HEAD:<path>`, the new test run raw, then restored by `cp` and sha256-checked byte-identical. No other source file changed during a run.

- **Strategy cadence** (`src/sim/cohort_intel.rs`): final sha256 before and after restore `ae2aefc56118a64acad88c8ad5e241bec88d44a65653515440b4d272592041e3`; old HEAD variant sha256 `1f4e7f6b6a4c8fcce7da07f3857763946d7136c196305d5d90f8eb9780c9afee`. `cargo test --lib strategy_runs_only_on_fifteenth_ticks -- --nocapture` failed: `thread 'sim::cohort_intel::tests::strategy_runs_only_on_fifteenth_ticks' panicked at src/sim/cohort_intel_tests.rs:113:9: strategy ran at tick 1, before tick 15`; result `0 passed; 1 failed`.
- **Formation early skip** (`src/sim/formation_sync.rs`): final sha256 before and after restore `8ae0281a144daa1d8b08bda0b923fa41b00095962bcbd52417f7b395fa0be63d`; old HEAD variant sha256 `05e6af121effaab0c35591a290c035a80feac6e2e89ca308e4c00110ddad9d6a`. `cargo test --lib guard:: -- --nocapture` failed 3 of 5: `sim::formation::tests::guard::empty_cohort_skips_charging_and_relayout` panicked at `src/sim/formation_guard_tests.rs:59:5`: `empty cohort released its charge`; `non_drilled_cohort_skips_charging_and_wheel` panicked at `:76:5`: `non-drilled cohort released its charge`; `non_drilled_cohort_skips_periodic_relayout` panicked at `:87:5`: `assertion left == right failed: non-drilled cohort was relaid` (`left: 0.0 right: 77.0`); result `2 passed; 3 failed`.
- **Fear decay order** (`src/sim/battle.rs`): final sha256 before and after restore `cf0fd923db491905f62ee493151b2a136df910054bf91f87d9635ba611ae09b5`; old HEAD variant sha256 `0d5b77fc16cac81d3de2030c47806c0c2cd031544587f1b0109b6556d5d94bfd`. `cargo test --lib a_panic_splat -- --nocapture` failed: `thread 'sim::fear::order_tests::a_panic_splat_is_decayed_at_the_end_of_its_own_tick' panicked at src/sim/fear_order_tests.rs:48:5: the tick's splat was not decayed before the tick ended: got 0.21428573, want 0.18019211`; result `0 passed; 1 failed`.

## Golden result

Golden unchanged at `0xee36_3471_0035_aa4f` (`src/sim/determinism_tests.rs`), printing `ee3634710035aa4f · 40 units · 1200 ticks · done=false · winner=None · macos aarch64`. No determinism source or assertion was edited. The decay phase move leaves per-tick sampling bit-identical while making the end-of-tick field decayed as in the bundle; the formation guard removes only inert non-drilled work for this drawing (its non-drilled cohorts have `laid_out == 0`, so no relayout fired, and `track_stamp` is preserved), and the cadence-gated intel pass did not produce a different trajectory.

## Exact `wc -l`

```
199 src/sim/battle.rs
184 src/sim/cohort_intel.rs
151 src/sim/cohort_intel_tests.rs
183 src/sim/fear.rs
52 src/sim/fear_order_tests.rs
132 src/sim/formation_guard_tests.rs
193 src/sim/formation_sync.rs
192 src/sim/formation_tests.rs
311 PARITY.md
```

Every changed or new source/test file is at or under 200 lines. `PARITY.md` is documentation and grew from 309 to 311 lines by one appended paragraph plus blank line.

## Changed files

`PARITY.md`, `src/sim/battle.rs`, `src/sim/cohort_intel.rs`, `src/sim/cohort_intel_tests.rs`, `src/sim/fear.rs`, `src/sim/fear_order_tests.rs` (new), `src/sim/formation_guard_tests.rs` (new), `src/sim/formation_sync.rs`, `src/sim/formation_tests.rs`, and this new report `docs/reports/2026-12-23-sync-order-followups.md`. Pre-existing dirty files left untouched: `docs/reports/2026-12-14-hud-pass.md` (modified), `crops/` (untracked), and `docs/briefs/2026-12-23-sync-order-followups.md` (untracked). No existing report or brief was edited; `Cargo.toml`, `Cargo.lock`, vendor and HUD files were untouched.

## Remaining blockers and observations

- **Morale-before-brain**: remains per-unit combined in `step::step`; exact separation needs a pre-movement all-unit perception/morale pass and touches every brain path, documented above and in `PARITY.md`.
- **Cohort variance radius**: `Cohort` has no radius field; the bundle field's only reader is Boar Advance (`c3:22635`), which production does not port; no reachable consumer exists to wire it to.
- **Pre-existing panic splat amount**: `src/sim/step.rs:169` destructures the first element of `morale_table::fear_weights` as `panic`, while `fear_weights` returns `(deathFear, panicFear)` (`src/sim/morale_table.rs:156-167`) and `src/sim/damage.rs:141` reads the first element as death fear. The panic splat therefore uses death fear (`0.3` for Soldier) instead of panic fear (`0.15`). It was observed but not changed in this bounded follow-up.
- **Existing deferred hunt approximation**: per-type cohorts and the `seesLurkers`/`lurk` filter from prior row 10 remain unchanged; the cadence fix only gates the existing max-range pass.
- **Full gate**: `scripts/gate.sh` was not run per the brief; the coordinator owns it.
