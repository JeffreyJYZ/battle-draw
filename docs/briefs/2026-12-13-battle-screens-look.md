# 2026-12-13 — look at the battle screens nobody has looked at

## Why

The result screen has been captured and reviewed; the battle screens have not. Only
`running-battle.png` exists, and it is a non-team round, so the two things that only appear in a
team round — the dotted midline and the Red team / Blue team labels — have never been seen on
screen at all. The paused pill has likewise never been looked at, and neither has a drawn terrain
field.

This lane takes the captures, looks at them, and writes down what is wrong. **It does not fix
anything.**

## What to capture and review

Use the scenes that exist (`src/demo.rs`, `SnapState`), each with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`:

- `team` — if it builds a team round: midline, both team labels, and how the two halves read
- `paused` — the paused pill and the strip's pause button in its pressed state
- `terrain-field` — a drawn wall, water and tree on the field
- `stats` — the debug block, if it is a player-visible surface at all
- `running-battle` again, now that the counts panel and strip have changed under it

Compare each against the reference screenshots in `docs/research/screens/` (`05-battle-drawing`,
`06-team-battle`) and against the reference bundle's CSS for the same element. Where the reference
has no counterpart, judge it on whether it reads clearly rather than on parity.

## What to look for

Cropping is not a defect; a wrong number is. In particular:

- overlapping or clipped chrome at 1280x720 (a label over the strip, a pill over the midline)
- text that does not fit its bubble, glyphs at the wrong weight or colour, washed-out art
- a control that looks live but is not, or looks dead but works
- numbers that disagree between two places on one screen
- team colours that do not match the units beneath them

For each finding give the capture path, the crop coordinates, what is wrong, and the reference
evidence if there is any.

## Rules

- **Read-only**: captures and one report. No source edits, no commits, no builds.
- Never a plain GUI launch, never `open`, never anything that takes focus; every capture is a
  `--snap` run with `RUNE_OPEN_INACTIVE=1`.
- Captures live in `docs/research/captures/2026-12-13/` (gitignored), named for the scene.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3.

## Report

`docs/reports/2026-12-13-battle-screens-look.md`: one section per scene, the capture path, what
reads right, what reads wrong, and a ranked list of defects at the end.
