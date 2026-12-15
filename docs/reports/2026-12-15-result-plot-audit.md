# 2026-12-15 — row 95: can the result plot be 180 instead of a capped 160?

Read-only numeric audit. No source edits, no captures, no build, no commits. All line references are to
`src/ui/result_card.rs`, `src/ui/result_theme.rs`, `src/ui/chart_scale.rs`, `src/ui/chart.rs` and the extracted
bundle `docs/research/assets/c3e6031.pretty.js` / `docs/research/assets/1ba73cf.js`.

## 1. The bundle's 180

`c3e6031.pretty.js:9970-9972`:

```js
function Lt(t, e) {
  const n = Math.max(260, e),
    o = n < 420 ? 160 : 180,
```

`e` is `this.$refs.plot.clientWidth` (module 2201's `layOut`), so the **plot's own width**, not the viewport, selects
the height. There is no media query and no max-height on the plot. `:9973` sets `pad = {l:34, r:34, t:10, b:26}` and
`:9982` sets the value scale `sy(v) = t + (1 - v/top) * (h - t - b)`, so `h` is exactly `o`. The SVG uses that height
verbatim (`:10000-10020` element template).

Our plot width is fixed by the card: `CARD_W 580 - 2*(CARD_PAD_X 22 + PANEL_PAD_X 16) = 504`
(`result_card.rs:77,134`, `result_theme.rs:26,28,38`). `504 >= 420`, so the bundle takes **180** at both 1280×720 and
1024×640. `chart_scale::height_for(504)` already returns `H_WIDE = 180` (`chart_scale.rs:18-25`), and
`chart::layout` accepts any caller height with no internal cap (`chart.rs:97-101`). `result_screen_tests.rs:139-148`
asserts exactly this at the card's width.

The reference handles the resulting tall card by scrolling, not shrinking: `.report-card{max-height:100%;
overflow-y:auto}` and `.report{padding:16px}` (`1ba73cf.js` module 1310 CSS). Its spacing is
`.report-chart{margin:18px 0 0}`, `.report-panel{padding:14px 16px}`, `.report-chart-head{margin-bottom:10px}`,
`.report-highlights{margin-top:10px;gap:10px}`, `.report-highlight{padding:14px 16px}`,
`.report-teams{margin-top:10px;gap:10px}`, `#result{gap:14px}`.

## 2. Our height arithmetic

`card_at` (`result_card.rs:69-104`) budgets the card:

```
card_h = viewport_h - 2*PAGE_PAD(16) - 2*RESULT_GAP(10) - RESULT_TEXT_SIZE(56)*1.25 - START_BTN_H(44)
       = viewport_h - 32 - 20 - 70 - 44
       = viewport_h - 134
```

The 70 is the banner's line box (`theme.rs:45`, `result.rs:105`); 44 is the action row (`theme.rs:153`,
`result.rs:133`). The two 10 pt gaps are `RESULT_GAP` (`result.rs:85`), trimmed from the bundle's 14.

```
plot_h = min(height_for(504)=180, CHART_MAX_H=160, max(card_h - FIXED, 0)),  FIXED = 390 (`result_card.rs:76-79`)
```

`plot()` clamps again to `CHART_MAX_H` (`result_card.rs:152`).

The 390 fixed total is measured, not guessed. Two independent frames where the plot is not budget-limited agree:
at 1440×900 the captured card is y188..737 = 549 tall with a 160 plot (`docs/reports/2026-12-15-result-sizes.md:30`),
so `549 - 160 = 389`; at 1024×640 the card is y96..571 = 475 with an 84 plot (`:14`), so `475 - 84 = 391`. Both
bracket `FIXED = 390` to within one pixel of text-metric rounding.

| viewport | card budget `card_h` | budget left for plot `card_h - 390` | plot now | card content now | card content at 180 | overflow at 180 |
|---|---|---|---|---|---|---|
| 1280×720 | 720 − 134 = **554** | 164 | `min(180,160,164)` = **160** | 390 + 160 = **550** (4 pt slack) | 390 + 180 = **570** | **16 pt** |
| 1024×640 | 640 − 134 = **474** | 84 | `min(180,160,84)` = **84** | 390 + 84 = **474** (exact) | 390 + 180 = **570** | **96 pt** |

At 1024 the plot is already only 84 pt, far below the cap. That is why the size pass at 1024 fits: the budget rule
shrinks the plot before the tiles leave the card. The reference keeps 180 there and scrolls; we do not.

A useful sub-result: **raising `CHART_MAX_H` alone does not reach 180 at 1280.** The other clamp is live. With
`CHART_MAX_H = 180` and `FIXED` unchanged, `plot_h = min(180,180,164) = 164`, content = 554 = budget exactly. The
plot would gain 4 pt, not 20. Ten more points have to come out of the fixed content.

## 3. Reclaimable space

Breaking down `FIXED = 390` against the source tokens: card padding `CARD_PAD_T 20 + CARD_PAD_B 22 = 42`
(`result_theme.rs:29-30`, `result_card.rs:85-86`); head `HEAD_GAP 12` plus title 34/1.05 and sub 14
(`:49,57,60`, `result_card.rs:107-130`); chart panel `PANEL_PAD_Y 14*2 + head + HIGHLIGHTS_GAP 8 + plot + 2 px
border` (`result_theme.rs:38-39,69`, `result_card.rs:133-147`); two team panels at `PANEL_PAD_Y 14`, `HEAD_GAP 20`
head, `UNITS_GAP 4` and body 13 (`result_theme.rs:38-39,49,50,61`, `result_teams.rs:33-52`); tiles row at
`TILE_PAD_Y 10*2`, `HIGHLIGHTS_GAP 8` and 42×33 icon (`result_theme.rs:47,69`,
`result_highlight_view.rs:19-31,35-48`). The residual is text line metrics.

What can give, and what cannot:

- **4 pt** of slack already exists at 1280 (554 budget vs 550 content). That takes a 180 plot only to 164.
- **12 pt more** would have to come from the fixed content. Every remaining number is either a reference-exact
  spacing (`CARD_PAD_T 20`, `CARD_PAD_B 22`, `PANEL_PAD_Y 14`, `HEAD_GAP 12`, `UNITS_GAP 4`) or already cut below the
  bundle: `RESULT_GAP 14 -> 10` (8 pt across two gaps), `HIGHLIGHTS_GAP 10 -> 8`, `TILE_PAD_Y 14 -> 10` (8 pt).
  Cutting them again changes the card's look and deepens row 95's divergence instead of closing it; it does not
  restore the bundle's spacing.
- **At 1024 there is nothing to reclaim.** The budget is 474 and a 180 plot plus the current fixed content is 570.
  Even the full 16 pt trim would leave a 100 pt plot there, not 180. A real 180 at 1024 would need 96 pt removed
  from a card that has no 96 pt of spacing to give. The reference's own answer is the scrollbar.

## 4. Verdict

Keep the 160 cap. A 180 plot overflows the 1280×720 card budget by **16 pt** (570 content against 554) and the
1024×640 budget by **96 pt** (570 against 474). Only 4 pt is free without altering spacing; the other 12 pt must
come from reference-exact padding or from gaps already trimmed below the bundle, and 180 is unreachable at 1024 at
any acceptable trim. Recorded divergence, not a defect.

### Proposed row 95 text

| 95 | Result card fits its page | differs | `ui/result_theme.rs:36,44,47,69`, `ui/result_card.rs:70-79,90` | `c3:9972`, `1ba73cf.js` `.report-card` CSS | plot capped at 160 where the bundle's `n<420?160:180` takes 180 at our 504 pt plot width; a 180 plot needs 570 pt of card against a 554 pt budget at 1280×720 (16 pt over) and 474 at 1024×640 (96 pt over, our plot is 84 there). Only 4 pt of slack is free; the rest would cut reference-exact 20/22 card and 14 panel padding or gaps already trimmed below 14/10. The reference scrolls (`.report-card{max-height:100%;overflow-y:auto}`). Result/highlight gaps stay 10/8. |
