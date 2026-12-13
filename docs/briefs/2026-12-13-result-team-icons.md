# 2026-12-13 — the missing unit icon in the result team rows

## Why

`docs/reports/2026-12-13-result-chart.md` found, while checking row layout, that the reference's
result team rows carry a per-unit icon before the name:

> The reference's team rows also carry a per-unit icon span (`innerHTML` of the brush icon)
> before the name; ours omits it.

That is a player-visible absence on the screen a battle ends on, and nobody has mapped what
it would take. This lane answers that and nothing else: **read-only, no edits.**

## The question

1. What exactly does the reference render in that row? Take the markup from the bundle
   (`1ba73cf.js`, the report-card module, and where the row is built with a brush's icon),
   plus the CSS that sizes it (`.report-unit`, its icon span, gap, alignment). Give the DOM
   shape and the box it occupies.
2. Which icon is it — the same chip glyph the palette and the battle field draw for that
   brush, or a different asset? Name the bundle function that produces the `innerHTML`.
3. What does our port already have that could draw it? Search for the brush/glyph drawing
   used by the palette chips (`src/ui/chip*`, `src/ui/palette*`) and by the battle field,
   and say whether a result row could call the same code, or whether it needs a new
   draw path (and why).
4. Does the draw in `src/ui/result_teams.rs::unit_row` have room? Report the row's measured
   geometry at 1280x720: name width, count width, and what an icon of the reference's size
   would cost the row. The counts are pushed to the panel's right edge
   (`margin-left:auto`), so an icon must fit without shoving them off.

## Deliverable

`docs/reports/2026-12-13-result-team-icons.md`: the bundle evidence with paths and lines, the
DOM box, our existing draw entry points with names, and a concrete implementation sketch —
which function changes, which helper it calls, and what test would prove the icon is drawn
and sized. Say plainly if the honest answer is "ours has no glyph small enough for that box
and the chip painter would need a scale parameter".

## Rules

- **Read-only.** No edits, no commits, no builds. Reading `target/` output is fine.
- Do not touch `PARITY.md`, `src/ui/result_teams.rs` (another lane is editing it), or any
  other report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3.
