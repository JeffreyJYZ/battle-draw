# 2026-12-13 — can the counts be trusted when the field cannot be counted?

## Why

`docs/reports/2026-12-13-field-pass.md` item 7, the last ranked item still open: with units overlapping —
two Alligators reading as one body, helmets and hats merging — a player **cannot verify the counts panel by
eye**. The panel said 4 / 12 / 12 while the field looked like fewer.

That may be a real defect (the panel is wrong) or an inherent property of a crowded field (the panel is the
only way to count, which is why it exists). Nobody has checked which, and the answer decides whether this is
work or a recorded divergence.

## What to investigate

1. **Are the numbers right?** For a paused bestiary and a paused team round, compare the panel's per-brush
   numbers against the simulation's own unit list at that tick — not against a picture. If they disagree,
   that is the defect and it is in `counts`/`team_counts`, not in the drawing.
2. **Does the panel say more than the field can?** If the numbers match the sim, the finding is that a
   crowded field cannot be counted by eye, which is exactly why the panel exists — check what the reference
   does in the same situation (its clipboard-screenshot battle with overlapping units) and whether it offers
   anything more (per-unit markers, a highlight, a hover).
3. **Is there a cheap honest improvement** — one that does not restyle the panel: e.g. the row order matches
   spawn order so the eye can follow one brush at a time, or overlapping units of the same brush get a tiny
   vertical offset so their count is legible. If the only fix is art or a new surface, say so and stop.

## Deliverable

`docs/reports/2026-12-13-counts-overlap.md`:

- the sim-vs-panel comparison at one tick, with the numbers;
- what the reference does with an overlapping field;
- a verdict: **defect** (with the proving numbers), or **inherent divergence** (recorded, with the reason).

If it is a defect, fix it in the counts path with a test that would fail on the current numbers. If it is a
divergence, do not touch code.

## Rules

- Files you own: the counts modules and their tests (`src/battle/hud/**`) **only if** you find a defect. Do
  not touch the drawing, `tools/geom/**`, `src/ui/**`, `src/demo.rs` or the terrain modules.
- 200-line cap with tests counted. Format before finishing (`cargo fmt`, then `cargo fmt --check`).
- **Do not run a gate** — another PR is in CI and a local gate may be live; report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`. No
  commits, no pushes.
