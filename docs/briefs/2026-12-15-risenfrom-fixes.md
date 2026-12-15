# 2026-12-15 — the risenFrom gaps: wrong sounds on template risen, and the missing raise gate

## Why

The `risenFrom` audit found three real gaps after the raise fix (`docs/reports/2026-12-15-risenfrom-audit.md`):

1. **Template risen play zombie voices.** `voices::who()` uses `u.def`; a raised Giant is a Zombie def, so its Strike
   (`arms_combat.rs:17-23`) and Death (`death.rs:56-62`) play zombie voices where the bundle's `:7446` resolves the
   sound arm through `risenFrom` back to the **base brush** (Giant smash/club and giant death). Keep-kind rises already
   match because their def is the base. This is the loudest reachable gap.
2. **`raiseable()` lacks the `v.b[type]` gate** (`c3:18426`, report `:22-32`): Dragon, Piranha and Snake corpses are
   raiseable here but have no risen type in the bundle.
3. **No "Skeleton X" naming** (`:18307`): the bundle names a risen unit `Skeleton <base>` on the result card; ours
   keys by `u.def` with no Skeleton string.

## What to change

1. **Sounds resolve through `risen_from`.** In `voices::who()` (or wherever the voice row picks `who`), a unit with
   `risen_from = Some(base)` must resolve its sound arms as the base brush, keeping the undead flag where the arms
   branch on it. Test: a raised Giant's Strike and Death pick the Giant rows (ape-smash/club, giant), not zombie,
   while a kept Boar is unchanged and an unraised Zombie still uses zombie voices.
2. **Raise gate.** Add `has_risen_type(base)` beside `keeps_body_on_raise` from the bundle's 22 risen defs; a corpse
   whose brush has no risen type cannot be raised. Test: Dragon, Piranha and Snake corpses stay down; Boar, Rat and
   Giant still rise.
3. **Naming** (only if small, display-only): the result report labels a risen unit `Skeleton <base>` where the bundle
   does; if it touches many report tests, record it in row 22 instead and say why.
4. Update `PARITY` row 22 in both tables with the audit's text and what is now fixed; counts script-checked.

## Proof

- Tests that fail on the old behaviour for (1) and (2), driving the production routing and the production raise.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-risenfrom-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/audio/voice.rs` / `src/audio/route/*` (who resolution), `src/sim/necromancer_raise.rs` and
  `defs_table.rs` (the gate), `src/ui/result_report.rs` only for the naming, their test modules, and `PARITY.md`
  row 22. Do **not** touch the mixer core, `src/editor/**`, `src/visuals/**` or terrain code.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-15-risenfrom-fixes.md`: the who-resolution change, the gate list, the naming decision, the tests
and the row.
