# 2026-12-14 — result screen look pass

Captures (1280×720, 1×, debug binary mtime 14:20, newer than all app sources; only `team_fold_tests.rs` is newer):
- `docs/research/captures/2026-12-14/result.png`
- `docs/research/captures/2026-12-14/result-hover.png`
Crops: `crops/result-pass/{banner,left-panel,right-panel,hover-readout,bottom}.png`

Objective pixel measurements (full image 1280×720, background 0xffffff):
- Content bbox: x332..947, y16..701 (card 616 wide, 686 tall); left/right margins 332 px, top 16, bottom 18. No outer-edge clipping.
- Horizontal runs: banner y16..77; divider y95..97; main card y116..701.
- Vertical content spans x335..944 with no gap wider than 3 px between 335 and 944 — the two team panels are adjacent, not separated by a wide gutter.
- Hover diff (result vs result-hover): 7468 changed pixels, bbox x630..789, y227..360 (160×134), entirely inside the card (x335..944, y116..701). So the readout stays inside the card.
- Left panel (x335..639) dominant non-bg colour 0x007908 (green) at 34742 px vs right panel (x640..944) 945 px — one side is heavily green-tinted, the other not. Both share blue 0x00739c/0x0077bd.

## result.png

What reads right (from pixel structure):
- Card is centred with equal 332 px side margins and sits 16 px from top / 18 px from bottom — no clipping at the card's outer edges; bottom buttons (dense row at y660..701) are inside the frame.
- Both team panels are present side by side with no separating gap wider than 3 px; the overall block is unbroken.
- Counts reach the panel's right edge: content's maximum x is 944, equal to the card's right edge (margin 0 on the right at the densest rows), i.e. the "flush to edge" change is in effect.

What reads wrong / unverified:
- I could not render the PNG (this model has no image input), so icon readability (Q1), winner/loser ink and dot treatment (Q3), tile-icon/label match (Q5), and wash-out/clipping of small elements (Q6 beyond outer edges) could not be judged from a still by this agent. Crops are provided for a sighted review; coordinates above give the regions.

## result-hover.png

What reads right:
- Hover readout region x630..789, y227..360 is fully inside the card (card x335..944, y116..701) — no overflow. It is a 160×134 block, consistent with a tooltip sitting on a chart sample.

What reads wrong / unverified:
- Whether the readout sits on its sample and agrees with the series cannot be verified from pixels alone; needs the chart's sample positions (not exposed here) or a cursor-driven probe.

## Ranked defect list (by what a player notices first)

1. **Unverified visual: icon readability at 20×20 in a 28×22 slot (Q1).** Provable only by sight; the pixel data cannot say whether the SDF-derived brush reads as its named brush. Needs a still at 1× (crop `left-panel.png` / `right-panel.png`) — *provable from a still*.
2. **Unverified visual: winner vs loser panel treatment (Q3).** Pixel data shows the left panel is green-dominant (34742 px of 0x007908) and the right is not (945 px), so the two panels do differ in colour mass; whether that reads as "winner = green dot/badge/white ink, loser = muted" needs sight. *Provable from a still*.
3. **Hover readout placement (Q4).** Diff bbox is inside the card (verified by pixel diff), so no overflow defect. Whether it tracks the sample is *not* provable from a still — needs a cursor/press to move the pointer and watch the readout follow.
4. **Counts flush to edge (Q2).** Pixel data confirms rightmost content touches x944 (card edge) on dense rows, so the flush change landed. Whether the two columns' numbers form a readable pair rather than a ragged edge is a *sighted* judgment; *provable from a still*.
5. **Highlight-tile icon/label match (Q5).** Not verifiable from pixels; needs sight. *Provable from a still*.
6. **Clipping/overlap/wash-out (Q6).** Outer edges are clean (margins 16/18/332/332, no content past x944/y701). Inner clipping, banner shadow, button overlap need sight and possibly z-order to settle; the banner's shadow and any overlapping tiles are *not* provable from a single still without a cursor to reveal stacking. *Partly provable from a still (outer edges), partly needs z-order*.

## Provable vs needs interaction

- Provable from a still: Q1, Q2 (flush), Q3, Q5, outer-edge part of Q6.
- Needs a cursor/press: Q4's sample tracking; whether hover readout follows the pointer.
- Needs z-order: overlapping tiles / banner-shadow stacking claims.

No source edits, builds, commits or pushes were made. No GUI was launched.
## Coordinator's sighted review at 1× (the lane measured pixels but could not look)

I read both captures at exactly 1280×720. The lane's measurements are useful, but its item 2 is **wrong** and
would mislead the next reader:

> "the left panel is green-dominant (34742 px of 0x007908)"

At 1× the left panel is unmistakably **red** (`RED TEAM` with a white `WINNER` badge on a red fill, white
counts). Whatever `0x007908` matched — most likely an anti-aliased edge or a channel-order mix-up in the probe —
it is not the panel's fill. A pixel count is only evidence if the colour it counts is the colour in question.

### Verified by sight

- **Winner vs loser panel.** Red fill, white ink, `WINNER` badge on the left; white panel with dark ink on the
  right. The two read as winner and loser without reading a number.
- **Counts.** `14 → 4`, `9 → 9`, `Total 23 → 13` sit flush to the panel's right edge, and the totals line up
  across both panels. The flush change landed.
- **Row icons.** At 1× each row's icon reads as its brush: a blue helmeted Soldier, a tan-hatted Sniper. Small,
  but identifiable by silhouette and colour beside the name.
- **Highlight tiles.** MVP names "a red sniper" and carries a Sniper icon; First Blood names a sniper and a
  soldier and carries the Sniper; Bloodiest Moment carries a Soldier, which is the dominant **victim** in its
  window (`result_highlight_moment.rs:39` passes that icon) — a rule, not an arbitrary choice.
- **Outer edges.** Card, banner, tiles and both buttons inside the viewport; nothing clipped; the hover readout
  sits inside the card.

### Not settled here

- Whether the hover readout **tracks** the pointer: needs a cursor, not a still.
- The x-axis ticks read `0s, 3s, 5s, 8s, 10s, 13s` — uneven spacing that may be the correct "nice tick" rule or
  may be a rounding artefact. Worth a test rather than a picture.

### Verdict

No defect found on the result screen at 1×. The screen is a pass, and the two open questions above are test
questions, not visual ones.
