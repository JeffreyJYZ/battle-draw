# 2026-12-23 morale-before-brain whole-unit split

Branch `fix/morale-brain-split`, cut from current main content after the Grenadier-launch PR (base `df2d2d0`), one tree, no worktree. No commits or pushes. Bundle authority is `docs/research/assets/c3e6031.pretty.js`; every `c3` line number below is from that file. The full gate (`scripts/gate.sh`) was not run; the coordinator owns it.

## Bundle lines verified

- The registered systems run in `un` order from `step()` (`c3:6843`), and `groups.update` runs before all of them (`:6841`). `perception` is `:6008-6096`, `morale` is `:6098-6146`, `brain` is `:6148-6187`.
- Perception scans only `alive && nextThink <= tick` (`:6040`), sets `lastThink = tick`, then `nextThink = tick + (w.m - w.n) + rng.int(2*w.n + 1)` (`:6042-6043`). The port's constants are `THINK_MIN_TICKS = 4` and `THINK_JITTER_TICKS = 5`, so the wait is `4 + rng.int(5)`.
- While `holding`, perception clears the target and skips the rest of the body (`:6044-6047`).
- On that same think tick it chooses a target, writes `target`/`targetGen`, sets `los`, calls `reportContact` for a live cohort when not blind (`:6085-6088`), then runs `zt` when the nearest squared distance is under 12100, else zeroes `threatX/threatY/threat/odds` (`:6089-6091`), and finally samples `fear` and `noise` (`:6092-6093`). Units that do not think keep every cached array value.
- `zt` (`:4340-4386`) writes `threatX`, `threatY`, `threat` and `odds = foeStrength / ownStrength` (`:4382-4385`).
- Morale runs only for `alive && lastThink === tick` (`:6104`). Its target is `baseline*bravery - max(0, odds-1)*oddsWeight - fear*fearWeight - casualtyRatio*casualtyWeight - wound*woundWeight`, clamped to 0..1 (`:6110-6116`); `wound = 1 - hp/maxHp` (`:6108`). `noise` is not read.
- It integrates `m += (f - m) * min(1, rate*dt)` with `rate = f < m ? dropRate : recoverRate` (`:6118-6122`).
- If `state !== Flee`, it breaks when `canBreak && m < breakAt && !holdsNerve`, calling `_t.b(u,i,Flee)` and splatting `panicFear` over 70 px (`:6123-6139`). Otherwise, when already `Flee`, it writes `Idle` if `m > rallyAt && stateTime > minFleeTime` (`:6140-6143`).
- `_t.b` (`:11554-11556`) writes the state and zeroes `stateTime` only when the state changes; it never touches `timer`.
- The brain increments `stateTime` itself at the top of its loop (`:6156`), after morale has read it.

## Production changes

- `src/sim/perception.rs` (new, declared as `step::perception`): `pass(&mut World) -> Vec<Option<usize>>` ports the perception system. On a think tick it advances `last_think`/`next_think` with the bundle wait, acquires through the existing `step::acquire`, stores the target, reports contact, then caches `threat_x/threat_y/threat/odds/fear/noise`. On other ticks it keeps the target while it is alive and leaves every cached field alone.
- `src/sim/morale_pass.rs` (new, declared as `step::morale_pass`): `pass(&mut World, dt)` ports the morale system over alive units with `last_think == tick`. It integrates from the cached `odds`/`fear`, cohort casualty and wound, then writes `Flee` (with `Morale::panic_fear` over `fear::PANIC_RADIUS`) or rallies to `Idle`. `set_state` mirrors `_t.b`.
- `src/sim/step.rs`: `step::step` is now the brain only. The fear/noise samples, `zt`, morale target, morale integration, break/rally decision and panic splat are gone. It keeps every existing branch in order (prop, blind re-aim, reload gate, `stateTime`, animation channels, Dragon, toss, stun, airborne, Giant, holds-ground, Boar alarm, reaction pause, state write, reload cancel, Charge/markEngaged, hold alert/fallthrough, blind wander, face, ant, Necromancer, drilled march, movement, attack). A unit already in `Flee` keeps `Flee`; `state::decide` is only called for other states, because the morale pass owns the exit.
- `src/sim/battle.rs`: the inline perception loop is replaced by `step::perception::pass(w)` and `step::morale_pass::pass(w, dt)`, both before the brain loop, matching perception then morale then brain.
- `src/sim/unit.rs`, `src/sim/unit_mk.rs`, `src/sim/spawn_unit.rs`: new cached `Unit::odds: f32`, initialised to 0 like the bundle's typed array.
- `src/sim/determinism_tests.rs`: golden re-recorded with a dated attribution.
- `PARITY.md`: one appended dated paragraph recording the split and the holdsNerve correction.

## Corrections to prior records

- `docs/reports/2026-12-23-sync-order-followups.md` item 5 said morale-before-brain stays combined per unit and would need a full pre-movement pass. That pass is now the landed design; the note is superseded.
- The same report's "pre-existing panic splat amount" observation said `src/sim/step.rs:169` bound the first `fear_weights` element. At this base the tree bound the second (`let (_, panic_fear)`), so that record was already stale, and the splat now reads `Morale::panic_fear` directly.
- `src/sim/morale_table.rs` says `holdsNerve` is declared by the Giant at `c3:23349-23352`. The only `holdsNerve` in the bundle is in the Cheetah's own brush module (its morale block is `:23160-23176`, and the port's Cheetah row matches those numbers); the Giant's block (`:21395-21402`) declares none. The port's static `holds_nerve = true` for the Giant is therefore an approximation with the brushes reversed. It was kept to avoid rewiring the Cheetah's sub-state machine inside this split, and is recorded in `PARITY.md`.
- The brief's `perception :6007-6096` starts one line early (the array bracket is `:6007`, the function `:6009`) and `morale :6097-6146` / `brain :6147-6190` likewise include their brackets; the bodies match. Its cadence, target terms, 70 px splat, `min(1, rate*dt)` and the rally guard are all confirmed.

## Tests run

Foreground only, raw output, no test run piped through a filter.

- `cargo test --lib morale_pass`: 8 passed, 0 failed (new split tests).
- `cargo test --lib perception`: 5 passed, 0 failed (2 new retention/target tests plus existing matches).
- `cargo test --lib morale`: 32 passed, 0 failed.
- `cargo test --lib fear`: 15 passed, 0 failed.
- `cargo test --lib ai`: 359 passed, 0 failed, 4 ignored.
- `cargo test --lib state`: 46 passed, 0 failed.
- `cargo test --lib step`: 94 passed, 0 failed.
- `cargo test --lib battle`: 394 passed, 0 failed, 7 ignored.
- `cargo test --lib determinism`: 2 passed, 0 failed.
- `cargo test --lib demo`: 31 passed, 0 failed.
- `cargo test --lib app_view`: 3 passed, 0 failed.
- Whole suites: `cargo test --lib` 2072 passed, 0 failed, 17 ignored; `cargo test --bin battle-draw` 48 passed, 0 failed.
- `cargo fmt --check`: exit 0, no output.
- `cargo clippy --all-targets`: exit 0, zero warnings.

The new tests in `src/sim/morale_brain_tests.rs` and `src/sim/perception_tests.rs` cover: morale moving only on a think tick, the bundle rethink cadence, cached `fear/noise/threat/odds` across non-think ticks (and updating on a forced think), a break writing `Flee` before the brain moves away from a perceived foe, the exact `panicFear` splat over 70 px, rally only past `minFleeTime`, no second splat while fleeing, the holdsNerve control, and target retention between thinks.

## Fail-on-old evidence

Each behavior ran sequentially against a temporary old variant, then the working file was restored and sha256-checked byte-identical. No other source file changed during a round.

- **Morale cadence and perception caching** (`src/sim/step.rs`): working sha256 before and after `9312a70d3d7947aee9d0c9306c6ca2db27373114d864acc9992f83f134318c05`; old variant (`git show HEAD:src/sim/step.rs` plus the two module declarations so it compiles) `c32be87c13f4e53952978927300e80d864c2a042a661663c9753b7799dea5e32`.
  - `morale_moves_only_on_a_think_tick` failed: `assertion left == right failed: morale moved on a non-think tick`, `left: 0.5031894`, `right: 0.5021298`.
  - `cached_perception_fields_survive_non_think_ticks` failed: `assertion left == right failed: a non-think tick resampled perception`, `left: (0.0, 9.714476, 0.9909091, 0.0, 0.9909091, 0.45454544)`, `right: (0.0, 0.71999997, 0.45454544, 0.0, 0.45454544, 0.45454544)`.
- **Break before the brain** (`src/sim/battle.rs`): working sha256 before and after `66e892aedf76131f9e87c59e99552f61d7ee91204e7dce8516e3f43f081419f2`; old variant (`git show HEAD:src/sim/battle.rs`, which has no morale pass) `cf0fd923db491905f62ee493151b2a136df910054bf91f87d9635ba611ae09b5`.
  - `a_break_writes_flee_before_the_brain_moves` failed: `assertion left == right failed: did not break`, `left: 0`, `right: 5`.

## Golden result

Golden moved from `0x106d_a3fa_2e34_8d2e` to `0x9998_28a3_5a9e_daed` (`src/sim/determinism_tests.rs`), printing `999828a35a9edaed · 40 units · 1200 ticks · done=false · winner=None · macos aarch64`. Attributed to the phase split: perception samples and threat are cached per think tick, morale breaks and rallies before the brain, a rally reads the previous tick's `stateTime`, and the panic splat lost its non-bundle HP guard. Drawing, seed, 1200 ticks, 40 units, `done=false` and `winner=None` are unchanged; no assertion was relaxed.

## Exact `wc -l`

```
 247 src/sim/unit.rs
 101 src/sim/unit_mk.rs
 107 src/sim/spawn_unit.rs
 308 src/sim/step.rs
 177 src/sim/battle.rs
  60 src/sim/perception.rs
  48 src/sim/perception_tests.rs
  64 src/sim/morale_pass.rs
 183 src/sim/morale_brain_tests.rs
 200 src/sim/fear_tests.rs
  53 src/sim/fear_splat_tests.rs
  52 src/sim/fear_order_tests.rs
 119 src/sim/battle_tests_morale.rs
 214 src/sim/determinism_tests.rs
 318 PARITY.md
```

Every new file is under 200 lines. `src/sim/unit.rs` (243 before), `src/sim/step.rs` (340 before, now 308), `src/sim/determinism_tests.rs` (206 before) and `src/sim/fear_tests.rs` (exactly 200) are existing at-cap or over-cap files with minimal edits; `step.rs` and `battle.rs` shrank. `PARITY.md` is documentation and grew by one appended paragraph plus a blank line.

## Changed files

`PARITY.md`, `src/sim/battle.rs`, `src/sim/battle_tests_morale.rs`, `src/sim/determinism_tests.rs`, `src/sim/fear_order_tests.rs`, `src/sim/fear_splat_tests.rs`, `src/sim/fear_tests.rs`, `src/sim/morale_brain_tests.rs` (new), `src/sim/morale_pass.rs` (new), `src/sim/perception.rs` (new), `src/sim/perception_tests.rs` (new), `src/sim/spawn_unit.rs`, `src/sim/step.rs`, `src/sim/unit.rs`, `src/sim/unit_mk.rs`, and this new report.

Pre-existing dirty files left untouched: `docs/reports/2026-12-14-hud-pass.md` (modified), `crops/` (untracked), and `docs/briefs/2026-12-23-morale-brain-split.md` (untracked). No existing report or brief was edited; `Cargo.toml`, `Cargo.lock`, vendor and HUD files were untouched.

## Remaining blockers and approximations

- **holdsNerve is static and misattributed**: `Morale::holds_nerve` is a table bool, true only for the Giant, while the bundle's sole `holdsNerve` is the Cheetah's sub-state function. Exact parity needs the Cheetah's pounce/maul/leap sub-states mapped, which is outside this split.
- **Held worlds**: `Battle::tick` returns before any phase while `!started`, so targets are not cleared as `:6044-6047` does. This is the existing equivalence kept deliberately.
- **Perception target choice** is still the port's `step::acquire`, not the bundle's full boss/steam/lurk selection; the split only moved when it and its cached samples run.
- **`los`**: the bundle stores a per-unit `los` on the think tick; the port has no stored `los` field and continues to compute line of sight where it is needed.
- **Full gate**: not run per the brief; the coordinator owns it.
