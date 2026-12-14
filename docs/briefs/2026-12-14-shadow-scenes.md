# 2026-12-14 — every scene after the shadow was halved in width

## Why

`SHADOW_SPREAD` went 0.97 → 0.54 and the centre alpha 0.144 → 0.300. That changes the ground mark under **every
unit in every scene**, and the only post-change look was one `kit-field` capture. A crowd is where a narrower,
darker shadow can go wrong in ways a single standing unit cannot show: shadows overlapping, shadows vanishing under
neighbours, or a pile that now reads as floating because the marks under it no longer touch.

## What to capture and judge, at exactly 1280×720

From a debug binary newer than its sources (rebuild if not), `RUNE_OPEN_INACTIVE=1 … --snap <path> --settle
--snap-state=<name>`, path as the value of `--snap`:

- `kit-field` — 24 units, spread out; the reference for a single shadow
- `team-many` — the crowd; do shadows merge into one smear, or stay under their own bodies?
- `bestiary` — five categories on clean ground; one shadow per brush size
- `running-battle` — mid-fight; do bodies that overlap still sit on their own marks?
- `result` — the card and the battlefield behind it, if any unit is still drawn

Downscale to 1280×720 before judging; crops under `docs/research/captures/2026-12-14/shadow-scenes/`.

## Questions

1. **Contact or float** — does every standing unit still look attached to the ground at 1×, now that the mark is
   1.8× narrower?
2. **Crowd** — in `team-many`, do adjacent shadows read as separate marks under separate bodies, or as one bar that
   belongs to nobody?
3. **Per-brush** — does a big brush (Necromancer, Dragon) keep a proportionally bigger shadow, and a small one
   (Soldier, Rat) a smaller, or did the fixed spread make them uniform?
4. **Anything worse than before** — compare against the `shadow-before-1x.png` in the same folder tree, and say
   plainly if a scene reads worse after the change.

## Rules

- **Read-only.** Captures and one report; no source edits, no gate, no `cargo` beyond a rebuild if the binary is
  older than its sources.
- Every finding states whether a still can show it or whether it needs motion or overlap; the overlap cases are
  exactly what a still can show, so use it.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-14-shadow-scenes.md`: one section per scene, crop coordinates, the four answers, and a ranked
list with the still-vs-motion column filled.
