# 2026-12-13 — four brushes have never been seen on the field

## Why

`docs/reports/2026-12-13-field-pass.md` item 12: the Grenadier's bomb, the Ninja's katana, the Mage's staff
and the Necromancer's skull staff were transcribed today and then never appeared in any capture, because no
scene draws those brushes. The kit was proved in the palette and in geometry tests; nobody has seen it on a
unit in a battle.

That is the same gap the bestiary scene closed for the Dragon and the Cavalry — and it is where the last
four defects were found.

## What to do

Extend the bestiary scene (or add a sibling if it would grow past the cap) so those four brushes are on the
field:

- Grenadier, Ninja, Mage and Necromancer, a few of each, on both sides of the midline, alongside the
  existing mix;
- keep it pauseable and repeatable: seeded setup, a few seconds in, then paused;
- keep the counts panel readable — if adding four brushes makes it too tall, say so and choose the mix
  that keeps it legible.

## Proof

- A test that drives the real scene builder and asserts the state contains units of those four brushes on
  both sides, and that the view contains their keys.
- A capture `--snap-state=<name>` after a rebuild with the binary mtime confirmed newer, crops of each of
  the four clusters at unit scale, and your own reading: is the bomb held, the katana drawn, the staff
  planted, the skull raised — or are they detached, mis-scaled or hidden behind the body?

## Rules

- Files you own: `src/demo.rs`, `src/main.rs`, `src/demo_tests.rs`. No drawing changes anywhere.
- 200-line cap with tests counted; if `demo.rs` is at the cap, put the scene in the existing scene module
  pattern rather than growing it.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-kitfields-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-kit-on-the-field.md`: the brushes drawn per side, the test, the captures, and a
verdict per part — reads, detached, hidden, or wrong scale.
