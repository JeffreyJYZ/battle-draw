# 2026-12-13 — a scene with one brush of every family, so the field can be seen

## Why

`docs/reports/2026-12-13-dragon-wing.md` could not show its own fix on the field: no snap scene draws
a Dragon, so the capture contained Soldiers, Snipers, a Wall and a Tree and nothing else. The same is
true for Cavalry, Zombie and most of the other three categories — the palette has 29 brushes and the
field has only ever been captured with two of them.

Every visual defect found this week came from a capture. A scene that draws one brush of each family
on both sides of the midline closes that hole for all of them at once.

## What to do

Add a snap scene (`src/demo.rs`, `SnapState`, registered in `src/main.rs`) that:

- draws a small, mixed force on each side of the midline — at least one Army, one Animal, one Mythical
  and one Terrain brush per side, chosen so the wide ones (Cavalry, Dragon, Alligator) appear too,
  since they are the shapes the recent geometry work changed;
- runs a few seconds so units have moved and posed, then pauses, so the frame is stable and repeatable;
- keeps the counts panel informative (one row per brush drawn);
- reuses the existing seeded setup rather than inventing a second one.

Name it for what it is (`bestiary` or similar) and say which brushes it draws.

## Proof

- A test that drives the real scene builder: the state is paused, both sides have units, and the
  brushes drawn include at least one from each category, plus a wide one (Cavalry, Dragon or
  Alligator). Assert on the scene state, then on the view containing the expected unit keys.
- One capture: `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
  docs/research/captures/2026-12-13/bestiary.png --settle --snap-state=<name>` after a rebuild whose
  binary mtime is newer than your files. Look at it and report what each family reads like on the
  field — in particular whether the Dragon's folded wing and the Cavalry's rider are visible at unit
  scale, which is the question this scene exists to answer.

## Rules

- Files you own: `src/demo.rs`, `src/main.rs`, `src/demo_tests.rs`. Nothing else — the terrain and
  visual modules belong to other lanes' recent work, and do not change any drawing here.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-bestiary-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a test
  or gate run, never sleep-wait.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-bestiary-scene.md`: the brushes drawn per side, the test, the capture, and your
reading of each family at unit scale.
