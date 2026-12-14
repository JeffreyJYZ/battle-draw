# 2026-12-14 — the three non-terrain palette tabs, since the chips were fixed

## Why

The Army, Animals and Mythical tabs have not been photographed since three changes landed on their chips: the
selected-chip tile, the saturation-preserving retint, and the wide-silhouette fit. The terrain tab has been looked
at twice since; the other three only once, before any of that.

The palette review's ranked list also still records, unverified since the fixes: Cavalry reading as a beetle, the
Dragon as a lizard, Snake/Alligator/Zombie without posture, five wrong tints, six missing props. Some of those were
addressed (the rider, the skull, the katana), some were recorded as divergences — nobody has checked the *tab* as a
player sees it since.

## What to look at

At exactly 1280×720:

- `--snap-state=palette-army` — eight Army chips, the first selected
- `--snap-state=palette-animals` — eight Animal chips
- `--snap-state=palette-mythical` — six Mythical chips

Judge:

1. **Does the selected chip read on each tab** — the pale tile and border, at 1×, against its neighbours?
2. **Do the retinted chips keep their colour identity** — Ape grey, Rat grey, Piranha grey-red, Necromancer dark,
   Flamethrower black-red — or did the saturation change wash one into another?
3. **Do the wide silhouettes hold their height** — Cavalry, Dragon, Cheetah, Snake, Alligator — or are they still
   low strips?
4. **Do the props read at 1×** — the Grenadier's bomb, the Ninja's katana, the Mage's staff, the Necromancer's
   skull staff, the Cavalry's rider?
5. **Is any chip empty, doubled, or clipped**, and do the three tabs look like one family of chips?

## Rules

- **Read-only.** Captures and one report. No source edits, no builds beyond rebuilding the debug binary if it is
  older than the app sources.
- Every capture is `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`,
  one at a time. **Never `target/release/battle-draw`** — it hangs. And pass the output path as the value of
  `--snap`, never as a bare token before `--size`: a lane's `--snap --size 1024x640` wrote a 53 KB file named
  `--size` into the repo root.
- Downscale to exactly 1280×720 before cropping, judge at 1×, crops under `crops/palette-tabs-pass/`.
- For every finding state whether a **still** can prove it, or whether it needs a cursor, a press or a z-order —
  three findings this week dissolved for that reason, plus three measurements that missed the thing they
  measured.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3.

## Report

`docs/reports/2026-12-14-palette-tabs-pass.md`: one section per tab, what reads right, what reads wrong with crop
coordinates, and a ranked list. Compare each chip against the same tab in `docs/research/screens/` where a
reference tab exists.
