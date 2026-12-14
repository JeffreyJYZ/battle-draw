# 2026-12-14 — a raised animal keeps its body

## Why

The `risen-beasts` scene proved that every corpse in this port comes back as a Zombie. The bundle does not do
that: `c3:5741` and `:5761` register `ZombieBoar` and `ZombieRat` with `!0`, which keeps the corpse's own body;
`:5759` registers `ZombieGiant` without it, so a Giant takes the Zombie template. `:10538` records `risenFrom`, and
`:5134-5148` builds the raised unit as `{...base}` with `undead: true` and `radius: base.radius` for the keeping
kinds.

So a raised Boar loses its silhouette, kit and stats in our port, and the milky-eye path (reachable in the reference)
can never be seen. This is the defect the eye row was hiding.

## What to establish and change

1. **Read the bundle's raise list completely** — every `Zombie*` registration and whether it passes `!0`, and what
   `undead`/`risenFrom`/`faction`/`radius` the raised unit carries. State the full mapping (which brushes keep their
   body, which take the Zombie template).
2. **Implement that mapping** in the raise: a corpse whose kind keeps its body spawns the **same def** with
   `undead`/`risenFrom` set and the corpse's radius; a corpse whose kind does not spawns the Zombie def with the
   corpse's radius. Faction is Undead either way.
3. **Make the look follow the flag**, not the def: a kept animal body with `undead` true must draw the milky disc with
   no pupil (the eye rule already landed), and any other undead-specific look the bundle keys off `undead` rather
   than the brush.
4. **Stats stay the corpse's** for keeping kinds (the bundle takes `{...base}`); say in the report whether speed,
   hp or any per-def field is read from `risenFrom` anywhere in the bundle.

## Proof

- A test per kind class: raising a Boar corpse yields a unit whose def is Boar's, `undead` true, radius the corpse's;
  raising a Soldier or Giant yields the Zombie def with the corpse's radius; both are faction Undead.
- The existing `every_undead_unit_uses_the_zombie_brush...` test states the defect, so it must be replaced by one
  asserting the mapping, not deleted to go green.
- A 1× capture of `risen-beasts`, cropped to a raised Boar: body kept, milky disc, **no pupil** — and the live Boar
  beside it unchanged.
- Update `PARITY` row 22 (the raise was recorded as `match`, which this disproves) and row 84 (the eye branch is now
  reachable), plus the counts and buckets in the summary tables, script-checked.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-raise-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/sim/necromancer_raise.rs`, the zombie/raise entries in `src/sim/defs*` or `world*`, the
  undead-look branch in `src/visuals/draw.rs` only if the flag is not already honoured, `PARITY.md`, and one test
  module. Do **not** touch `src/editor/**`, `src/ui/**`, `src/battle/ground.rs` or terrain code.
- 200-line cap with tests counted. Entity/hash pins re-recorded only with attribution; never relax an assertion.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value, downscaled to 1280×720 before
  judging. No commits, no pushes.

## Report

`docs/reports/2026-12-14-raise-bodies.md`: the bundle's full keep/template mapping with lines, the implementation,
the stats question, the tests, the capture verdict, and the corrected rows.
