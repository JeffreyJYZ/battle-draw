# 2026-12-17 — row 28 per-def `iceGrip`, phase 1

Implementation of `docs/briefs/2026-12-17-ice-grip-per-def.md`, the rank-1 slice
from `docs/reports/2026-12-17-large-slice-decomposition.md`. One tree, no worktree,
no commit, no push, no GUI launch or capture. Bundle citations are lines in
`docs/research/assets/c3e6031.pretty.js` (`c3`).

## 0. Factual checks and corrections

1. All five declaration literals in brief line 7 and report section 3 were read
   and confirmed: Dragon `iceGrip: 1` (`c3:1446`), Cavalry `0.05` (`:15614`),
   Ape `1` (`:17248`), Giant `1` (`:21359`), Cheetah `0.6` (`:23146`). The
   constants `S = 0.2` / `M = 0.35` are at `c3:16688-16689`.
2. The grip law was read at `c3:17005-17010`, not taken from the report:
   `he = J(...)`, `de = he`, then on ice `g = iceGrip ?? S`, `de = he * g`,
   `he *= Math.max(g, M)`. So `(accelGrip, decelGrip) = (max(g, M), g)` exactly
   as brief line 8 and report line 74 state. The three later consumers are also
   present where cited: crack suppression `>= 0.5` (`:6523`), speed threshold
   (`:17086-17094`), footstep/slip `< 0.5` (`:23891`). All stay deferred.
3. **Brief line 14 factual error:** it says the current branch is
   `fix/ice-grip-per-def` at `8a0d1cd`. The branch name is right, but its HEAD at
   the start of this run was `36813e4` ("docs: third feasibility and large slice
   decomposition"), one commit above `8a0d1cd`. `git diff --stat 8a0d1cd..36813e4`
   shows four docs files added and no source change, and `git rev-parse
   origin/main` is `8a0d1cd`, so the production tree really was merged main and
   the fail-on-old baseline is unaffected.
4. **Decomposition report line 112 overstates the fail-on-old case:** "Every
   per-def assertion fails there" is not literally true. Old `grip_for` returns
   `(0.35, 0.2)` for every body. Cavalry's *accel* assertion passes on old because
   its new accel factor `max(0.05, 0.35) = 0.35` equals the old 0.35; only its
   *decel* assertion fails (0.05 vs 0.2). The Soldier control passes by design
   because its fallback is the same `S = 0.2`. The four remaining defs fail on
   both halves. The proof below captures the first failing assertion and also
   records the Cavalry decel result; nothing was relaxed to make the claim true.
5. Line-count estimates in the decomposition report were conservative in one
   direction only: it estimated `defs.rs` at 194 and a ~100-line test file; the
   landed files are 195 and 133 lines. `motion.rs` landed at 189, under the
   200-line cap as predicted. No file exceeds the cap.
6. No other factual error was found in the brief, the decomposition report or the
   earlier feasibility files that it cites.

## 1. Production and data changes

- `src/sim/defs.rs`: added `#[serde(default)] pub ice_grip: Option<f32>` to
  `UnitDef`, beside `turn_speed_falloff`. `rename_all = "camelCase"` maps it to
  the bundle's `iceGrip`, and `serde(default)` keeps every undeclared row at
  `None` so `UNIT_DEFS` still deserializes all 21 JSON rows plus the two
  synthetic defs (`SoldierAnt`, `AntHill`).
- `assets/data/unit-stats.json`: five rows gained the exact bundle value, placed
  after `mass`: Cavalry `0.05`, Ape `1`, Cheetah `0.6`, Giant `1`, Dragon `1`.
  No other row was touched and no value was invented.
- `src/sim/motion_grip.rs` (new, 34 lines): holds `ICE_GRIP_DEFAULT = 0.2`,
  `ICE_GRIP_FLOOR = 0.35`, the pure `ice_grip_factors(g) = (g.max(FLOOR), g)`,
  and `grip_for`. `grip_for` keeps the original live-ice, non-prop and
  non-aquatic gates byte-for-byte and only changes the ice return from the fixed
  `(0.35, 0.2)` to the per-def factors. There is still no oil field, so that
  factor remains 1 and the case is unchanged.
- `src/sim/motion.rs`: removed the two grip constants and `grip_for`, added
  `#[path = "motion_grip.rs"] pub mod motion_grip;` plus `pub use
  motion_grip::grip_for;`, and kept the `apply` call site unchanged. Declared the
  new test module with `#[cfg(test)] #[path]`, matching the existing test-module
  pattern; no `mod.rs` change.
- `ICE_FRICTION` in `terrain_hazards.rs` and its `battle.rs` consumer are a
  separate pass and were not touched. No new `Unit`, `World`, renderer or pool
  state, no art and no audio behavior change.

## 2. Tests

`src/sim/motion_ice_grip_tests.rs` (new, 133 lines) drives the production
`motion::apply` once per case on a live sheet built from a Water and an Ice
terrain plus `rebuild_water()`, asserted with `frozen_at`. Every expected value
is an independent bundle oracle held in named constants; the file reads no new
production field or helper, so it compiles on unmodified HEAD.

- `per_def_accel_grip_on_live_ice`: one tick from rest toward a 600 px/s goal,
  asserting `vel.x = accel * max(g, M) * dt` for Dragon, Ape, Giant, Cheetah,
  Cavalry and the undeclared Soldier fallback.
- `per_def_decel_grip_on_live_ice`: braking from 100 px/s toward rest,
  asserting `vel.x = 100 - accel * g * dt` for the same six bodies. This is what
  pins Cavalry's raw 0.05 decel grip.
- `ice_law_floors_accel_but_not_decel`: Cavalry's `g = 0.05` forward grip is
  floored at 0.35 while its braking grip stays 0.05, the `c3:17010` split.
- `off_ice_props_and_aquatic_keep_full_grip`: all six bodies off ice, plus the
  Piranha and the AntHill prop on a live sheet, keep the 1/1 path.

Targeted result (`cargo test --lib ice_grip`, redirected to
`/tmp/bd-ice-grip-targeted.log`, read after completion, not piped):

- `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1571 filtered out;
  finished in 0.01s` (log line 64).
- The first compile attempt failed with `E0432` because the new module used
  `super::defs` / `super::world` while `#[path]` nests it one level deeper than
  the parent; corrected to `crate::sim::...`, then green. No production logic
  was changed by that fix.

## 3. Fail-on-old proof

Procedure: saved the three new production files with `cp` into a private
`mktemp -d`, restored `defs.rs`, `motion.rs` and `unit-stats.json` from `HEAD`
with `git show HEAD:<path>`, re-added only the `#[cfg(test)] #[path]` test hook
to the old `motion.rs`, and ran the exact accel test. Restored the saved files
with `cp` and checked SHA-256 before and after.

- Old-baseline checksums matched the pre-edit baseline recorded at the start:
  `defs.rs 4a7821e7…`, `motion.rs d1ae6b6a…`, `unit-stats.json 85441e1a…`.
- Failing command:
  `cargo test --lib sim::motion::ice_grip_tests::per_def_accel_grip_on_live_ice -- --exact --nocapture`
  redirected to `/tmp/bd-ice-grip-fail-on-old.log`; exit 101.
- Exact first failure (log lines 60-61):
  `thread 'sim::motion::ice_grip_tests::per_def_accel_grip_on_live_ice' (55051789) panicked at src/sim/motion_ice_grip_tests.rs:58:9:` /
  `Dragon: accel velocity 1.5167, want 4.3333`.
- Log line 70: `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured;
  1574 filtered out; finished in 0.00s`.
- Restored checksums matched the saved new versions exactly:
  `defs.rs 351900f8…`, `motion.rs b4a83534…`, `unit-stats.json 3f8b5181…`. No
  reverted production was left in the tree.

## 4. PARITY wording and scripted counts

`PARITY.md` row 28 stays `differs`; its "Ours" citations now name
`sim/motion_grip.rs` and `sim/motion_ice_grip_tests.rs`, and its text records the
five values, the fallback and the `(max(g, M), g)` law while removing per-def
`iceGrip` from the deferred list. The row-28 bucket in section 3 and the
section 5 admitted-arms bullet were reworded to defer only the oil field, the
crack/speed/footstep grip consumers (`c3:6523`, `:17086-17094`, `:23891`) and the
`face`/`heading` pair. No status moved and no count changed.

Script check, same two `awk` pipelines as
`docs/reports/2026-12-16-record-consistency.md`, run before and after:

- Section 2: `36 differs`, `6 invented`, `81 match`, `1 missing` (124 rows,
  `81+36+1+6 = 124`).
- Section 3: `10 accepted by the rule`, `23 accepted divergence`,
  `4 deliberate addition` (sum 37, equals `differs 36 + missing 1`).
- Sub-rows `80a` match, `80b` differs, `80c` differs still present.

## 5. Performance notes

`grip_for` now does one `Option::unwrap_or` and one `max` per `apply` call on a
live-ice cell instead of returning two constants, and reads one extra field from
the already-indexed `UnitDef`. It remains O(1) with no allocation. The six new
tests each build a small `World` and run a single `motion::apply`; they finished
in 0.01 s in aggregate. Targeted compilation was ~53 s because the whole test
binary is rebuilt; this is a build cost, not a runtime cost.

## 6. Gate

`cargo fmt` then `cargo fmt --check` were run before the gate: both clean
(`FMT_OK`). The full gate was started with `background: true` and run unpiped to
`/tmp/bd-ice-grip-per-def-gate.log` (1860 lines):

`scripts/gate.sh > /tmp/bd-ice-grip-per-def-gate.log 2>&1; echo GATE_EXIT=$?`
→ `GATE_EXIT=0`.

Every `test result:` line in that log:

- line 1797 `test result: ok. 1558 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 204.79s`
- line 1851 `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 23.11s`
- line 1857 `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

`cargo clippy` emitted 11 pre-existing warnings (10 lib, 1 bin) and none named
`defs.rs`, `motion.rs`, `motion_grip.rs` or `motion_ice_grip_tests.rs`; the gate
still exited 0. `cargo build --release` finished at log line 1860.

## 7. Changed files and line caps

- `src/sim/defs.rs`: 195 lines (was 190).
- `src/sim/motion.rs`: 189 lines (was 200).
- `src/sim/motion_grip.rs`: 34 lines (new).
- `src/sim/motion_ice_grip_tests.rs`: 133 lines (new).
- `assets/data/unit-stats.json`: 24 lines, five rows edited.
- `PARITY.md`: 247 lines, three lines edited.
- `docs/reports/2026-12-17-ice-grip-per-def.md`: this report (new).

All changed or new source and test files are at or under the 200-line cap.
