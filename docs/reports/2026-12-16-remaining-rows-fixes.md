# 2026-12-16 — remaining-rows audit fixes: results

Work done against `docs/reports/2026-12-16-remaining-rows-audit.md` and the brief at
`docs/briefs/2026-12-16-remaining-rows-fixes.md`. Source read in the working tree at `e3e6724` plus
this turn's edits. No commits, no pushes, no GUI launch, no capture. `rg`/`fd`/`read` used, no
`grep`/`find`/`sed -n`/`python3`, no test output piped through `tail`, no `sleep`, no background
wait loops.

## 1. Fixes, before and after

### Row 97 — editor counts pill order (kept as documented divergence)

- Before: `drawing_unit_counts` accumulated in first-appearance order, but PARITY said `match` and
  "sorted heaviest-first"; the citation `editor/chrome.rs:25-28` pointed at a comment, not
  `if s.has_units()` at `:41`, and `count.rs:106-122` pointed into the test tail.
- After: production order unchanged (deliberate, `counts.rs:6-10`), new production test
  `rows_keep_first_appearance_order_when_counts_cross` (`editor/count.rs:132-146`) pins brush 8
  drawn first with 3 units before brush 0 drawn second with a heavier count, asserting `[8, 0]`.
  Row 97 is `differs` with the bundle's actual sort
  `(shown desc, first-seen index, brush id)` in the Bundle column, section 3 gets an
  `accepted divergence` bucket entry, and the counts change (section 5 below).
- Fail-on-old: `per.sort_by(|a,b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)))` was temporarily inserted in
  `drawing_unit_counts`; `cargo test --lib rows_keep_first_appearance_order_when_counts_cross`
  failed with `assertion left == right failed: first-appearance order must survive a count crossing`,
  `left: [0, 8]`, `right: [8, 0]` (`src/editor/count.rs:141` at the time). The sort was removed and
  the test re-run green.

### Row 99 — chip hover tooltip border and arrow (both implemented; row stays `match`)

- Before: tooltip used `p.hairline` (`#dddddd` light / `#2f3238` dark) against the reference's
  `--line:#e7e7e7`; no `:after` arrow existed; `radius(8)` was only the corner radius. PARITY cited
  `ui/palette.rs:161-220`, `:166-171` and `:300-325` in an 78-line file (all past EOF), and section 4
  repeated them.
- After: dedicated tokens `hex::TOOLTIP_BORDER = "#e7e7e7"` and
  `hex::TOOLTIP_BORDER_DARK = "#4a4f57"` (`ui/theme/palette.rs:42,45`, held at `:81,100`), used by
  the tooltip body (`tooltip.rs:50-56`). The reference's `8x8` rotated `:after` arrow is drawn at
  `tooltip.rs:73-83`: an 8x8 white square at `bottom:-5px`, centred, with 1 px line on its right
  and bottom sides and `.rotate(FRAC_PI_4)`. Tests moved out of the 200-line cap into
  `src/ui/palette/tooltip_tests.rs` (143 lines); the new test asserts the rendered
  `border_color` on the body and arrow, the 8 px square's `8*sqrt(2)` rotated bounding box (an
  unrotated square reports 8) and the `-5px` placement. The dark counterpart is a stated choice,
  not a bundle value: the reference declares only the light line.
- Fail-on-old, border: with `let line = p.hairline;` and the arrow removed, the new test failed
  `tooltip body border token`, `left: Some(Color { r: 0.72305524, ... })`,
  `right: Some(Color { r: 0.79910284, ... })` (linear #dddddd vs #e7e7e7).
- Fail-on-old, arrow: with the border restored but the arrow block removed, the same test failed
  `no rotated tool-tip arrow`. Both were restored and the test re-run green.
- No 1x capture: a hover tooltip needs a pointer over a live chip, which cannot be shown without a
  GUI launch in this harness. The view tree proves the element, token, size and rotation; the actual
  composited pixel is still unconfirmed at 1x.

### Row 108 — result team row icon margins (fixed)

- Before: `ui/result_teams.rs` used `mt(-3.0)`/`mb(-3.0)`; bundle CSS is `margin:-2px -4px`.
- After: vertical margins are `-2.0`, horizontal stay `-4.0` (`result_teams.rs:104-107`). New test
  `icon_slot_uses_the_reference_minus_two_vertical_margin` (`result_teams_tests.rs:66-84`) pins the
  icon top 2 px above its flex row's top and the 18 px row height.
- Fail-on-old: restoring `.mt(-3.0).mb(-3.0)` failed with `icon top 492.25 row top 495.125`
  (`result_teams_tests.rs:78` at the time; that is -2.875, not -2). Restored to -2 and re-run green.

### Duplicate rows 96/100 (split by responsibility, 124 numbering preserved)

- Before: both rows claimed "editor preview paints the spawned army", repeated the same three
  bench numbers, cited overlapping and mostly stale `canvas.rs` ranges, and named the nonexistent
  `spawn::stroke_area`.
- After: row 96 is "Editor canvas geometry cache" (`canvas.rs:12-56`, bench `:323-410`, marked
  `#[ignore]` and printing, explicitly not a gate, bundle "none (port implementation)"); row 100 is
  "Editor preview count equals spawn" (`canvas.rs:134-153,295-321`, `terrain_preview_tests.rs:8-27`,
  `count.rs:101-117`, bundle stamp rule `c3:8800-8858`). The symbol is now `stroke_area_clamped`
  (`sim/spawn.rs:33`) in both rows and in the section 4 note.

### Citations and overclaims corrected (section 2)

| Row | Before | After |
|---|---|---|
| 90 | `ui/theme.rs:40-42` | `:39-40`; `HINT_SIZE` 12 at `:39`, `HINT_Y` 46 at `:40` |
| 92 | "ground colour is asserted equal to the sky (`ground.rs:132-136`)" | overclaim withdrawn; `GROUND_COLOR` at `ground.rs:20`, read by `ground_color()` at `:55`, same white as `backdrop.rs:12`. No equality assertion exists and `ground.rs` is not owned here, so none was added |
| 94 | `terrain_layer.rs:72`, `:85-91`, `terrain_layer_tests.rs:170-183` (past EOF) | `terrain_layer.rs:136-142`, `terrain_layer_props.rs:26-32`, `terrain_layer_tests.rs:115-135`, `terrain_layer_footprint_tests.rs:108-122` |
| 96 | duplicate, `c3:6959-6969` erase sweep | geometry cache, bundle "none"; see above |
| 98 | `editor/mod.rs:232-233`, `chrome.rs:129-149`, `PAUSED_Y` at `:23` | `editor/mod.rs:258-260` (actual `paused_pill` call), `chrome.rs:18,125`, `editor_counts_tests.rs:72-84`. The brief's suggested `:254-255` was itself a line behind this tree |
| 99 | `ui/palette.rs` ranges past EOF | `ui/palette/tooltip.rs:10-85`, `:93-199`, `ui/theme/palette.rs:42,45,81,100` |
| 100 | duplicate, `canvas.rs:294` (`#[test]`), `spawn::stroke_area` | split, real body/test lines, `stroke_area_clamped` |
| 102 | `palette.rs:92-96`, `:250-268` past EOF | `ui/palette/drag.rs:9-27`, `palette.rs:51-54` |
| 104 | `ui/theme.rs:140-142` | `:147-150` |
| 107 | `result_teams.rs:132-137` (counts text) | `:116-137`; records that `.grow(1.0)` on the name at `:125` plus `gap(8.0)` at `:119` reaches the right edge where CSS uses `margin-left:auto` |
| 108 | `result_teams.rs:99-121` | `:99-115` plus `result_teams_tests.rs:22-31,66-84`, with the -2 margin test |
| 109 | `editor/chrome.rs:32-74`, "reuses `START_W/H/BOTTOM`" | `editor/chrome.rs:57,71-110`; `start_rect` imports `START_W`/`START_H` at `:72`, uses `START_PANEL_GAP = 16` at `:57,74-80`, flips below the palette when the above slot hits the hint strip, and never reads `START_BOTTOM` |
| 112 | `terrain_props.rs:55-57` (banana stem) | `:99-101` (barrel diamond) |
| 115 | `battle/chrome.rs:176-210` | `:181-210` (step button starts at `:181`) |
| 117 | `tools/geom/layers.ts` (no arm token) | `tools/geom/shapes.ts:94,176-177,202-203` |
| 118 | `shapes.ts:321-328` | `:322-329`, with the tip wedge called out at `:329` |

Section 4 notes fixed: the past-EOF `terrain_layer_tests.rs:170-183` at the field-scale bullet is
now `:115-135` plus `terrain_layer_footprint_tests.rs:108-122`; the "Traffic lights hidden behind
the wordmark" note that said `controls(false)` and asserted no traffic-light rects is rewritten as
"Traffic lights kept with the native titlebar", citing `ui/topbar.rs:130-135` and `:372-425`, in
line with row 91; the editor-counts, editor-stamps and chip-tooltip bullets carry current file
paths and lines (tooltips moved from `ui/palette.rs` to `ui/palette/tooltip.rs`).

## 2. Bucket and count updates

Script check over the section 2 table (lines 24-147) and the section 3 bucket labels:

```
before: {"match":89,"differs":28,"invented":6,"missing":1}  total 124
        nonmatch 29, buckets 29, missing buckets [], extra buckets []
        {"accepted divergence":16,"accepted by the rule":9,"deliberate addition":4}
after:  {"match":88,"differs":29,"invented":6,"missing":1}  total 124
        nonmatch 30, buckets 30, missing buckets [], extra buckets []
        {"accepted divergence":17,"accepted by the rule":9,"deliberate addition":4}
        duplicate row ids: none
```

The brief's predicted 92/25 with 15/7/4 buckets came from the stale section 9 summary (93/24,
14/7/4). The section 2 table actually held 89/28 with 16/9/4 before this turn, so the honest result
of flipping row 97 alone is 88/29 with 17/9/4. Both section 1 and section 9 now state those numbers
and name the stale figures. Row 99 stayed `match` (both gaps implemented), row 108 stayed `match`,
and the 96/100 split kept 124 rows.

## 3. Deferred / not settled

- 1x composited tooltip pixels: no capture. A hover tooltip needs a live chip under the pointer;
  showing it would require a GUI launch, which is forbidden from an agent. The headless view tree
  proves the border token, arrow element, size, rotation and placement, but not the final pixels.
- `sky equality` test (row 92) not added: `src/battle/ground.rs` is outside the owned file set.
  The overclaim was removed from the record instead.
- `src/editor/mod.rs:210` still says `unit_counts` returns rows "heaviest first"; the actual
  behaviour is first-appearance and row 97 now records that. `editor/mod.rs` is outside the owned
  file set, so the stale doc comment is left for its owner.
- The 200-line cap is kept: tooltip tests moved to `src/ui/palette/tooltip_tests.rs` (143 lines);
  `tooltip.rs` is 89, `count.rs` 154, `result_teams_tests.rs` 89, `theme/palette.rs` 200.

## 4. Gate and tests

`cargo fmt` then `cargo fmt --check` both clean. One gate run:
`scripts/gate.sh > /tmp/bd-remaining-rows-fixes-gate.log 2>&1` (unpiped, background).

GATE_EXIT: 0 (`scripts/gate.sh > /tmp/bd-remaining-rows-fixes-gate.log 2>&1`, unpiped, final tree;
`cargo fmt --check`, `cargo clippy`, `cargo test`, `cargo build --release` all completed)

Test result lines from the gate log:

```
test result: ok. 1487 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 145.63s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 30.51s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The first gate run also exited 0 with the same three results; it was re-run after removing an unused
`use super::*;` from `tooltip_tests.rs` so the log matches the final tree. No warning names any file
owned by this lane in the final log.

Targeted pre-gate runs (each foreground, unpiped through `tail`):

```
cargo test --lib rows_keep_first_appearance_order_when_counts_cross
  running 1 test
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.00s
cargo test --lib tooltip_has_the_reference_border_and_the_eight_pixel_arrow
  running 1 test
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.47s
cargo test --lib icon_slot_uses_the_reference_minus_two_vertical_margin
  running 1 test
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.40s
cargo test --lib tooltip_border_paints_the_references_line_in_both_themes
  running 1 test
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1503 filtered out; finished in 0.00s
```
