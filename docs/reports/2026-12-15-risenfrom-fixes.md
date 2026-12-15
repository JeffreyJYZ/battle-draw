# 2026-12-15 — risenFrom fixes: template voices and the corpse-type gate

Fixes gaps 1 and 2 of `docs/reports/2026-12-15-risenfrom-audit.md`. Gap 3 (naming) is
recorded, not implemented, with the reason below. No commit, no push.

## Who resolution (gap 1)

`src/sim/voices.rs:26-33`: `who(u)` now reads `u.risen_from.unwrap_or(u.def)` for the
brush instead of `u.def` alone. The bundle resolves `b = c.c[e].risenFrom ?? e` before
every brush-conditional sound arm (`c3e6031.pretty.js:7446`), so a risen unit is
voiced as its corpse brush; `undead` is left on `u.extracted_undead()` (`:24`), which
preserves the paired `y = j(e)` branch (`:7451`). Keep kinds are unchanged because
their `def` already is the base; the Zombie def of a template risen is replaced by
the base brush. No voice or route table was edited: `Voice` rows and `route/*` arms
were already correct once `Who.brush` is right.

Ownership note: the brief listed `src/audio/voice.rs` and `src/audio/route/*` for who
resolution, but `who()` is defined in `src/sim/voices.rs`, which the audit also names
as the fix site. The production change is the one line there; no audio source was
touched. The new test lives under `src/audio/tests/` and drives `who()` into the real
mixer route.

## Corpse-type gate (gap 2)

`src/sim/raise_defs.rs:43`: `has_risen_type(name)` is true for exactly the bundle's 22
registered bases (`c3:5740-5786`), implemented as the eleven `!0` keep kinds from
`keeps_body_on_raise` plus the eleven template kinds. Re-exported from
`src/sim/defs_table.rs:59` so every existing caller keeps its path. The predicates
were split into `raise_defs.rs` to keep `defs_table.rs` under the 200-line cap
(161 lines after the split).

`src/sim/necromancer_raise.rs:33`: `raiseable()` now requires
`has_risen_type(&UNIT_DEFS[u.def].name)`, the port's `void 0 !== v.b[e.type[s]]`
(`c3:18607`). Dragon, Piranha and Snake corpses are rejected; Boar, Rat and Giant
still rise. The gate also filters `nearest_corpse` and `reserved_corpse`, which share
`raiseable`.

Script-checked counts over `docs/research/assets/c3e6031.pretty.js`, lines
5740-5786: 22 `He(...)` registrations, 11 with the `!0` keep flag, 11 template,
22 unique risen type names. The test asserts our two lists sum to 22 and that
Dragon/Piranha/Snake/Zombie/AntHill are absent.

## Naming (gap 3) — recorded, not implemented

Not display-only-small. `UnitRow.name` is `&'static str` (`src/ui/result_state.rs:67`),
so `Skeleton <base>` needs a computed name and a risen-keyed brush id, which changes
`UnitRow`, `report_for`, `brush_name`, the view and the report tests. Only
`src/ui/result_report.rs` was in scope for this lane, and it cannot carry a distinct
dynamic row name alone. Row 22 records the reason.

## Tests

- `src/audio/tests/risen_voice.rs` (registered in `src/audio.rs`):
  `raised_template_giant_strikes_and_dies_as_a_giant` — `who()` returns `Brush::Giant`,
  Strike routes to `ApeSmash + Club`, Death is silent (smash + giant are empty banks);
  `unraised_zombie_keeps_zombie_voices` — ZombieBite on Strike and a Death + Zombie
  call on Death; `kept_boar_is_unchanged_by_the_risen_resolution` — a kept risen Boar
  still strikes with `Boar`. All three go through `sim::voices::who()` into
  `Mixer::play_event_from`, so they drive production routing.
- `src/sim/necromancer_raise_tests.rs`: `corpses_without_a_risen_type_stay_down`
  builds six dead bodies around a Necromancer and calls the real `raise()`. Boar,
  Rat and Giant come back; Dragon, Piranha and Snake stay down; exactly three rise.
- `src/sim/defs_table_tests.rs`: `has_risen_type_covers_the_bundle_22_bases`
  checks the 11 + 11 = 22 list and the rejects.

Fail-on-old proof: with `who()` reverted to `u.def` and the gate removed from
`raiseable()`, `raised_template_giant_strikes_and_dies_as_a_giant` failed with
`left: Zombie right: Giant` and `corpses_without_a_risen_type_stay_down` failed with
`Dragon has no risen type and must stay down`. Both fixes were then restored and
`cargo test --lib risen` reported `23 passed; 0 failed`.

`cargo fmt` and `cargo fmt --check` are clean.

## PARITY

Row 22 updated in both tables: the detailed row now records the 22 = 11 + 11 count,
the six `risenFrom` lookups, the two fixes, the naming decision and the moot items;
the bucket row records the same outcome in brief.

## Gate

One unpiped `scripts/gate.sh` run to `/tmp/bd-risenfrom-gate.log`: `GATE_EXIT=0`.
Every `test result:` line:

- `test result: ok. 1413 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 945.69s` (lib)
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 194.31s` (main)
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` (doc-tests)

The five new tests all appear as `ok` in that log: the three `audio::risen_voice_tests::*`,
`sim::defs_table::tests::has_risen_type_covers_the_bundle_22_bases` and
`sim::necromancer::raise_impl::tests::corpses_without_a_risen_type_stay_down`.
`cargo fmt --check`, `cargo clippy` and the release build also passed under the gate.
