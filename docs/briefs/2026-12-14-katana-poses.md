# 2026-12-14 — the Ninja's katana after 0.10, across poses and at chip size

## Why

The blade went 0.12 → 0.10 half-width and the judgement was made from a **resting** Ninja in `kit-field`, at 1×,
where a 0.17 px change cannot show. Nobody has looked at the weapon in the poses the game actually paints it in —
the swing, the running hold, the crowd — or at the palette chip, which draws the same shape roughly 1.7× larger
than the field. The tip wedge also still starts at 0.12 against a 0.10 blade: a 0.02-radii shoulder documented as
invisible at 1×, but never checked at chip size.

## What to capture

From a debug binary newer than its sources (rebuild if not), one at a time, `RUNE_OPEN_INACTIVE=1 … --snap <path>
--settle --snap-state=<name>`, path as the value of `--snap`:

- `bestiary` — every brush posed; crop the Ninja at 1×
- `palette-army` — the Army chips; crop the Ninja chip (the largest the katana is drawn)
- `running-battle` — weapons in the pile at 1×, for whether a blade still separates from bodies
- `kit-field` — the struck/held poses after two seconds, crop a ninja

Downscale every 2560×1440 capture to exactly 1280×720 before judging. Crops under
`docs/research/captures/2026-12-14/katana-poses/`.

## What to judge, at 1× and (for coordinates only) magnified crops

1. **Does the blade read as a blade in the swing pose** — edge, taper, connection to the hand — or does it thin
   into a dark line?
2. **Does the tip wedge's 0.12 base show as a shoulder** where it meets the 0.10 blade — at chip size first,
   then 1×? If it shows, that is a real defect to report (not to fix in this lane).
3. **In the pile**, does a 0.10 blade still separate the Ninja's weapon from the bodies, or does it disappear?
4. **At the chip**, does the katana still read with its guard and grip, and does the thinner blade change how the
   chip reads against its neighbours (Grenadier, Mage, Necromancer)?

## Rules

- **Read-only.** Captures and one report. No source edits, no geometry regeneration, no gate, no `cargo` build
  beyond rebuilding the binary if it is older than the sources it draws.
- An unknown or mistyped `--snap-state` now exits 1 and lists valid names; the two-token form works. Use them.
- Every finding must say whether a **still** can show it or whether it needs motion, a hit or a z-order. Where a
  still cannot show it, say what would.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with
  `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-katana-poses.md`: one section per pose, the crop coordinates, what reads and what does
not, the wedge's verdict at chip and 1×, and a ranked list with the still-vs-motion column filled for each.
