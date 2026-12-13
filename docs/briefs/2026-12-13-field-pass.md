# 2026-12-13 — look again at the field, now that the units have kit

## Why

The battle field has changed more than any other surface today: units gained a rider, a katana, a
staff, forward arms and a raised skull staff; the Cavalry's horse turned pale; the Dragon grew a folded
wing; water and ice became continuous surfaces; wall, barrel and mine became objects; projectiles became
streaks; the counts panel became per-team. Every one of those was verified in isolation, and nobody has
looked at the whole field since.

The last two look passes each found defects no test could, so the field deserves another before the
work is called done.

## What to look at

Capture and read, in this order:

- `--snap-state=bestiary` — the mixed force: Dragons, Cavalry, Alligators, Zombies, Soldiers, Wall, Trees
- `--snap-state=running-battle` — the ordinary round with projectiles in flight
- `--snap-state=team-paused` — team chrome, per-team counts, midline
- `--snap-state=terrain-field` — water, ice, wall, barrels, mines as drawn terrain

For each, judge:

1. **Do the new kit parts sit on the body correctly?** A katana through an arm, a staff crossing the
   face, a skull staff at the wrong height, a rider floating above the saddle — all are visible in a
   still and invisible to a geometry test.
2. **Do the parts move with the unit?** Compare a walking unit's kit against its body in the same
   frame; a part that lags or leads reads as detached.
3. **Do colours separate where they must?** Cavalry rider against horse, Necromancer skull against hood,
   Wall against the field, ice against white.
4. **Do the numbers and chrome still agree** — counts per team against the units visible on each side,
   the paused pill clearing the labels, the strip's disabled controls reading as disabled.

## Rules

- **Read-only.** Captures and one report. No source edits, no commits, no builds.
- Every capture is `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle
  --snap-state=<name>`, one at a time. The binary must be newer than the working tree's sources —
  check `stat` before trusting a picture.
- Captures go in `docs/research/captures/2026-12-13/`, crops beside them under `crops/field-pass/`.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3.

## Report

`docs/reports/2026-12-13-field-pass.md`: one section per scene, what reads right, what reads wrong with
crop coordinates, and a ranked list of defects — ranked by what a player would notice first, not by what
is easiest to fix.
