# 2026-12-15: name a risen unit "Skeleton <base>" on the result screen

## The bundle's rule

`E(t)` in module 573 (`docs/research/assets/c3e6031.pretty.js:18306-18309`), exported as `g` at `:18275-18277`:

```js
function E(t) {
  const e = v.c[t].risenFrom;
  return "Skeleton ".concat(v.c[null != e ? e : t].name);
}
```

`He(base, type, keep)` stamps `risenFrom: base.type` and `name: "Zombie " + base.name` on each risen def (`:5129-5173`, especially `:5141-5145`); `E` deliberately bypasses that `Zombie X` name and uses the corpse brush's name. The naming helper is read in the debug stats overlay (`:10468-10480`) and through `countName` (`:10504-10506`).

Rows come from `record.summary()` (`:9879-9936`): `fielded` is a `Map` keyed by the spawned unit's own `type` (`:9886-9894`), so a risen unit keys a different entry from the base that spawned it. `teamRows` (`:10044-10068`) sorts those entries by fielded count descending and appends `Total` only when more than one brush took part. Risen types are registered after every base type (`:5740-5786`), so their ids sort above the base ids at a fielded-count tie. The visible shape is therefore three separate lines: a live `Boar`, a `Skeleton Boar`, and a `Skeleton Giant` for a template Giant corpse, with no `Zombie` line for that risen unit.

## Representation chosen

`RowKey` (`src/ui/result_report.rs:13-49`) is the tally key: `Live(brush)` or `Risen(corpse_brush)`. `Report::from_battle` keys each world unit by `Risen(base)` when `u.risen_from` is set and by `Live(u.def)` otherwise, so the keep-kind Boar and the template Giant both get their own rows and neither folds into a live row.

`UnitRow.name` became `Cow<'static, str>` (`src/ui/result_state.rs:71`). Live and `Total` rows borrow the existing static strings, so their representation is unchanged and no allocation is added to the ordinary path. Only a risen row owns a string, built by `RowKey::name()` as `format!("{}{base}", copy::SKELETON)`. The prefix lives with the rest of the result copy in `src/ui/result_copy.rs`. The row's `brush` stays the corpse brush, so the existing icon lookup keeps working without a risen icon set. Sorting is fielded count descending, then live before risen, then brush id ascending, which matches the bundle's type-id order. The view needs one line, `text(unit.name.as_ref())`, and the closed-copy test now recognises `Skeleton <brush>` as reference copy.

`RowKey` lives in `result_report.rs` rather than `result_state.rs` because it belongs to the tally and keeps `result_state.rs` under the 200-line cap. The battle-driven test has its own module, `src/ui/result_state_risen_tests.rs`, for the same reason: final line counts are 191, 143, 70 and 137 for `result_state.rs`, `result_state_tests.rs`, `result_state_risen_tests.rs` and `result_report.rs`.

## Tests

`src/ui/result_state_risen_tests.rs`, `a_risen_unit_gets_its_own_skeleton_row`: builds a real battle with a live Boar far from the action, a Boar corpse and a Giant corpse near a Necromancer, kills the two corpses through `damage::apply`, clears the blow clock and ticks 90 frames. It asserts both corpses were raised by the production raise path, then drives `Report::from_battle` and checks that the rows contain `Boar`, `Skeleton Boar` and `Skeleton Giant`, contain no `Zombie` row, that `Boar` precedes `Skeleton Boar` precedes `Skeleton Giant`, and that the live `Boar` row still shows the two fielded spawns (the live one plus its corpse) with one survivor. The old def-keyed report has no `Skeleton` rows and reports the risen Giant as `Zombie`, so the name assertions fail on it.

Updated row-naming tests: `rows_are_heaviest_first_and_end_in_a_total` and `a_single_brush_team_gets_no_total_row` now feed `RowKey::Live`, and the `UnitRow` literal in `lost_is_fielded_minus_survived_and_never_negative` uses a borrowed `Cow`.

## PARITY row 22

Both tables now record naming as implemented and leave exactly two residuals: one Zombie def and two faction teams. Counts were script-checked again: `rg -n 'He\('` restricted to `c3e6031.pretty.js:5740-5786` gives 22 registrations, 11 with `!0` and 11 template; `raise_defs.rs` lists 11 keep and 11 template names. The ambient zombie, gallop and palette entries remain moot as before.

## Verification

`cargo fmt` and `cargo fmt --check` clean. One `scripts/gate.sh` run redirected unpiped to `/tmp/bd-skeleton-name-gate.log` returned `GATE_EXIT=0`:

```
test result: ok. 1414 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 98.34s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 90.20s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The new test and the updated `rows_are_heaviest_first_and_end_in_a_total` both read `ok` in that run. No capture was taken: this is a text row and the battle-driven test is the proof. No commits or pushes.
