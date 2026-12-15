# 2026-12-15 — row 95: can the result plot be 180 pt instead of a capped 160?

## Why

`PARITY.md` row 95 records the result card as differing because "the plot is capped at 160 where the reference
takes 180 at this width" (citing `ui/result_theme.rs:36`, `:44`, `:47`, `:69`, `ui/result_card.rs:90` against
`c3:9972`). The cap was a layout trade — the card must fit 1280×720 with a banner, two action buttons and its tiles —
made during the result pass. Since then the card moved into the overlay (still the same card) and the size pass
confirmed it fits 1024×640 and centred at 1440×900.

This lane asks the numeric question the row leaves implicit: **does a 180 plot actually overflow at 1280×720, by how
much, and could the card give the height back from somewhere else without clipping?** If it fits, the cap can be
raised and the divergence closed; if it cannot, row 95 records the exact overflow in pixels.

## What to establish

1. **The bundle's 180.** Read `c3:9972` and the card's CSS: at what viewport the plot is 180, whether the reference
   shrinks it with a media query or a max-height, and what the plot's height formula is.
2. **Our layout at 1280×720.** Sum the card's parts as `result_theme.rs` and `result_card.rs` lay them out: page
   padding, banner, card padding and gaps, title/sub, chart at 160 and at 180, teams row, tiles row, actions. What is
   the resulting total height at 180 against the 720 viewport (minus padding), and how many px over is it?
3. **Whether height exists elsewhere.** Is there a gap or padding that could shrink (without breaking the 1024×640
   fit or the card's look), or is 160 the largest that fits with the bundle's own spacing?
4. **Verdict.** Either the exact changes that fit 180 at 1280×720 and 1024×640 (and the plot does not clip at 1024),
   or the overflow number that keeps 160 as a recorded divergence.

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build** — a PR is in CI.
- Do not edit `PARITY.md`; propose row 95's text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-result-plot-audit.md`: the bundle's rule with lines, the height arithmetic at 160 and 180, the
overflow, any reclaimable space, and the verdict.
