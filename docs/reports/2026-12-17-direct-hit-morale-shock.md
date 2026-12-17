# 2026-12-17: direct-hit morale shock reads the morale table

Implementation of `docs/briefs/2026-12-17-direct-hit-morale-shock.md`, the bounded rank-1 slice from `docs/reports/2026-12-17-next-slice-feasibility-13.md`. One tree, no worktree. No commit, push, tag, PR, gate, capture or GUI launch. `c3` = `docs/research/assets/c3e6031.pretty.js`.

## 1. Production change

`damage::apply_cause_with` now reads the target's bundle morale-table `hitShock` instead of the dead `UnitDef::hit_shock`:

```
let hit_shock = super::morale_table::for_unit(&UNIT_DEFS[w.units[target].def].name).hit_shock;
```

The write at `u.morale = (u.morale - hit_shock * m).max(0.0)` is unchanged, so the bundle's shield multiplier `m` still scales the shock (`h.morale.hitShock * m`, `c3:11018`). HP, hurt/death sounds, flash, sway, stun, push, plague, water armour and penetration are untouched.

The def field and its two assignments are removed: `UnitDef::hit_shock` (`defs.rs`), the Ant's `Some(0.25)` and the hill's `Some(0.0)` (`defs_table.rs`). `unit-stats.json` is unchanged and declares no `hitShock`. No new state.

A second one-line correction was required for faithfulness: `morale_table.rs`'s Ninja `hit_shock` went from `0.02` to `0.0`. `c3:22826` overrides only `breakAt 0.12` and `oddsWeight 0.3` on the shared module466 block, whose `hitShock` is `0` (`docs/research/assets/module466.txt:74`). Leaving `0.02` would have made this fix introduce an unsupported Ninja morale drop that old production never applied.

Live behaviour: Ape, Rat and Cheetah lose `0.03` morale per landed blow; Cavalry, Snake, Boar and Alligator lose `0.02`; Ant, Soldier, Ninja and all other zero-declaration bodies lose `0`. Shield-facing targets lose `shock * (1 - block)`. Morale clamps at `0`.

## 2. Bundle lines verified

- `c3:11018`: `u.morale[e] = Math.max(0, u.morale[e] - h.morale.hitShock * m)`; `m` from the shield term at `c3:10995-10998`.
- Nonzero declarations: Alligator `0.02` (`c3:2148`), Rat `0.03` (`:13883`), Cavalry `0.02` (`:15594`), Ape `0.03` (`:17290`), Snake `0.02` (`:20826`), Boar `0.02` (`:22518`), Cheetah `0.03` (`:23166`).
- Zero declarations: shared backline `0` (`c3:12391-12400`, `module466.txt:74`), Roman `0` (`:5570`), Zombie `0` (`:15267`), Giant override `0` (`:21399`), Ant via `:14751`, Ninja via `:22826` and `module466.txt:74`.
- `rg -i hitShock assets/data/unit-stats.json` finds no key, so no def can supply these values.
- Port values already present and now read: `morale_table.rs:130,134,138,142` (Ape/Cheetah/Cavalry/Rat), `morale_table_nonbreak.rs:49,52,55,58` (Boar/Alligator/Snake/Ant).

## 3. Factual errors found in the brief and feasibility report

1. Brief line 13 says the branch is at `5f94f24`. Actual `git log -1` is `20f746c docs: thirteenth residual slice feasibility`, a docs-only commit on top of `5f94f24`. The five production files are byte-identical at both commits (checked by `git show <rev>:<path> | shasum -a 256`), so the fail-on-old proof on `5f94f24` is exact. No source was changed by `20f746c`.
2. Brief line 7 says "correct values already exist in `morale_table.rs`". That holds for the seven nonzero units but not the Ninja: `morale_table.rs:147` carried an unsupported `0.02` against a bundle value of `0`. Corrected here; feasibility-13 line 57 flagged the question but left it unresolved.
3. Feasibility-13 line 26 names "a Roman shield-facing Ape at `blocked = 0.35`" as a shock-scaling case. This cannot exist: Roman is the only shielded def in `unit-stats.json` and its `hitShock` is `0` (`c3:5570`), so no shielded body has a nonzero shock to scale. The test uses a shield-facing Roman control (asserting `m = 0.35` and zero shock loss) instead. The `m` scaling itself is unchanged from the landed code at line 185.
4. Feasibility-13 line 52 lists the files one writer owns and omits `morale_table.rs`; the Ninja correction above is a necessary one-line addition to that set, recorded rather than dropped.

## 4. Tests

New `src/sim/hit_shock_tests.rs` (85 lines) drives production `damage::apply` with a fixed attacker and a high-HP target; every expected number is a transcribed bundle constant, never read back through `for_unit`.

- `seven_declared_units_lose_their_bundle_shock`: all seven nonzero declarations, unblocked `m = 1`.
- `zero_declaration_units_lose_nothing`: Ant, Soldier, Ninja controls.
- `shield_multiplier_still_gates_the_shock_path`: shield-facing Roman, `m = 0.35`, zero shock loss.
- `shock_clamps_morale_at_zero`: Ape with morale `0.01` clamps to `0`.

Commands and results (unpiped):

- `cargo fmt` then `cargo fmt --check`: clean, exit 0, no output.
- `cargo test --lib hit_shock_tests`: `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured`.
- `cargo test --lib morale_table_tests`: `test result: ok. 4 passed; 0 failed`.
- `cargo test --lib golden_trajectory -- --nocapture`: `golden trajectory digest fc1b6369baa50c3d · 40 units · 1200 ticks · done=false · winner=None · macos aarch64`, `1 passed; 0 failed`. `GOLDEN` is unchanged, so no re-record and no attribution note were needed.
- Seven pre-existing `unused import` / `unused_mut` warnings in unrelated test modules still appear; none is from this change, and no assertion was relaxed.

## 5. Fail-on-old evidence

With the new tests and module wiring in place, `damage.rs`, `defs.rs` and `defs_table.rs` were temporarily reverted to their `5f94f24` bytes. The reverted files were proven byte-identical to that commit before the run:

```
1174921f4777c19bb7a0cfc73f55587b64d985db4e80aae4f052c9f7a5a6299e  src/sim/damage.rs
351900f8bd1f2f16da78db23e5c48d3ddf991728bab1e3c6bf3a7dbbb5079511  src/sim/defs.rs
82539a5f766100f9ab97fe7ec1ead127b6d8db328aeb0d7e1f1b090d3fb19390  src/sim/defs_table.rs
```

`git show 5f94f24:<path> | shasum -a 256` printed those three hashes (`-` stream labels). The identical hashes also match `20f746c`.

`cargo test --lib hit_shock_tests -- --nocapture` on the reverted production, exact failing lines:

```
thread 'sim::hit_shock_tests::seven_declared_units_lose_their_bundle_shock' (58532634) panicked at src/sim/hit_shock_tests.rs:40:5:
Alligator shock 0, want 0.02
thread 'sim::hit_shock_tests::zero_declaration_units_lose_nothing' (58532637) panicked at src/sim/hit_shock_tests.rs:40:5:
Ant shock 0.25, want 0
thread 'sim::hit_shock_tests::shock_clamps_morale_at_zero' (58532636) panicked at src/sim/hit_shock_tests.rs:84:5:
assertion `left == right` failed
  left: 0.01
 right: 0.0
test sim::hit_shock_tests::shield_multiplier_still_gates_the_shock_path ... ok
test sim::hit_shock_tests::shock_clamps_morale_at_zero ... FAILED
test sim::hit_shock_tests::zero_declaration_units_lose_nothing ... FAILED
test sim::hit_shock_tests::seven_declared_units_lose_their_bundle_shock ... FAILED
test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 1635 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
Exit code: 101
```

Production was then restored from the exact edits, and the checksums matched the pre-experiment fixed baseline byte for byte:

```
3cb0f40b71d3c4a421f5d0c03f57f49b780379a4542a1c327bf72bcc03524f11  src/sim/damage.rs
867457c10863b09428a271a6008bb0c46fef450847d536a948f5b46fc5e0d17b  src/sim/defs.rs
a6496a9f644593a59bdd1e790141c7bffd9b23805095c3830e52daa6997ac35b  src/sim/defs_table.rs
1f09052983eee79307128661295ad6abcb375b0e4e5cd282cc99862d5f15bb89  src/sim/morale_table.rs
e3beefd0295041d58ef228536d24154c3e726c619b134a85e30228b9375de8d3  src/sim/mod.rs
```

`cargo fmt --check` and `cargo test --lib hit_shock_tests` were re-run after restore: 4 passed, 0 failed. No reverted production was left behind.

## 6. PARITY wording and scripted counts

`PARITY.md` row 7's `Ours` cell now cites `damage.rs:119-122` and `hit_shock_tests.rs`, and its `Delta` cell records the morale-table shock read, the shield multiplier, the Ant's 0 and the Ninja's 0. Section 1 gained a dated paragraph recording the fix. Row 7 stays `match`; no row, count or bucket moves.

Script check after the PARITY edit (row range 30-156 for section 2, 159-201 for section 3):

```
section2 rows 124
match 81
differs 36
missing 1
invented 6
section3 rows 37
accepted divergence 23
accepted by the rule 10
deliberate addition 4
```

Matches the required 124 rows, 81/36/1/6 and 23/10/4 = 37, Open none.

## 7. Performance and line caps

The new read is one `match name` in `morale_table::for_unit` per damage application, returning a copy of a const `Morale`; no allocation, no RNG draw, no new field or state, and it replaces an existing `Option` lookup on the same def. The unchanged golden digest over 1200 ticks confirms no trajectory drift in the recorded fixture. No capture was taken: morale is sim-visible.

`wc -l` after `cargo fmt`: `damage.rs` 199, `defs.rs` 193, `defs_table.rs` 127, `morale_table.rs` 167, `mod.rs` 181, `hit_shock_tests.rs` 85. All changed or new source and test files are at or below 200 lines. `PARITY.md` is 255 lines (documentation, no cap in the brief).

Changed files (the pre-existing untracked brief `docs/briefs/2026-12-17-direct-hit-morale-shock.md` is not mine and was not touched):

- `src/sim/damage.rs`
- `src/sim/defs.rs`
- `src/sim/defs_table.rs`
- `src/sim/morale_table.rs`
- `src/sim/mod.rs`
- `src/sim/hit_shock_tests.rs` (new)
- `PARITY.md`
- `docs/reports/2026-12-17-direct-hit-morale-shock.md` (this report, new)

The lane did not run `scripts/gate.sh`; coordinator ran it in main session after lane stopped: `DIRECT_HIT_SHOCK_GATE_EXIT=0`, `FMT_OK`. Log `/tmp/bd-direct-hit-morale-shock-gate.log`: `ok. 1622 passed; 0 failed; 17 ignored; finished in 92.13s`; `ok. 48 passed; 0 failed; finished in 33.86s`; `ok. 0 passed; 0 failed; finished in 0.00s`.
