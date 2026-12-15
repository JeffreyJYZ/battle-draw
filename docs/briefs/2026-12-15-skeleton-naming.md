# 2026-12-15 — name a risen unit "Skeleton <base>" on the result screen

## Why

The `risenFrom` audit's third gap is recorded, not fixed: the bundle names a risen unit `Skeleton <base>`
(`:18307`) wherever the unit's name is shown; our result report keys by `u.def`, so a raised Boar is reported as a
plain `Boar` and a raised Giant as `Zombie`. The previous lane left it because `UnitRow.name` is `&'static str` and
the tally keys by def, so a dynamic name means touching `result_state.rs` and its report tests — a lane's worth of
work, not a one-line change.

## What to establish and do

1. **The bundle's naming.** Read `:18307` and the report's row building: when exactly a line reads `Skeleton <base>`,
   how it interacts with the base's own row (merged into one `Skeleton Boar` line? separate from live Boar?), and
   the order it appears in.
2. **Our report.** Read `src/ui/result_state.rs` and `src/ui/result_report.rs` (plus `UnitRow`): how rows are tallied
   and named today. Decide the smallest representation that keeps live rows static while a risen row carries its own
   name (e.g. a per-row name `String`/`Cow`, or a key of `(def, risen)` with a display-name function).
3. **Implement it** to match the bundle: a risen unit counts on its own `Skeleton <base>` line, not merged with live
   units of the base, and a raised Giant is `Skeleton Giant`, not `Zombie`.
4. Update the report tests that name rows, and add one asserting: a field with a live Boar, a raised Boar and a dead
   Giant's raised Giant produces rows `Boar`, `Skeleton Boar`, `Skeleton Giant` (order as the bundle sorts them).
5. Update `PARITY` row 22 in both tables: the naming element of the residual is now implemented; state what remains
   (one Zombie def, two faction teams). Counts script-checked.

## Proof

- The test above, failing on the old def-keyed rows.
- No capture is required: this is a text row in the result card; if a `--snap-state=result` capture is cheap after a
  rebuild, mention it, but the test is the proof.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-skeleton-name-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/ui/result_state.rs`, `src/ui/result_report.rs` (and the `UnitRow` definition wherever it lives),
  their tests, and `PARITY.md` row 22. Do **not** touch `src/sim/**`, `src/audio/**`, the mixer, or `src/editor/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-15-skeleton-naming.md`: the bundle's rule with lines, the representation chosen, the tests and
the row.
