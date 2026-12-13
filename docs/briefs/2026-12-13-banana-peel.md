# 2026-12-13 — the banana peel still reads as claws

## Why

`docs/reports/2026-12-13-terrain-chips.md` recorded it plainly at the time: of the seven terrain chips,
the banana peel is the weakest — recognisable in context but it reads more like yellow claws than a
peel. `ref-04-terrain.png` shows what it should be: a yellow peel with a curved body, four flaps
splaying and a short stem, drawn as a single object.

A weak chip is not a crash, but it is the one brush on the terrain tab a player has to squint at, and
it is the only one left in that review's ranked list.

## What to do

Redraw the banana peel chip so it reads as a peel at 30 px:

- a curved body with a stem, and flaps that come off it in the reference's own arrangement — the
  shapes must be one object, not four separated prongs;
- keep the terrain chip conventions the other six now follow: same art box, no team or unit tint, the
  selected-tile treatment intact, colours from the reference's own peel;
- do not change the other six terrain chips or any unit chip.

## Proof

- A test that the painted peel is one connected body: every inked sample lies within a stated distance
  of another, or the ink's connected components are at most one body plus the flaps' tips — measured
  from the painted shape, not from a flag. State which measure you used and why.
- A test that the peel's height-to-width ratio matches the reference crop's (measure it from the crop
  and record the numbers).
- A capture of `--snap-state=palette-terrain` after a rebuild with the binary mtime confirmed newer,
  and your own read of the seven chips side by side.

## Rules

- Files you own: `src/ui/chip/terrain*.rs` and their tests. Nothing else — the battle terrain test
  modules are another lane's right now.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-peel-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through
  `tail`. No commits, no pushes.

## Report

`docs/reports/2026-12-13-banana-peel.md`: the shape, the measured ratio, the connectivity test, the
capture, and whether the seven now read as one set.
